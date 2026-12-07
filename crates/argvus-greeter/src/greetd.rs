//! Minimal greetd IPC client used by the login application.
//!
//! Authentication is deliberately isolated on a worker thread. The Ratatui
//! event loop must remain responsive while greetd waits for PAM responses, and
//! the UI should communicate through typed commands/events rather than owning
//! a Unix socket directly.

use crate::{
  handoff::{self, DrmHandoff, WaylandSplash},
  session::Session,
};
use argvus_system::monotonic_ns;
use greetd_ipc::{
  AuthMessageType, ErrorType, Request, Response,
  codec::{Error as CodecError, SyncCodec},
};
use std::{
  env,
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
    username: String,
    session_uid: u32,
    session: Session,
    theme: String,
    accent: Option<String>,
    /// The password typed before the session request. The worker answers the
    /// first secret prompt with it directly, without a round trip through the
    /// UI event loop.
    initial_secret: Option<String>,
  },
  AuthResponse(Option<String>),
}

/// Notifications sent by the worker back to the UI.
#[derive(Debug, Clone)]
pub enum Event {
  Ready,
  AuthMessage(AuthPrompt),
  Info(String),
  Error(String),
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

/// Starts the background worker and returns immediately.
///
/// The worker owns the mutable IPC state. If the command channel closes, the
/// thread exits naturally because the parent application is no longer able to
/// request authentication.
pub fn spawn_worker(commands: Receiver<Command>, events: Sender<Event>) {
  thread::spawn(move || {
    // Ready is an informational event, but sending it establishes that the
    // worker was created before the UI begins issuing commands.
    let _ = events.send(Event::Ready);
    // Disconnected is the safe state after every failed or completed exchange.
    let mut state = WorkerState::Disconnected;

    while let Ok(command) = commands.recv() {
      match command {
        Command::Begin {
          username,
          session_uid,
          session,
          theme,
          accent,
          initial_secret,
        } => {
          // greetd allows only one CreateSession exchange per worker at a
          // time. Keep the existing socket when a repeated UI event arrives;
          // replacing it would abandon the in-flight authentication and make
          // every subsequent attempt appear to be concurrently configured.
          if matches!(&state, WorkerState::Authenticating { .. }) {
            warn!(%username, "ignoring duplicate greetd session request");
            continue;
          }
          // A failed begin operation must not leave a partially initialized
          // socket available for a later password submission.
          let begin = BeginRequest {
            username,
            session_uid,
            session,
            theme,
            accent,
            initial_secret,
          };
          state = match begin_session(begin, &events) {
            Ok(state) => state,
            Err(error) => {
              warn!(%error, "could not begin greetd session");
              let _ = events.send(Event::GreeterUnavailable);
              WorkerState::Disconnected
            }
          };
        }
        Command::AuthResponse(response) => {
          // Responses are valid only while greetd is waiting for an answer to
          // an authentication prompt.
          let WorkerState::Authenticating {
            mut stream,
            session,
            theme,
            accent,
            session_uid,
          } = state
          else {
            let _ = events.send(Event::AuthPromptUnavailable);
            state = WorkerState::Disconnected;
            continue;
          };

          state = match send_auth_response(
            &mut stream,
            response,
            session,
            theme,
            accent,
            session_uid,
            &events,
          ) {
            Ok(next) => next,
            Err(error) => {
              warn!(%error, "authentication exchange failed");
              let _ = events.send(Event::GreeterUnavailable);
              WorkerState::Disconnected
            }
          };
        }
      }
    }
  });
}

/// Internal state of the greetd protocol exchange.
enum WorkerState {
  Disconnected,
  Authenticating {
    stream: UnixStream,
    session: Session,
    theme: String,
    accent: Option<String>,
    session_uid: u32,
  },
}

/// The values of one `Command::Begin`.
struct BeginRequest {
  username: String,
  session_uid: u32,
  session: Session,
  theme: String,
  accent: Option<String>,
  initial_secret: Option<String>,
}

/// Creates a greetd session for the selected user and session command.
fn begin_session(
  request: BeginRequest,
  events: &Sender<Event>,
) -> Result<WorkerState, GreeterError> {
  let BeginRequest {
    username,
    session_uid,
    session,
    theme,
    accent,
    mut initial_secret,
  } = request;
  // greetd provides the socket path through the environment of the greeter
  // process; no socket path is guessed because that could target the wrong
  // session manager instance.
  let socket = env::var("GREETD_SOCK").map_err(|_| GreeterError::MissingSocket)?;
  let mut stream = UnixStream::connect(socket).map_err(GreeterError::Connect)?;
  info!(%username, "connected to greetd");

  Request::CreateSession { username }.write_to(&mut stream)?;
  handle_response(
    &mut stream,
    session,
    theme,
    accent,
    session_uid,
    &mut initial_secret,
    events,
  )
}

/// Posts one authentication response and continues processing greetd output.
fn send_auth_response(
  stream: &mut UnixStream,
  response: Option<String>,
  session: Session,
  theme: String,
  accent: Option<String>,
  session_uid: u32,
  events: &Sender<Event>,
) -> Result<WorkerState, GreeterError> {
  Request::PostAuthMessageResponse { response }.write_to(stream)?;
  handle_response(
    stream,
    session,
    theme,
    accent,
    session_uid,
    &mut None,
    events,
  )
}

/// Consumes greetd responses until the protocol needs UI input or terminates.
///
/// Informational and error messages are acknowledged immediately. The first
/// secret prompt is answered with `pending_secret` when the user already typed
/// a password. Other secret and visible prompts return an `Authenticating`
/// state with a cloned stream so subsequent UI input can continue the same
/// protocol exchange.
fn handle_response(
  stream: &mut UnixStream,
  session: Session,
  theme: String,
  accent: Option<String>,
  session_uid: u32,
  pending_secret: &mut Option<String>,
  events: &Sender<Event>,
) -> Result<WorkerState, GreeterError> {
  loop {
    match Response::read_from(stream)? {
      Response::Success => {
        start_authenticated_session(
          stream,
          &session,
          &theme,
          accent.as_deref(),
          session_uid,
          events,
        )?;
        return Ok(WorkerState::Disconnected);
      }
      Response::Error {
        error_type,
        description,
      } => {
        report_greetd_error(stream, error_type, description, events);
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
          .write_to(stream)?;
        }
        AuthMessageType::Secret | AuthMessageType::Visible => {
          // Returning after a prompt prevents reading past the point where
          // greetd expects user input.
          let _ = events.send(Event::AuthMessage(AuthPrompt {
            message: auth_message,
            secret: matches!(auth_message_type, AuthMessageType::Secret),
          }));
          return Ok(WorkerState::Authenticating {
            stream: stream.try_clone().map_err(GreeterError::Connect)?,
            session,
            theme,
            accent,
            session_uid,
          });
        }
        AuthMessageType::Info => {
          // Non-interactive messages must be acknowledged to unblock greetd.
          let _ = events.send(Event::Info(auth_message));
          Request::PostAuthMessageResponse { response: None }.write_to(stream)?;
        }
        AuthMessageType::Error => {
          let _ = events.send(Event::Error(auth_message));
          Request::PostAuthMessageResponse { response: None }.write_to(stream)?;
        }
      },
    }
  }
}

