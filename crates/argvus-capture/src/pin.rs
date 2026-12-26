//! An image kept above the windows.
//!
//! It is an ordinary window with its own class: the Hyprland rules make it
//! floating and pinned, so the usual window shortcuts also work on it. Wayland
//! does not let a program move its window, so the arrows ask the compositor.

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use argvus_capture_core::{CaptureError, Result, desktop};
use argvus_config_core::hyprland_ipc;
use argvus_theme_selector::picker;
use gtk::{gdk, glib, prelude::*};

use crate::text::tr;

/// The class matched by the window rules of `hyprland.lua`.
const CLASS: &str = "argvus-capture-pin";
const STEP: i32 = 20;
const FINE_STEP: i32 = 1;
const ZOOM_STEP: f64 = 0.1;
const MIN_ZOOM: f64 = 0.1;
const MAX_ZOOM: f64 = 4.0;
/// The part of the screen a new pin may take.
const SCREEN_SHARE: f64 = 0.6;

pub fn run(path: &Path) -> Result<()> {
  // The window class comes from the program name.
  glib::set_prgname(Some(CLASS));
  gtk::init().map_err(|error| CaptureError::Invalid(error.to_string()))?;
  crate::text::apply_direction();
  let texture = gdk::Texture::from_filename(path)
    .map_err(|error| CaptureError::Invalid(format!("{}: {error}", path.display())))?;
  let (width, height) = (f64::from(texture.width()), f64::from(texture.height()));
  let zoom = Rc::new(Cell::new(first_zoom(width, height)));

  let window = gtk::Window::builder()
    .title(tr("pin.title"))
    .decorated(false)
    .build();
  picker::style_toplevel(&window, &argvus_i18n::user_locale());
  let picture = gtk::Picture::for_paintable(&texture);
  picture.set_can_shrink(true);
  picture.set_alternative_text(Some(&path.to_string_lossy()));
  picture.set_tooltip_text(Some(tr("pin.keys")));
  window.set_child(Some(&picture));
  let size = move |zoom: f64| ((width * zoom) as i32, (height * zoom) as i32);
  let (first_width, first_height) = size(zoom.get());
  window.set_default_size(first_width.max(1), first_height.max(1));

  let main_loop = glib::MainLoop::new(None, false);
  let quit = main_loop.clone();
  window.connect_close_request(move |_| {
    quit.quit();
    glib::Propagation::Proceed
  });
  let keys = gtk::EventControllerKey::new();
  let weak = window.downgrade();
  let path = path.to_owned();
  keys.connect_key_pressed(move |_, key, _, state| {
    let step = if state.contains(gdk::ModifierType::CONTROL_MASK) {
      FINE_STEP
    } else {
      STEP
    };
    match key {
      gdk::Key::Escape | gdk::Key::q | gdk::Key::Q => {
        if let Some(window) = weak.upgrade() {
          window.close();
        }
      }
      gdk::Key::Left => move_by(-step, 0),
      gdk::Key::Right => move_by(step, 0),
      gdk::Key::Up => move_by(0, -step),
      gdk::Key::Down => move_by(0, step),
      gdk::Key::plus | gdk::Key::equal | gdk::Key::KP_Add => {
        zoom.set((zoom.get() + ZOOM_STEP).min(MAX_ZOOM));
        resize(size(zoom.get()));
      }
      gdk::Key::minus | gdk::Key::KP_Subtract => {
        zoom.set((zoom.get() - ZOOM_STEP).max(MIN_ZOOM));
        resize(size(zoom.get()));
      }
      gdk::Key::c | gdk::Key::C => copy(&path),
      gdk::Key::e | gdk::Key::E => {
        if let Err(error) = crate::actions::annotate(&path) {
          crate::actions::report(&error);
        }
      }
      _ => return glib::Propagation::Proceed,
    }
    glib::Propagation::Stop
  });
  window.add_controller(keys);

  let back = gtk::GestureClick::builder()
    .button(gdk::BUTTON_SECONDARY)
    .build();
  let weak = window.downgrade();
  back.connect_released(move |_, _, _, _| {
    if let Some(window) = weak.upgrade() {
      window.close();
    }
  });
  window.add_controller(back);
  // Dragging anywhere moves it, as a title bar would.
  let handle = gtk::GestureClick::new();
  let weak = window.downgrade();
  handle.connect_pressed(move |gesture, _, x, y| {
    let surface = weak.upgrade().and_then(|window| window.surface());
    if let (Some(device), Some(toplevel)) =
      (gesture.device(), surface.and_downcast::<gdk::Toplevel>())
    {
      toplevel.begin_move(
        &device,
        gdk::BUTTON_PRIMARY as i32,
        x,
        y,
        gesture.current_event_time(),
      );
    }
  });
  window.add_controller(handle);
  window.present();
  main_loop.run();
  Ok(())
}

fn first_zoom(width: f64, height: f64) -> f64 {
  let monitor = gdk::Display::default()
    .and_then(|display| display.monitors().item(0))
    .and_downcast::<gdk::Monitor>();
  let Some(area) = monitor.map(|monitor| monitor.geometry()) else {
    return 1.0;
  };
  (f64::from(area.width()) * SCREEN_SHARE / width)
    .min(f64::from(area.height()) * SCREEN_SHARE / height)
    .clamp(MIN_ZOOM, 1.0)
}

/// The keys only arrive while this window has the focus, so the active window
/// is this one.
fn move_by(x: i32, y: i32) {
  ask_compositor(&format!(
    "hl.dispatch(hl.dsp.window.move({{ x = {x}, y = {y}, relative = true }}))"
  ));
}

fn resize((width, height): (i32, i32)) {
  ask_compositor(&format!(
    "hl.dispatch(hl.dsp.window.resize({{ x = {}, y = {} }}))",
    width.max(1),
    height.max(1)
  ));
}

fn ask_compositor(lua: &str) {
  if let Err(error) = hyprland_ipc::eval(lua) {
    eprintln!("argvus capture: {error}");
  }
}

fn copy(path: &Path) {
  let copied = std::fs::read(path)
    .map_err(CaptureError::from)
    .and_then(|png| desktop::copy_png(&png));
  if let Err(error) = copied {
    crate::actions::report(&error);
  }
}
