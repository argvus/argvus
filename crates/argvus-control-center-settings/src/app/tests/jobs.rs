//! Background jobs: what keeps the application open and what redraws it.

use super::*;

/// A job that runs until its sender is dropped, and that sender.
fn running<T: Send + 'static>(app: &App) -> (std::sync::mpsc::Sender<T>, JobHandle<T>) {
  let (sender, receiver) = std::sync::mpsc::channel();
  let job = app
    .jobs
    .spawn(move |_| receiver.recv().map_err(|error| error.to_string()));
  (sender, job)
}

#[test]
fn generating_a_gpg_key_blocks_the_exit() {
  let mut app = app(Page::GpgKeys);
  assert!(!app.has_pending_action());
  let (_sender, job) = running(&app);
  app.gpg_job = Some(job);
  assert!(app.has_pending_action());
}

#[test]
fn changing_the_window_mode_blocks_the_exit_but_reading_it_does_not() {
  for (mode, blocked) in [(Some("tile"), true), (None, false)] {
    let mut app = app(Page::GpgKeys);
    app.window_mode_job = None;
    app.window_mode_request(mode);
    // The request itself fails at once in tests; keep one running instead.
    let (_sender, job) = running(&app);
    app.window_mode_job = Some(job);
    assert_eq!(app.has_pending_action(), blocked, "{mode:?}");
    app.window_mode_job = None;
    assert!(!app.has_pending_action(), "{mode:?}: finished");
  }
}

#[test]
fn a_failed_locale_generation_redraws_the_screen_at_once() {
  let mut app = app(Page::SystemLocales);
  app.task_job = Some(app.jobs.spawn(|_| Ok(Err("locale-gen failed".into()))));
  // Nothing else may finish meanwhile and hide a missing redraw.
  app.apps_job = None;
  app.fonts_job = None;
  app.input_load_job = None;
  app.window_mode_job = None;
  app.ssh_keys_job = None;
  let mut changed = false;
  while app.task_job.is_some() {
    changed = app.poll();
    std::thread::yield_now();
  }
  assert!(changed, "the error is drawn without waiting for a key");
  assert_eq!(app.error_modal.as_deref(), Some("locale-gen failed"));
}

/// Polls until the change started in the background has been applied.
fn finish_background(app: &mut App) {
  let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
  while app.background.is_some() {
    // Only this job: the page loads also finish here and report that no tool
    // runs in tests.
    app.poll_background();
    assert!(std::time::Instant::now() < deadline);
    std::thread::yield_now();
  }
}

#[test]
fn a_slow_change_leaves_the_screen_free_and_blocks_a_second_one() {
  let mut app = app(Page::Hostname);
  let (sender, receiver) = std::sync::mpsc::channel::<Result<u8, String>>();
  app.change_in_background(
    move || receiver.recv().unwrap(),
    |app, value| app.hostname = format!("host-{value}"),
  );
  assert!(app.has_pending_action());
  assert!(
    !app.poll_background(),
    "polling does not wait for the change"
  );
  app.change_in_background(|| Ok::<_, String>(()), |_, ()| panic!("must be refused"));
  assert!(app.error_modal.take().is_some());
  sender.send(Ok(7)).unwrap();
  finish_background(&mut app);
  assert_eq!(app.hostname, "host-7");
  assert!(app.error_modal.is_none() && !app.has_pending_action());
}

#[test]
fn changes_that_ask_for_a_password_run_in_the_background() {
  let mut app = app(Page::Hostname);
  app.hostname_editing = true;
  app.hostname_input = "new-name".into();
  app.hostname_input(KeyCode::Enter);
  assert!(app.background.is_some(), "hostname");
  // No tool runs in tests, so the change fails and the name can be corrected.
  finish_background(&mut app);
  assert!(app.hostname_editing && app.error_modal.is_some());
  assert_eq!(app.hostname_input, "new-name");

  app.hostname_editing = false;
  app.confirm = Some(PendingAction::SetNtp(true));
  app.confirm_accept();
  assert!(app.background.is_some(), "automatic time");
  finish_background(&mut app);

  app.console_keymaps = vec!["us".into()];
  app.activate(Item::Keymap(0));
  assert!(app.background.is_some(), "console keymap");
}

#[test]
fn font_sizes_chosen_while_one_is_saved_are_not_lost() {
  let mut app = app(Page::FontSelector(FontTarget::Taskbar));
  let (_sender, job) = running(&app);
  app.background = Some(job);
  app.font_size_saving = true;
  app.set_font_size(20);
  app.set_font_size(21);
  assert!(app.error_modal.is_none());
  assert_eq!(app.pending_size, 21);
  assert_eq!(app.font_size_next, Some((FontTarget::Taskbar, 21)));
}
