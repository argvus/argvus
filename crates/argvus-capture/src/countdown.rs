//! The countdown before a delayed capture or recording.
//!
//! It does not take the keyboard, so menus can be opened while it runs. Starting
//! ARGVUS Capture again cancels it, and so does a click on it.

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use argvus_capture_core::Result;
use argvus_capture_core::targets::{self, Monitor};
use argvus_theme_selector::picker;
use gtk::{glib, prelude::*};
use gtk4_layer_shell::{Edge, KeyboardMode, LayerShell};

use crate::surface;
use crate::text::{tr, tr_with};

const NAMESPACE: &str = "argvus-capture-countdown";
const CANCEL_POLL: Duration = Duration::from_millis(100);
const EDGE_MARGIN: i32 = 48;

fn cancel_file() -> PathBuf {
  argvus_single_instance::runtime_dir().join("argvus-capture-cancel")
}

/// Asks a running countdown to stop.
pub fn cancel_running() {
  // Without the file the countdown simply continues.
  let _ = fs::write(cancel_file(), b"");
}

/// Counts `seconds` on `monitor`. Returns `false` when it was cancelled or the
/// session was locked.
pub fn run(seconds: u64, monitor: Option<&Monitor>) -> Result<bool> {
  if seconds == 0 {
    return Ok(true);
  }
  surface::initialize()?;
  let _ = fs::remove_file(cancel_file());
  let window = picker::window(NAMESPACE, tr("title"), &argvus_i18n::user_locale());
  window.set_keyboard_mode(KeyboardMode::None);
  window.set_default_size(1, 1);
  window.set_anchor(Edge::Bottom, true);
  window.set_margin(Edge::Bottom, EDGE_MARGIN);
  if let Some(monitor) = monitor.and_then(|monitor| surface::gdk_monitor(&monitor.name)) {
    window.set_monitor(Some(&monitor));
  }

  let label = gtk::Label::builder()
    .accessible_role(gtk::AccessibleRole::Status)
    .build();
  label.add_css_class("heading");
  let content = gtk::Box::new(gtk::Orientation::Vertical, 6);
  content.add_css_class("panel");
  content.append(&label);
  content.append(&gtk::Label::new(Some(tr("countdown.cancel"))));
  window.set_child(Some(&content));

  let finished = Rc::new(Cell::new(None));
  let main_loop = glib::MainLoop::new(None, false);
  let end = {
    let finished = finished.clone();
    let main_loop = main_loop.clone();
    move |completed: bool| {
      if finished.get().is_none() {
        finished.set(Some(completed));
      }
      main_loop.quit();
    }
  };

  let click = gtk::GestureClick::new();
  let cancel = end.clone();
  click.connect_released(move |_, _, _, _| cancel(false));
  window.add_controller(click);

  let show = move |left: u64| {
    label.set_label(&tr_with(
      "countdown.seconds",
      &[("seconds", &left.to_string())],
    ));
  };
  show(seconds);
  let left = Cell::new(seconds);
  let complete = end.clone();
  let seconds_timer = glib::timeout_add_seconds_local(1, move || {
    left.set(left.get() - 1);
    if left.get() == 0 {
      complete(true);
    } else if targets::session_is_locked() {
      complete(false);
    } else {
      show(left.get());
    }
    glib::ControlFlow::Continue
  });
  let cancel_timer = glib::timeout_add_local(CANCEL_POLL, move || {
    if fs::remove_file(cancel_file()).is_ok() {
      end(false);
    }
    glib::ControlFlow::Continue
  });
  window.present();
  main_loop.run();
  seconds_timer.remove();
  cancel_timer.remove();
  surface::close_all(&[window], NAMESPACE);
  Ok(finished.get() == Some(true) && !targets::session_is_locked())
}
