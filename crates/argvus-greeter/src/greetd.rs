//! Minimal greetd IPC client used by the login application.
//!
//! Authentication is deliberately isolated on a worker thread. The Ratatui
//! event loop must remain responsive while greetd waits for PAM responses, and
//! the UI should communicate through typed commands/events rather than owning
//! a Unix socket directly.

mod control;
#[cfg(test)]
pub(crate) mod fake;

pub use control::{AttemptControl, AttemptId};

use crate::{
  handoff::{self, DrmHandoff, StartingSplash, WaylandSplash},
  session::Session,
};
use argvus_system::monotonic_ns;
use greetd_ipc::{
  AuthMessageType, ErrorType, Request, Response,
  codec::{Error as CodecError, SyncCodec},
};
use std::{
  env,
  ffi::OsString,
  os::unix::net::UnixStream,
  sync::mpsc::{Receiver, Sender},
  thread,
};
use thiserror::Error;
use tracing::{error, info, warn};

/// Commands sent from the UI to the greetd worker.
#[derive(Debug)]
pub enum Command {
  Begin {
    attempt: AttemptId,
    username: String,
    login: LoginRequest,
    /// The password typed before the session request. The worker answers the
    /// first secret prompt with it directly, without a round trip through the
    /// UI event loop.
    initial_secret: Option<String>,
  },
  /// Answers the prompt of `attempt`. It is discarded when another attempt
  /// owns the greetd session, so a password never reaches another account.
  AuthResponse {
    attempt: AttemptId,
    response: Option<String>,
  },
  /// Releases the greetd session of an attempt that waits for an answer. The
  /// UI marks the attempt in [`AttemptControl`] first.
  Cancel(AttemptId),
}

/// What to start once the account is authenticated.
#[derive(Debug, Clone)]
pub struct LoginRequest {
  pub session_uid: u32,
  pub session: Session,
  pub theme: String,
  pub accent: Option<String>,
}

/// One worker notification and the attempt it belongs to.
#[derive(Debug, Clone)]
pub struct AttemptEvent {
  pub attempt: AttemptId,
  pub event: Event,
}

/// Notifications sent by the worker back to the UI.
#[derive(Debug, Clone)]
pub enum Event {
  AuthMessage(AuthPrompt),
  /// A message PAM shows during the exchange, which continues after it.
  PamMessage {
    text: String,
    is_error: bool,
  },
  /// greetd failed for a reason other than the credentials; the attempt ended.
  LoginFailed(String),
  AuthFailed(String),
  AuthPromptUnavailable,
  GreeterUnavailable,
  SessionStarting,
  SessionStarted,
}

/// A prompt received from greetd, including whether its response is secret.
#[derive(Debug, Clone)]
pub struct AuthPrompt {
  pub message: String,
  pub secret: bool,
}

/// Failures that prevent the authentication exchange from continuing.
#[derive(Debug, Error)]
enum GreeterError {
  #[error("GREETD_SOCK is not set")]
  MissingSocket,
  #[error("could not connect to greetd socket: {0}")]
  Connect(std::io::Error),
  #[error("greetd IPC failed: {0}")]
  Ipc(#[from] CodecError),
}

/// Sends the events of one attempt.
struct AttemptEvents<'a> {
  attempt: AttemptId,
  sender: &'a Sender<AttemptEvent>,
}

impl AttemptEvents<'_> {
  fn send(&self, event: Event) {
    // The receiver only disappears when the greeter itself is ending.
    let _ = self.sender.send(AttemptEvent {
      attempt: self.attempt,
      event,
    });
  }
}

/// Starts the background worker and returns immediately.
///
/// The worker owns the mutable IPC state. If the command channel closes, the
/// thread exits naturally because the parent application is no longer able to
/// request authentication.
pub fn spawn_worker(
  commands: Receiver<Command>,
  events: Sender<AttemptEvent>,
  control: AttemptControl,
) {
  // greetd provides the socket path through the environment of the greeter
  // process; no socket path is guessed because that could target the wrong
  // session manager instance.
  spawn_worker_on(env::var_os("GREETD_SOCK"), commands, events, control);
}

/// Starts the worker on an explicit greetd socket.
fn spawn_worker_on(
  socket: Option<OsString>,
  commands: Receiver<Command>,
  events: Sender<AttemptEvent>,
  control: AttemptControl,
) {
  let worker = Worker {
    socket,
    events,
    control,
  };
  thread::spawn(move || worker.run(commands));
}

