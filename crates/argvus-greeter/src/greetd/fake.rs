//! A scripted greetd on a real Unix socket, for tests.
//!
//! It keeps the rules of greetd 0.10.3 that the login flow depends on:
//!
//! - only one session is configured at a time, for all connections;
//! - a failed session, or one whose client disconnected while greetd waited for
//!   a request, stays configured until `CancelSession`;
//! - the session is locked while PAM works, so other requests wait for it;
//! - a response that cannot be delivered cancels the session.
//!
//! No script may let an attempt succeed unless the test cancels it: the worker
//! would start the real handoff programs.

use super::{AttemptControl, AttemptEvent, Command, spawn_worker_on};
use greetd_ipc::{AuthMessageType, ErrorType, Request, Response, codec::SyncCodec};
use std::{
  collections::{HashMap, VecDeque},
  fs,
  os::unix::net::{UnixListener, UnixStream},
  path::PathBuf,
  sync::{
    Arc, Condvar, Mutex,
    atomic::{AtomicU32, Ordering},
    mpsc::{Receiver, Sender},
  },
  thread,
  time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(5);

/// What PAM does next for an account.
#[derive(Debug, Clone)]
pub(crate) enum Step {
  Secret(&'static str),
  Visible(&'static str),
  Info(&'static str),
  Error(&'static str),
  /// Works until `FakeGreetd::finish_pam_work`.
  Work,
  Reject(&'static str),
  Succeed,
}

struct Conversation {
  username: String,
  steps: VecDeque<Step>,
}

struct Daemon {
  scripts: HashMap<&'static str, Vec<Step>>,
  configuring: Mutex<Option<Conversation>>,
  requests: Mutex<Vec<String>>,
  pam_is_done: Mutex<bool>,
  pam_done: Condvar,
}

pub(crate) struct FakeGreetd {
  directory: PathBuf,
  daemon: Arc<Daemon>,
}

impl FakeGreetd {
  pub(crate) fn start<const N: usize>(scripts: [(&'static str, Vec<Step>); N]) -> Self {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let directory = std::env::temp_dir().join(format!(
      "greetd-{}-{}",
      std::process::id(),
      NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&directory).unwrap();
    let listener = UnixListener::bind(directory.join("sock")).unwrap();
    let daemon = Arc::new(Daemon {
      scripts: HashMap::from(scripts),
      configuring: Mutex::new(None),
      requests: Mutex::new(Vec::new()),
      pam_is_done: Mutex::new(false),
      pam_done: Condvar::new(),
    });
    let served = Arc::clone(&daemon);
    thread::spawn(move || {
      for stream in listener.incoming().map_while(Result::ok) {
        let served = Arc::clone(&served);
        thread::spawn(move || served.serve(stream));
      }
    });
    Self { directory, daemon }
  }

  /// Runs the real worker against this daemon.
  pub(crate) fn spawn_worker(
    &self,
    commands: Receiver<Command>,
    events: Sender<AttemptEvent>,
    control: AttemptControl,
  ) {
    let socket = self.directory.join("sock").into_os_string();
    spawn_worker_on(Some(socket), commands, events, control);
  }

  /// Ends every `Step::Work`, current and future.
  pub(crate) fn finish_pam_work(&self) {
    *self.daemon.pam_is_done.lock().unwrap() = true;
    self.daemon.pam_done.notify_all();
  }

  /// The requests received so far, in order.
  pub(crate) fn requests(&self) -> Vec<String> {
    self.daemon.requests.lock().unwrap().clone()
  }

  pub(crate) fn wait_for_request(&self, request: &str) {
    wait_until(request, || {
      self.requests().iter().any(|seen| seen == request)
    });
  }
}

impl Drop for FakeGreetd {
  fn drop(&mut self) {
    self.finish_pam_work();
    let _ = fs::remove_dir_all(&self.directory);
  }
}

/// Polls `condition` and fails the test when it does not become true.
pub(crate) fn wait_until(what: &str, mut condition: impl FnMut() -> bool) {
  let deadline = Instant::now() + TIMEOUT;
  while !condition() {
    assert!(Instant::now() < deadline, "timed out waiting for: {what}");
    thread::sleep(Duration::from_millis(2));
  }
}

impl Daemon {
  fn serve(&self, mut stream: UnixStream) {
    // The end of the connection alone does not cancel the session.
    while let Ok(request) = Request::read_from(&mut stream) {
      let response = self.respond(request);
      if response.write_to(&mut stream).is_err() {
        *self.configuring.lock().unwrap() = None;
        return;
      }
    }
  }

  fn record(&self, request: String) {
    self.requests.lock().unwrap().push(request);
  }

  fn respond(&self, request: Request) -> Response {
    match request {
      Request::CreateSession { username } => {
        self.record(format!("create {username}"));
        let mut configuring = self.configuring.lock().unwrap();
        if configuring.is_some() {
          return failure(ErrorType::Error, "a session is already being configured");
        }
        let steps = self.scripts[username.as_str()].clone().into();
        *configuring = Some(Conversation { username, steps });
        self.advance(&mut configuring)
      }
      Request::PostAuthMessageResponse { response } => {
        let mut configuring = self.configuring.lock().unwrap();
        let account = configuring
          .as_ref()
          .map_or("nobody", |conversation| conversation.username.as_str());
        if let Some(response) = response {
          self.record(format!("answer {account} {response}"));
        }
        self.advance(&mut configuring)
      }
      Request::StartSession { .. } => {
        self.record("start".to_owned());
        failure(ErrorType::Error, "the fake greetd starts no session")
      }
      Request::CancelSession => {
        *self.configuring.lock().unwrap() = None;
        self.record("cancel".to_owned());
        Response::Success
      }
    }
  }

  /// Runs the script up to the next response. The caller holds the session
  /// lock, as greetd does while it waits for PAM.
  fn advance(&self, configuring: &mut Option<Conversation>) -> Response {
    let Some(conversation) = configuring else {
      return failure(ErrorType::Error, "no session under configuration");
    };
    loop {
      return match conversation.steps.pop_front().expect("the script ended") {
        Step::Secret(text) => message(AuthMessageType::Secret, text),
        Step::Visible(text) => message(AuthMessageType::Visible, text),
        Step::Info(text) => message(AuthMessageType::Info, text),
        Step::Error(text) => message(AuthMessageType::Error, text),
        Step::Work => {
          let done = self.pam_is_done.lock().unwrap();
          drop(self.pam_done.wait_while(done, |done| !*done).unwrap());
          continue;
        }
        Step::Reject(description) => failure(ErrorType::AuthError, description),
        Step::Succeed => Response::Success,
      };
    }
  }
}

fn message(auth_message_type: AuthMessageType, text: &str) -> Response {
  Response::AuthMessage {
    auth_message_type,
    auth_message: text.to_owned(),
  }
}

fn failure(error_type: ErrorType, description: &str) -> Response {
  Response::Error {
    error_type,
    description: description.to_owned(),
  }
}
