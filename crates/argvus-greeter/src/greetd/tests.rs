use super::{
  fake::{FakeGreetd, Step, wait_until},
  *,
};
use std::{sync::mpsc, time::Duration};

fn login_request() -> LoginRequest {
  LoginRequest {
    session_uid: 1234,
    session: Session {
      id: "test".into(),
      name: "Test".into(),
      command: vec!["/bin/true".into()],
      is_default: false,
      kind: crate::session::SessionKind::Wayland,
      desktop_names: vec![],
    },
    theme: "argvus-dark".into(),
    accent: None,
  }
}

fn begin(attempt: AttemptId, username: &str, secret: Option<&str>) -> Command {
  Command::Begin {
    attempt,
    username: username.into(),
    login: login_request(),
    initial_secret: secret.map(str::to_owned),
  }
}

struct Client {
  commands: Sender<Command>,
  events: Receiver<AttemptEvent>,
  control: AttemptControl,
}

impl Client {
  fn connect(greetd: &FakeGreetd) -> Self {
    let (commands, worker_commands) = mpsc::channel();
    let (worker_events, events) = mpsc::channel();
    let control = AttemptControl::default();
    greetd.spawn_worker(worker_commands, worker_events, control.clone());
    Self {
      commands,
      events,
      control,
    }
  }

  fn next_event(&self) -> AttemptEvent {
    self.events.recv_timeout(Duration::from_secs(5)).unwrap()
  }

  fn cancel(&self, attempt: AttemptId) {
    assert!(self.control.cancel(attempt));
    self.commands.send(Command::Cancel(attempt)).unwrap();
  }
}

#[test]
fn p10_authenticated_account_uid_survives_prompt_continuations() {
  let (stream, mut daemon) = UnixStream::pair().unwrap();
  let (events, _received) = mpsc::channel();
  let worker = Worker {
    socket: None,
    events,
    control: AttemptControl::default(),
  };
  let attempt = AttemptId::default().next();
  let mut exchange = (stream, login_request());
  for _ in 0..2 {
    Response::AuthMessage {
      auth_message_type: AuthMessageType::Secret,
      auth_message: "Password".into(),
    }
    .write_to(&mut daemon)
    .unwrap();
    let state = worker
      .handle_responses(attempt, exchange.0, exchange.1, None)
      .unwrap();
    let WorkerState::Authenticating { stream, login, .. } = state else {
      panic!("the prompt ended the exchange");
    };
    assert_eq!(login.session_uid, 1234);
    exchange = (stream, login);
  }
}

#[test]
fn typed_password_answers_the_first_secret_prompt_inside_the_worker() {
  let greetd = FakeGreetd::start([(
    "alice",
    vec![Step::Secret("Password"), Step::Secret("Verification code")],
  )]);
  let client = Client::connect(&greetd);
  let attempt = AttemptId::default().next();
  client
    .commands
    .send(begin(attempt, "alice", Some("typed secret")))
    .unwrap();

  // Only the second prompt reaches the UI.
  let received = client.next_event();
  assert_eq!(received.attempt, attempt);
  assert!(matches!(
    received.event,
    Event::AuthMessage(prompt) if prompt.message == "Verification code"
  ));
  assert_eq!(
    greetd.requests(),
    ["create alice", "answer alice typed secret"]
  );
}

#[test]
fn an_answer_of_another_attempt_never_reaches_greetd() {
  let greetd = FakeGreetd::start([("alice", vec![Step::Secret("Password")])]);
  let client = Client::connect(&greetd);
  let first = AttemptId::default().next();
  client.commands.send(begin(first, "alice", None)).unwrap();
  assert!(matches!(client.next_event().event, Event::AuthMessage(_)));

  let second = first.next();
  client
    .commands
    .send(Command::AuthResponse {
      attempt: second,
      response: Some("secret of bob".into()),
    })
    .unwrap();
  let received = client.next_event();
  assert_eq!(received.attempt, second);
  assert!(matches!(received.event, Event::AuthPromptUnavailable));
  assert_eq!(greetd.requests(), ["create alice"]);
}

#[test]
fn cancelling_an_open_prompt_frees_greetd_for_the_next_account() {
  let greetd = FakeGreetd::start([
    ("alice", vec![Step::Secret("Password")]),
    ("bob", vec![Step::Secret("Password")]),
  ]);
  let client = Client::connect(&greetd);
  let first = AttemptId::default().next();
  client.commands.send(begin(first, "alice", None)).unwrap();
  assert!(matches!(client.next_event().event, Event::AuthMessage(_)));

  client.cancel(first);
  let second = first.next();
  client.commands.send(begin(second, "bob", None)).unwrap();
  let received = client.next_event();
  assert_eq!(received.attempt, second);
  assert!(matches!(received.event, Event::AuthMessage(_)));
  assert_eq!(greetd.requests(), ["create alice", "cancel", "create bob"]);
}

#[test]
fn cancelling_while_pam_works_wakes_the_worker_and_starts_no_session() {
  let greetd = FakeGreetd::start([
    ("alice", vec![Step::Work, Step::Succeed]),
    ("bob", vec![Step::Secret("Password")]),
  ]);
  let client = Client::connect(&greetd);
  let first = AttemptId::default().next();
  client.commands.send(begin(first, "alice", None)).unwrap();
  greetd.wait_for_request("create alice");

  client.cancel(first);
  let second = first.next();
  client.commands.send(begin(second, "bob", None)).unwrap();
  greetd.finish_pam_work();
  let received = client.next_event();
  assert_eq!(
    received.attempt, second,
    "the cancelled attempt reported an event"
  );
  assert!(matches!(received.event, Event::AuthMessage(_)));
  assert_eq!(greetd.requests(), ["create alice", "cancel", "create bob"]);
}

#[test]
fn an_attempt_cancelled_in_the_queue_never_reaches_greetd() {
  let greetd = FakeGreetd::start([
    ("alice", vec![Step::Secret("Password")]),
    ("bob", vec![Step::Secret("Password")]),
  ]);
  let client = Client::connect(&greetd);
  let first = AttemptId::default().next();
  assert!(client.control.cancel(first));
  client.commands.send(begin(first, "alice", None)).unwrap();
  client.commands.send(Command::Cancel(first)).unwrap();
  client
    .commands
    .send(begin(first.next(), "bob", None))
    .unwrap();
  wait_until("the prompt of bob", || {
    client
      .events
      .try_recv()
      .is_ok_and(|received| matches!(received.event, Event::AuthMessage(_)))
  });
  assert_eq!(greetd.requests(), ["create bob"]);
}

#[test]
fn an_attempt_is_either_cancelled_or_started() {
  let attempt = AttemptId::default().next();

  let control = AttemptControl::default();
  assert!(control.commit(attempt));
  assert!(!control.cancel(attempt), "the session is already starting");
  assert!(control.cancel(attempt.next()));

  let control = AttemptControl::default();
  assert!(control.cancel(attempt));
  assert!(!control.commit(attempt), "the user gave the attempt up");
  assert!(control.commit(attempt.next()));
}