/// Internal state of the greetd protocol exchange.
enum WorkerState {
  Disconnected,
  /// greetd waits for the answer to a prompt.
  Authenticating {
    attempt: AttemptId,
    stream: UnixStream,
    login: LoginRequest,
  },
}

struct Worker {
  socket: Option<OsString>,
  events: Sender<AttemptEvent>,
  control: AttemptControl,
}

impl Worker {
  fn run(&self, commands: Receiver<Command>) {
    // Disconnected is the safe state after every failed or completed exchange.
    let mut state = WorkerState::Disconnected;
    while let Ok(command) = commands.recv() {
      state = self.handle_command(state, command);
    }
  }

  fn handle_command(&self, state: WorkerState, command: Command) -> WorkerState {
    match command {
      Command::Begin {
        attempt,
        username,
        login,
        initial_secret,
      } => {
        // greetd configures one session at a time, so an attempt left waiting
        // for an answer has to release it first.
        if matches!(state, WorkerState::Authenticating { .. }) {
          drop(state);
          self.release_session();
        }
        // Cancelled while it was still in the queue: greetd never saw it.
        if self.control.is_cancelled(attempt) {
          return WorkerState::Disconnected;
        }
        let next = self.begin_session(attempt, username, login, initial_secret);
        self.settle(attempt, next)
      }
      Command::AuthResponse { attempt, response } => match state {
        WorkerState::Authenticating {
          attempt: active,
          stream,
          login,
        } if active == attempt => {
          let next = self.send_auth_response(attempt, stream, response, login);
          self.settle(attempt, next)
        }
        other => {
          self.events_of(attempt).send(Event::AuthPromptUnavailable);
          other
        }
      },
      Command::Cancel(attempt) => match state {
        WorkerState::Authenticating {
          attempt: active, ..
        } if active == attempt => {
          drop(state);
          self.release_session();
          WorkerState::Disconnected
        }
        other => other,
      },
    }
  }

  fn events_of(&self, attempt: AttemptId) -> AttemptEvents<'_> {
    AttemptEvents {
      attempt,
      sender: &self.events,
    }
  }

  /// Turns the result of one exchange into the next state. A cancelled attempt
  /// ends here whatever its result was, because closing its socket makes the
  /// exchange fail.
  fn settle(&self, attempt: AttemptId, result: Result<WorkerState, GreeterError>) -> WorkerState {
    if self.control.is_cancelled(attempt) {
      drop(result);
      self.release_session();
      return WorkerState::Disconnected;
    }
    let next = result.unwrap_or_else(|error| {
      warn!(%error, "authentication exchange failed");
      self.events_of(attempt).send(Event::GreeterUnavailable);
      WorkerState::Disconnected
    });
    if matches!(next, WorkerState::Disconnected) {
      self.control.detach();
    }
    next
  }

  fn connect(&self) -> Result<UnixStream, GreeterError> {
    let socket = self.socket.as_ref().ok_or(GreeterError::MissingSocket)?;
    UnixStream::connect(socket).map_err(GreeterError::Connect)
  }

  /// Cancels the session of an abandoned attempt over a new connection, since
  /// the one of the attempt is closed.
  ///
  /// greetd keeps its session locked while a PAM module works, so its answer
  /// can wait for that module. Only this thread waits; the UI stays usable and
  /// the next attempt follows in the queue.
  fn release_session(&self) {
    match self.connect() {
      Ok(mut stream) => cancel_session(&mut stream),
      Err(error) => warn!(%error, "could not reach greetd to cancel the session"),
    }
  }

  /// Creates a greetd session for the selected user and session command.
  fn begin_session(
    &self,
    attempt: AttemptId,
    username: String,
    login: LoginRequest,
    initial_secret: Option<String>,
  ) -> Result<WorkerState, GreeterError> {
    let mut stream = self.connect()?;
    self
      .control
      .attach(attempt, &stream)
      .map_err(GreeterError::Connect)?;
    info!(%username, "connected to greetd");

    Request::CreateSession { username }.write_to(&mut stream)?;
    self.handle_responses(attempt, stream, login, initial_secret)
  }

  /// Posts one authentication response and continues processing greetd output.
  fn send_auth_response(
    &self,
    attempt: AttemptId,
    mut stream: UnixStream,
    response: Option<String>,
    login: LoginRequest,
  ) -> Result<WorkerState, GreeterError> {
    Request::PostAuthMessageResponse { response }.write_to(&mut stream)?;
    self.handle_responses(attempt, stream, login, None)
  }

  /// Consumes greetd responses until the protocol needs UI input or terminates.
  ///
  /// Informational and error messages are acknowledged immediately. The first
  /// secret prompt is answered with `pending_secret` when the user already typed
  /// a password. Other secret and visible prompts return an `Authenticating`
  /// state that keeps the stream, so subsequent UI input can continue the same
  /// protocol exchange.
  fn handle_responses(
    &self,
    attempt: AttemptId,
    mut stream: UnixStream,
    login: LoginRequest,
    mut pending_secret: Option<String>,
  ) -> Result<WorkerState, GreeterError> {
    let events = self.events_of(attempt);
    loop {
      match Response::read_from(&mut stream)? {
        Response::Success => {
          // A cancellation that came first wins: `settle` releases the session.
          if self.control.commit(attempt) {
            start_authenticated_session(&mut stream, &login, &events)?;
          }
          return Ok(WorkerState::Disconnected);
        }
        Response::Error {
          error_type,
          description,
        } => {
          report_greetd_error(&mut stream, error_type, description, &events);
          return Ok(WorkerState::Disconnected);
        }
        Response::AuthMessage {
          auth_message_type,
          auth_message,
        } => match auth_message_type {
          AuthMessageType::Secret if pending_secret.is_some() => {
            Request::PostAuthMessageResponse {
              response: pending_secret.take(),
            }
            .write_to(&mut stream)?;
          }
          AuthMessageType::Secret | AuthMessageType::Visible => {
            // Returning after a prompt prevents reading past the point where
            // greetd expects user input.
            events.send(Event::AuthMessage(AuthPrompt {
              message: auth_message,
              secret: matches!(auth_message_type, AuthMessageType::Secret),
            }));
            return Ok(WorkerState::Authenticating {
              attempt,
              stream,
              login,
            });
          }
          AuthMessageType::Info | AuthMessageType::Error => {
            // Non-interactive messages must be acknowledged to unblock greetd.
            events.send(Event::PamMessage {
              text: auth_message,
              is_error: matches!(auth_message_type, AuthMessageType::Error),
            });
            Request::PostAuthMessageResponse { response: None }.write_to(&mut stream)?;
          }
        },
      }
    }
  }
}

