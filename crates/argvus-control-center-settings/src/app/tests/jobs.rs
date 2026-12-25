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
