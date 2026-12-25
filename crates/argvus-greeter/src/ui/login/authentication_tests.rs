//! The login form against the real worker and a scripted greetd.

use super::{tests::input_test_app, *};
use crate::{
  greetd::fake::{FakeGreetd, Step, wait_until},
  session::SessionKind,
};
use std::sync::mpsc;

fn login_form(greetd: &FakeGreetd) -> LoginApp {
  let mut app = input_test_app();
  let (commands, worker_commands) = mpsc::channel();
  let (worker_events, events) = mpsc::channel();
  greetd.spawn_worker(worker_commands, worker_events, app.control.clone());
  app.commands = commands;
  app.events = events;
  app.users = ["alice", "bob"]
    .into_iter()
    .zip(1000..)
    .map(|(username, uid)| User {
      username: username.to_owned(),
      uid,
      display_name: username.to_owned(),
      avatar: None,
    })
    .collect();
  app.sessions = ["first", "second"]
    .into_iter()
    .map(|id| Session {
      id: id.to_owned(),
      name: id.to_owned(),
      command: vec!["/bin/true".to_owned()],
      is_default: false,
      kind: SessionKind::Wayland,
      desktop_names: vec![],
    })
    .collect();
  app.focus = Focus::Password;
  app
}

fn press(app: &mut LoginApp, code: KeyCode) {
  app.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}

fn type_text(app: &mut LoginApp, text: &str) {
  for character in text.chars() {
    press(app, KeyCode::Char(character));
  }
}

fn wait_for_prompt(app: &mut LoginApp) {
  wait_until("a prompt", || {
    app.poll_events();
    app.waiting_for_prompt
  });
}

fn wait_for_end(app: &mut LoginApp) {
  wait_until("the end of the attempt", || {
    app.poll_events();
    app.active_attempt.is_none()
  });
}

fn status(app: &LoginApp) -> &str {
  app.status.as_ref().map_or("", |(text, _)| text)
}

#[test]
fn bug_001_the_password_of_another_account_never_answers_the_open_prompt() {
  let greetd = FakeGreetd::start([
    ("alice", vec![Step::Secret("Password:")]),
    (
      "bob",
      vec![
        Step::Secret("Password:"),
        Step::Reject("pam_authenticate: AUTH_ERR"),
      ],
    ),
  ]);
  let mut app = login_form(&greetd);
  press(&mut app, KeyCode::Enter);
  wait_for_prompt(&mut app);

  press(&mut app, KeyCode::Esc);
  assert_eq!(app.focus, Focus::User);
  assert_eq!(status(&app), app.i18n.tr("authentication_cancelled"));
  press(&mut app, KeyCode::Down);
  press(&mut app, KeyCode::Tab);
  type_text(&mut app, "bobsecret");
  press(&mut app, KeyCode::Enter);
  wait_for_end(&mut app);

  assert_eq!(
    greetd.requests(),
    [
      "create alice",
      "cancel",
      "create bob",
      "answer bob bobsecret",
      "cancel"
    ]
  );
}

#[test]
fn bug_001_moving_to_another_account_cancels_the_open_prompt() {
  let greetd = FakeGreetd::start([("alice", vec![Step::Secret("Password:")])]);
  let mut app = login_form(&greetd);
  press(&mut app, KeyCode::Enter);
  wait_for_prompt(&mut app);
  type_text(&mut app, "typed");

  app.focus = Focus::User;
  press(&mut app, KeyCode::Down);
  assert_eq!(app.selected_user, 1);
  assert!(app.active_attempt.is_none());
  assert!(app.password.is_empty());
  greetd.wait_for_request("cancel");
}

#[test]
fn bug_005_changing_the_session_cancels_the_open_prompt() {
  let greetd = FakeGreetd::start([("alice", vec![Step::Secret("Password:")])]);
  let mut app = login_form(&greetd);
  press(&mut app, KeyCode::Enter);
  wait_for_prompt(&mut app);

  app.focus = Focus::Session;
  let previous = app.selected_session;
  press(&mut app, KeyCode::Right);
  assert_ne!(app.selected_session, previous);
  assert!(app.active_attempt.is_none());
  greetd.wait_for_request("cancel");
}

#[test]
fn bug_006_the_reason_pam_gives_stays_with_the_failure() {
  let greetd = FakeGreetd::start([(
    "alice",
    vec![
      Step::Error("The account is locked due to 3 failed logins."),
      Step::Info("(9 minutes left to unlock)"),
      Step::Secret("Password:"),
      Step::Reject("pam_authenticate: AUTH_ERR"),
    ],
  )]);
  let mut app = login_form(&greetd);
  let locked = app.i18n.tr("account_locked");
  press(&mut app, KeyCode::Enter);
  wait_for_prompt(&mut app);
  assert!(
    status(&app).starts_with(&locked),
    "the prompt hid the reason: {}",
    status(&app)
  );

  type_text(&mut app, "secret");
  press(&mut app, KeyCode::Enter);
  wait_for_end(&mut app);
  let text = status(&app);
  assert!(text.starts_with(&locked), "{text}");
  assert!(text.contains('9'), "{text}");
  assert!(
    text.ends_with(&app.i18n.tr("authentication_failed")),
    "{text}"
  );
  assert!(!text.contains("AUTH_ERR"), "{text}");
}