/// Starts the user session after a successful authentication: maps the
/// handoff splash, starts the DRM handoff surface, asks greetd to start the
/// session and, once it accepts, hands the display over.
fn start_authenticated_session(
  stream: &mut UnixStream,
  session: &Session,
  theme: &str,
  accent: Option<&str>,
  session_uid: u32,
  events: &Sender<Event>,
) -> Result<(), GreeterError> {
  // Authentication succeeded, so the selected session is handed to
  // greetd rather than launched by the greeter process itself.
  info!(session = %session.id, monotonic_ns = monotonic_ns(), "authentication succeeded");
  handoff::mark("greeter.auth-succeeded");
  // The overlay must be mapped while Kitty and the greeter compositor
  // are still alive. A Wayland client cannot survive their later DRM
  // handover, but it eliminates the pre-handover empty screen. It only
  // hides the switch, so an authenticated user still logs in without it.
  let splash = match WaylandSplash::start(theme, accent) {
    Ok(splash) => {
      handoff::mark("greeter.splash-ready");
      Some(splash)
    }
    Err(error) => {
      error!(%error, "could not start the greeter handoff splash; continuing without it");
      None
    }
  };
  // The DRM surface must be listening before the greeter compositor exits,
  // because it waits for that compositor to release DRM master.
  let drm_handoff = match DrmHandoff::start(theme, accent, session_uid) {
    Ok(handoff) => {
      handoff::mark("greeter.handoff-listening");
      Some(handoff)
    }
    Err(error) => {
      error!(%error, "could not start the DRM handoff surface; continuing without it");
      None
    }
  };
  let _ = events.send(Event::SessionStarting);
  Request::StartSession {
    cmd: session.command.clone(),
    env: session.launch_env(),
  }
  .write_to(stream)?;

  match Response::read_from(stream)? {
    Response::Success => {
      info!(session = %session.id, "session started");
      handoff::mark("greeter.session-started");
      // greetd terminates the greeter session after accepting the user
      // command. Keep the splash parented here until that SIGTERM, so
      // terminal cleanup cannot uncover the compositor in between.
      if let Some(splash) = splash {
        splash.detach();
      }
      let _ = events.send(Event::SessionStarted);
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
      let _ = events.send(Event::Error(description));
    }
    Response::AuthMessage { .. } => {
      if let Some(handoff) = drm_handoff {
        handoff.cancel();
      }
      // Authentication after StartSession is a protocol violation. The
      // best-effort cancellation keeps a malformed backend response
      // from poisoning the next login attempt.
      cancel_session(stream);
      let _ = events.send(Event::Error(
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
  events: &Sender<Event>,
) {
  // greetd documents automatic cleanup for errors, but an explicit
  // CancelSession is required for reliable recovery across PAM stacks
  // and daemon versions. Consume its response before exposing failure
  // to the UI, preventing a rapid retry from racing cleanup.
  cancel_session(stream);
  if matches!(error_type, ErrorType::AuthError) {
    info!("authentication failed");
    let _ = events.send(Event::AuthFailed(description));
  } else {
    warn!(%description, "greetd returned an error");
    let _ = events.send(Event::Error(description));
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
mod tests {
  use super::*;

  #[test]
  fn p10_authenticated_account_uid_survives_prompt_continuations() {
    let (mut worker, mut daemon) = UnixStream::pair().unwrap();
    let (events, _) = std::sync::mpsc::channel();
    let session = Session {
      id: "test".into(),
      name: "Test".into(),
      command: vec!["/bin/true".into()],
      is_default: false,
      kind: crate::session::SessionKind::Wayland,
      desktop_names: vec![],
    };
    for _ in 0..2 {
      Response::AuthMessage {
        auth_message_type: AuthMessageType::Secret,
        auth_message: "Password".into(),
      }
      .write_to(&mut daemon)
      .unwrap();
      let state = handle_response(
        &mut worker,
        session.clone(),
        "argvus-dark".into(),
        None,
        1234,
        &mut None,
        &events,
      )
      .unwrap();
      assert!(matches!(
        state,
        WorkerState::Authenticating {
          session_uid: 1234,
          ..
        }
      ));
    }
  }

  #[test]
  fn typed_password_answers_the_first_secret_prompt_inside_the_worker() {
    let (mut worker, mut daemon) = UnixStream::pair().unwrap();
    let (events, received) = std::sync::mpsc::channel();
    let session = Session {
      id: "test".into(),
      name: "Test".into(),
      command: vec!["/bin/true".into()],
      is_default: false,
      kind: crate::session::SessionKind::Wayland,
      desktop_names: vec![],
    };
    for prompt in ["Password", "Verification code"] {
      Response::AuthMessage {
        auth_message_type: AuthMessageType::Secret,
        auth_message: prompt.into(),
      }
      .write_to(&mut daemon)
      .unwrap();
    }
    let mut pending = Some("typed secret".to_string());
    let state = handle_response(
      &mut worker,
      session,
      "argvus-dark".into(),
      None,
      1234,
      &mut pending,
      &events,
    )
    .unwrap();
    assert!(pending.is_none());
    assert!(matches!(
      Request::read_from(&mut daemon).unwrap(),
      Request::PostAuthMessageResponse { response: Some(secret) } if secret == "typed secret"
    ));
    // Only the second prompt reaches the UI.
    assert!(matches!(state, WorkerState::Authenticating { .. }));
    let prompts: Vec<_> = received
      .try_iter()
      .filter_map(|event| match event {
        Event::AuthMessage(prompt) => Some(prompt.message),
        _ => None,
      })
      .collect();
    assert_eq!(prompts, ["Verification code"]);
  }
}