/// Starts the user session after a successful authentication: maps the
/// handoff splash, starts the DRM handoff surface, asks greetd to start the
/// session and, once it accepts, hands the display over.
fn start_authenticated_session(
  stream: &mut UnixStream,
  login: &LoginRequest,
  events: &AttemptEvents<'_>,
) -> Result<(), GreeterError> {
  let LoginRequest {
    session_uid,
    session,
    theme,
    accent,
  } = login;
  let accent = accent.as_deref();
  // Authentication succeeded, so the selected session is handed to
  // greetd rather than launched by the greeter process itself.
  info!(session = %session.id, monotonic_ns = monotonic_ns(), "authentication succeeded");
  handoff::mark("greeter.auth-succeeded");
  // The overlay must be mapped while Kitty and the greeter compositor
  // are still alive. A Wayland client cannot survive their later DRM
  // handover, but it eliminates the pre-handover empty screen. It only
  // hides the switch, so an authenticated user still logs in without it.
  // Its first frame is awaited below, while the DRM surface also starts.
  let starting_splash = WaylandSplash::spawn(theme, accent);
  // The DRM surface must be listening before the greeter compositor exits,
  // because it waits for that compositor to release DRM master. A session that
  // never asks for the display back starts without it: the output goes dark
  // for a moment, but its compositor finds DRM master free.
  let drm_handoff = if session.releases_drm_handoff() {
    match DrmHandoff::start(theme, accent, *session_uid) {
      Ok(handoff) => {
        handoff::mark("greeter.handoff-listening");
        Some(handoff)
      }
      Err(error) => {
        error!(%error, "could not start the DRM handoff surface; continuing without it");
        None
      }
    }
  } else {
    handoff::mark("greeter.handoff-skipped");
    None
  };
  let splash = match starting_splash.and_then(StartingSplash::wait_for_frame) {
    Ok(splash) => {
      handoff::mark("greeter.splash-ready");
      Some(splash)
    }
    Err(error) => {
      error!(%error, "could not start the greeter handoff splash; continuing without it");
      None
    }
  };
  events.send(Event::SessionStarting);
  Request::StartSession {
    cmd: session.command.clone(),
    env: session.launch_env(),
  }
  .write_to(stream)?;

  match Response::read_from(stream)? {
    Response::Success => {
      info!(session = %session.id, "session started");
      handoff::mark("greeter.session-started");
      handoff::record_session_started();
      // greetd terminates the greeter session after accepting the user
      // command. Keep the splash parented here until that SIGTERM, so
      // terminal cleanup cannot uncover the compositor in between.
      if let Some(splash) = splash {
        splash.detach();
      }
      events.send(Event::SessionStarted);
      // The DRM handoff surface takes the display while the greeter
      // compositor is still alive but inactive, so the output keeps its
      // signal. Without that, the compositor exits as before and turns
      // the outputs off.
      let handoff_took_display = drm_handoff.is_some()
        && match handoff::leave_vt().and_then(|()| handoff::wait_for_handoff_frame()) {
          Ok(()) => true,
          Err(error) => {
            warn!(%error, "the DRM handoff surface did not take the display before the compositor exit");
            // The greeter log lives in the greeter's runtime directory,
            // which logind removes at logout; the timing log survives it.
            handoff::mark(&format!("greeter.handoff-takeover-failed error={error:#}"));
            false
          }
        };
      // greetd starts the user session only after the greeter session
      // ends, and gives it 5 seconds before killing it. The compositor
      // does not leave on that SIGTERM. Once the handoff surface shows
      // the frame, the session ends without waiting for the compositor's
      // exit; otherwise the greeter waits for it as before.
      if handoff_took_display {
        if let Some(handoff) = drm_handoff {
          handoff.detach();
        }
        handoff::end_greeter_compositor();
      } else {
        if let Some(handoff) = drm_handoff {
          handoff.cancel();
        }
        handoff::exit_greeter_compositor();
      }
    }
    Response::Error {
      error_type: _,
      description,
    } => {
      error!(session = %session.id, "session start failed");
      if let Some(handoff) = drm_handoff {
        handoff.cancel();
      }
      // A failed StartSession still owns greetd's configuring slot on
      // some PAM/session-manager paths. Explicitly cancel it before
      // notifying the UI so the next login can create a fresh session.
      cancel_session(stream);
      events.send(Event::LoginFailed(description));
    }
    Response::AuthMessage { .. } => {
      if let Some(handoff) = drm_handoff {
        handoff.cancel();
      }
      // Authentication after StartSession is a protocol violation. The
      // best-effort cancellation keeps a malformed backend response
      // from poisoning the next login attempt.
      cancel_session(stream);
      events.send(Event::LoginFailed(
        "greetd requested authentication after StartSession.".into(),
      ));
    }
  }
  Ok(())
}