#[test]
fn bug_007_a_pam_error_message_does_not_unlock_the_form() {
  let greetd = FakeGreetd::start([(
    "alice",
    vec![
      Step::Error("Site notice"),
      Step::Work,
      Step::Reject("pam_authenticate: AUTH_ERR"),
    ],
  )]);
  let mut app = login_form(&greetd);
  press(&mut app, KeyCode::Enter);
  wait_until("the PAM message", || {
    app.poll_events();
    status(&app) == "Site notice"
  });
  assert!(app.active_attempt.is_some());
  press(&mut app, KeyCode::Enter);
  greetd.finish_pam_work();
  wait_for_end(&mut app);
  assert_eq!(greetd.requests(), ["create alice", "cancel"]);
}

#[test]
fn bug_014_escape_leaves_an_attempt_while_pam_works() {
  let greetd = FakeGreetd::start([
    ("alice", vec![Step::Work, Step::Succeed]),
    ("bob", vec![Step::Secret("Password:")]),
  ]);
  let mut app = login_form(&greetd);
  press(&mut app, KeyCode::Enter);
  greetd.wait_for_request("create alice");

  // PAM is still working, and the form is usable again at once.
  press(&mut app, KeyCode::Esc);
  assert!(app.active_attempt.is_none());
  press(&mut app, KeyCode::Down);
  app.focus = Focus::Password;
  press(&mut app, KeyCode::Enter);
  greetd.finish_pam_work();
  wait_for_prompt(&mut app);
  assert_eq!(greetd.requests(), ["create alice", "cancel", "create bob"]);
}

#[test]
fn a_session_that_is_starting_can_no_longer_be_cancelled() {
  let greetd = FakeGreetd::start([("alice", vec![Step::Work, Step::Reject("late")])]);
  let mut app = login_form(&greetd);
  press(&mut app, KeyCode::Enter);
  let attempt = app.active_attempt.unwrap();
  assert!(app.control.commit(attempt));

  press(&mut app, KeyCode::Esc);
  assert_eq!(app.active_attempt, Some(attempt));
  assert_eq!(app.focus, Focus::Password);
  app.focus = Focus::User;
  press(&mut app, KeyCode::Down);
  assert_eq!(app.selected_user, 0);
}

#[test]
fn a_password_typed_after_a_visible_prompt_is_hidden_again() {
  let greetd = FakeGreetd::start([("alice", vec![Step::Visible("Code:")])]);
  let mut app = login_form(&greetd);
  press(&mut app, KeyCode::Enter);
  wait_for_prompt(&mut app);
  assert!(!app.prompt.secret);
  press(&mut app, KeyCode::Esc);
  assert!(app.prompt.secret);
}

#[test]
fn bug_003_the_invalid_configuration_is_shown_unless_login_is_impossible() {
  let greetd = FakeGreetd::start([]);
  let mut app = login_form(&greetd);
  app.status = None;
  app.warn_invalid_config();
  assert_eq!(status(&app), app.i18n.tr("config_invalid"));
  assert_ne!(status(&app), "config_invalid", "missing translation");

  // Without accounts, that reason matters more.
  let mut empty = input_test_app();
  empty.warn_invalid_config();
  assert_eq!(status(&empty), empty.i18n.tr("no_local_login_users"));
}

#[test]
fn imp_004_the_password_field_shows_the_layout_or_caps_lock() {
  let mut app = input_test_app();
  let caps_lock_on = app.i18n.tr("caps_lock_on");
  let mut screen = |keyboard| {
    app.keyboard = keyboard;
    // The smallest size the login screen accepts.
    let backend =
      ratatui::backend::TestBackend::new(argvus_tui::MIN_WIDTH, argvus_tui::MIN_HEIGHT + 4);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    let cells = terminal.backend().buffer().content().iter();
    cells.map(|cell| cell.symbol()).collect::<String>()
  };
  let state = |caps_lock| {
    Some(KeyboardState {
      layout: Some("Portuguese (Brazil)".to_owned()),
      caps_lock,
    })
  };

  // The icon tells that the name is the one of a keyboard layout.
  assert!(screen(state(false)).contains("󰌌 Portuguese (Brazil)"));
  let locked = screen(state(true));
  assert!(locked.contains(&format!("󰌌 {caps_lock_on}")));
  assert!(!locked.contains("Portuguese (Brazil)"));
  assert!(!screen(None).contains('󰌌'));
}

#[test]
fn bug_016_shortcuts_never_type_into_the_password() {
  let mut app = input_test_app();
  app.focus = Focus::Password;
  type_text(&mut app, "Segredo");
  for (character, modifiers) in [
    ('x', KeyModifiers::ALT),
    ('a', KeyModifiers::CONTROL),
    ('c', KeyModifiers::CONTROL),
    ('v', KeyModifiers::SUPER),
  ] {
    app.handle_key(KeyEvent::new(KeyCode::Char(character), modifiers));
    assert_eq!(app.password, "Segredo");
  }
  app.handle_key(KeyEvent::new(KeyCode::Char('Ç'), KeyModifiers::SHIFT));
  assert_eq!(app.password, "SegredoÇ");
  app.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
  assert!(app.password.is_empty());
}
