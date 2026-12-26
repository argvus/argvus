//! Layer surfaces that cover a monitor, shared by the overlay, the countdown
//! and the border of a recording.

use std::thread;
use std::time::{Duration, Instant};

use argvus_capture_core::targets::Monitor;
use argvus_capture_core::{CaptureError, Result};
use argvus_single_instance::Target;
use gtk::{gdk, glib, prelude::*};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

/// How long the compositor may take to remove a closed surface.
const UNMAP_LIMIT: Duration = Duration::from_millis(600);

/// Starts GTK and checks that surfaces can be placed.
pub fn initialize() -> Result<()> {
  gtk::init().map_err(|error| CaptureError::Invalid(error.to_string()))?;
  if !gtk4_layer_shell::is_supported() {
    return Err(CaptureError::Invalid(
      "the compositor has no layer shell".into(),
    ));
  }
  crate::text::apply_direction();
  Ok(())
}

/// The GTK monitor with the name Hyprland uses.
pub fn gdk_monitor(name: &str) -> Option<gdk::Monitor> {
  let monitors = gdk::Display::default()?.monitors();
  (0..monitors.n_items())
    .filter_map(|index| monitors.item(index).and_downcast::<gdk::Monitor>())
    .find(|monitor| monitor.connector().as_deref() == Some(name))
}

/// Makes `window` cover `monitor`, above everything and without a keyboard.
pub fn cover(window: &gtk::Window, monitor: &Monitor, namespace: &str) {
  if !window.is_layer_window() {
    window.init_layer_shell();
  }
  window.set_namespace(Some(namespace));
  window.set_layer(Layer::Overlay);
  window.set_keyboard_mode(KeyboardMode::None);
  window.set_exclusive_zone(-1);
  for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
    window.set_anchor(edge, true);
  }
  window.set_monitor(gdk_monitor(&monitor.name).as_ref());
}

/// Lets clicks reach the windows below.
pub fn ignore_pointer(window: &gtk::Window) {
  window.connect_realize(|window| {
    if let Some(surface) = window.surface() {
      surface.set_input_region(Some(&gtk::cairo::Region::create()));
    }
  });
}

/// Closes surfaces and waits until the compositor stops drawing them, so that
/// they are not in the next picture or recording.
pub fn close_all(windows: &[gtk::Window], namespace: &str) {
  for window in windows {
    window.destroy();
  }
  let context = glib::MainContext::default();
  while context.iteration(false) {}
  if let Some(display) = gdk::Display::default() {
    display.sync();
  }
  let deadline = Instant::now() + UNMAP_LIMIT;
  while Instant::now() < deadline
    && argvus_single_instance::find_address(Target::Namespace(namespace)).is_some()
  {
    thread::sleep(Duration::from_millis(10));
  }
  // One more frame at 60 Hz, for the picture without the surface.
  thread::sleep(Duration::from_millis(20));
}