/// Cancels the failed session and tells the UI whether the password was
/// rejected or greetd failed for another reason.
fn report_greetd_error(
  stream: &mut UnixStream,
  error_type: ErrorType,
  description: String,
  events: &AttemptEvents<'_>,
) {
  // greetd documents automatic cleanup for errors, but an explicit
  // CancelSession is required for reliable recovery across PAM stacks
  // and daemon versions. Consume its response before exposing failure
  // to the UI, preventing a rapid retry from racing cleanup.
  cancel_session(stream);
  if matches!(error_type, ErrorType::AuthError) {
    info!("authentication failed");
    events.send(Event::AuthFailed(description));
  } else {
    warn!(%description, "greetd returned an error");
    events.send(Event::LoginFailed(description));
  }
}

/// Releases the session currently owned by the greetd IPC connection.
///
/// Cancellation is deliberately best-effort: the original response may have
/// already caused greetd to tear the session down, in which case the socket
/// can legitimately reject this cleanup request. Any cleanup failure is
/// logged without replacing the authentication error shown to the user.
fn cancel_session(stream: &mut UnixStream) {
  if let Err(error) = Request::CancelSession.write_to(stream) {
    warn!(%error, "could not request greetd session cancellation");
    return;
  }

  match Response::read_from(stream) {
    Ok(Response::Success) => info!("greetd session cancelled"),
    Ok(Response::Error { description, .. }) => {
      warn!(%description, "greetd rejected session cancellation");
    }
    Ok(Response::AuthMessage { .. }) => {
      warn!("greetd returned an authentication prompt while cancelling");
    }
    Err(error) => warn!(%error, "could not read greetd cancellation response"),
  }
}

#[cfg(test)]
mod tests;
