//! Runtime composition for the terminal application.
//!
//! The application loop is intentionally separate from [`crate::ui::login`]:
//! this module owns terminal lifetime and event polling, while the UI owns
//! presentation state and user interaction.

use crate::{
  config::LoadedConfig, greetd, keyboard::Compositor, session::Session, ui, users::User,
};
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{self, Event};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How often the login screen reads the layout and Caps Lock.
const KEYBOARD_POLL: Duration = Duration::from_millis(400);

static TERMINATION_REQUESTED: AtomicBool = AtomicBool::new(false);

extern "C" fn request_termination(_: libc::c_int) {
  TERMINATION_REQUESTED.store(true, Ordering::Relaxed);
}

fn install_handoff_signal_handler() -> std::io::Result<()> {
  let action = libc::sigaction {
    sa_sigaction: request_termination as *const () as usize,
    sa_mask: unsafe { std::mem::zeroed() },
    sa_flags: 0,
    sa_restorer: None,
  };
  let result = unsafe { libc::sigaction(libc::SIGTERM, &action, std::ptr::null_mut()) };
  if result == 0 {
    Ok(())
  } else {
    Err(std::io::Error::last_os_error())
  }
}

pub fn run(
  loaded: LoadedConfig,
  users: Vec<User>,
  sessions: Vec<Session>,
  i18n: Arc<argvus_i18n::I18n>,
) -> anyhow::Result<()> {
  // Separate channels keep terminal input synchronous while authentication
  // continues in the greetd worker thread.
  let (command_tx, command_rx) = mpsc::channel();
  let (event_tx, event_rx) = mpsc::channel();
  // The worker is started before the first frame so greetd errors can be
  // reported as soon as the login screen becomes interactive.
  let control = greetd::AttemptControl::default();
  greetd::spawn_worker(command_rx, event_tx, control.clone());
  install_handoff_signal_handler()?;

  // TerminalGuard restores the user's terminal even when rendering or event
  // handling returns an error. The panic hook provides the same guarantee for
  // unexpected failures.
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  let mut app = ui::login::LoginApp::new(
    loaded.config,
    users,
    sessions,
    i18n,
    command_tx,
    event_rx,
    control,
  );
  if loaded.is_invalid {
    app.warn_invalid_config();
  }
  let compositor = Compositor::from_env();
  if let Some(compositor) = &compositor {
    compositor.apply_system_keyboard();
  }
  let mut keyboard_read_at: Option<Instant> = None;
  loop {
    if TERMINATION_REQUESTED.load(Ordering::Relaxed) {
      // Do not return from this branch: TerminalGuard would restore Kitty's
      // alternate screen and reveal an empty compositor. `exit` intentionally
      // bypasses destructors after recording the greetd-driven handoff.
      tracing::info!(
        monotonic_ns = argvus_system::monotonic_ns(),
        "greeter process exiting after handoff"
      );
      std::process::exit(0);
    }
    // The terminal reports neither Caps Lock nor a layout change, so the
    // compositor is asked. During the handoff nobody types.
    if let Some(compositor) = &compositor
      && app.accepts_input()
      && keyboard_read_at.is_none_or(|read_at| read_at.elapsed() >= KEYBOARD_POLL)
    {
      app.keyboard = compositor.keyboard_state();
      keyboard_read_at = Some(Instant::now());
    }
    // Drawing happens before input polling so every state transition is
    // visible without requiring a second key press.
    terminal.terminal_mut().draw(|frame| app.draw(frame))?;
    if app.quit {
      break;
    }
    // A bounded poll keeps the UI responsive while allowing authentication
    // events to be consumed regularly when no key is pressed.
    if event::poll(Duration::from_millis(100))?
      && let Event::Key(key) = event::read()?
    {
      app.handle_key(key);
    }
    app.poll_events();
  }
  Ok(())
}
