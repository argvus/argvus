//! The overlay: the frozen screen, the selection and the bar.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::thread;

use argvus_capture_core::geometry::Rect;
use argvus_capture_core::settings::{Microphone, Settings};
use argvus_capture_core::shot::{Frame, Snapshot};
use argvus_capture_core::targets::{self, Targets};
use argvus_capture_core::{CaptureError, Result, ocr, recorder};
use argvus_config_core::keybindings::assistive_tools_available;
use gtk::{gdk, gio, glib, graphene, prelude::*};
use gtk4_layer_shell::{KeyboardMode, LayerShell};

use crate::canvas::{Canvas, outer_border, rectangle, with_alpha};
use crate::controls::{Controls, themed_window};
use crate::keys::{Command, Mode, Scope, command_for};
use crate::model::{Direction, Model, Outcome, Selection, TextSupport};
use crate::surface;

pub const NAMESPACE: &str = "argvus-capture";
const SHADE: gdk::RGBA = gdk::RGBA::new(0.0, 0.0, 0.0, 0.5);
const BORDER: i32 = 2;
const HANDLE: i32 = 8;

/// The screen before the overlay appeared, without and with the pointer: the
/// choice can still change, and the pointer cannot be captured later.
pub struct Frozen {
  plain: Snapshot,
  with_cursor: Snapshot,
}

impl Frozen {
  fn take(targets: &Targets) -> Result<Self> {
    thread::scope(|scope| {
      let with_cursor = scope.spawn(|| Snapshot::take(&targets.monitors, true));
      let plain = Snapshot::take(&targets.monitors, false)?;
      let with_cursor = with_cursor
        .join()
        .unwrap_or_else(|_| Err(CaptureError::Invalid("the capture thread stopped".into())))?;
      Ok(Self { plain, with_cursor })
    })
  }

  pub fn snapshot(&self, show_cursor: bool) -> &Snapshot {
    if show_cursor {
      &self.with_cursor
    } else {
      &self.plain
    }
  }
}

pub enum Choice {
  Closed,
  History,
  Selected(Selection, Frozen),
}

/// Freezes the screen and lets the user choose. The overlay is gone when this
/// returns.
///
/// # Errors
///
/// Returns an error when the screen cannot be captured or covered.
pub fn choose(mode: Mode, scope: Scope, settings: &Settings) -> Result<Choice> {
  // Before any surface exists: an open menu must be in the picture. GTK starts
  // at the same time, because the overlay has to appear at once.
  let (targets, pointer, frozen) = thread::scope(|scope| {
    let screen = scope.spawn(|| -> Result<_> {
      let pointer = scope.spawn(targets::pointer_position);
      let targets = Targets::load()?;
      let frozen = Frozen::take(&targets)?;
      Ok((targets, pointer.join().unwrap_or_default(), frozen))
    });
    let initialized = surface::initialize();
    let screen = screen
      .join()
      .unwrap_or_else(|_| Err(CaptureError::Invalid("the capture thread stopped".into())))?;
    initialized.map(|()| screen)
  })?;
  let frozen = Rc::new(frozen);
  let model = Model::new(targets.clone(), settings, pointer, mode, scope)
    .ok_or_else(|| CaptureError::Invalid("no monitor to capture".into()))?;

  let overlay = Overlay::open(model, &targets, &frozen)?;
  overlay.main_loop.run();
  let outcome = overlay.result.take();
  surface::close_all(&overlay.windows.take(), NAMESPACE);
  overlay.canvases.take();
  drop(overlay);
  Ok(match outcome {
    Some(Outcome::OpenHistory) => Choice::History,
    Some(Outcome::Confirm(selection)) => {
      let frozen = Rc::try_unwrap(frozen).unwrap_or_else(|shared| Frozen {
        plain: shared.plain.clone(),
        with_cursor: shared.with_cursor.clone(),
      });
      Choice::Selected(selection, frozen)
    }
    _ => Choice::Closed,
  })
}

struct Overlay {
  model: RefCell<Model>,
  windows: RefCell<Vec<gtk::Window>>,
  canvases: RefCell<Vec<Canvas>>,
  controls: Controls,
  /// The width of the monitor with the bar.
  width: i32,
  main_loop: glib::MainLoop,
  result: Cell<Option<Outcome>>,
}

impl Overlay {
  fn open(model: Model, targets: &Targets, frozen: &Rc<Frozen>) -> Result<Rc<Self>> {
    let focused = targets
      .focused_monitor()
      .ok_or_else(|| CaptureError::Invalid("no monitor to capture".into()))?;
    let primary = themed_window(NAMESPACE);
    let overlay = Rc::new_cyclic(|weak: &std::rc::Weak<Self>| {
      let run: Rc<dyn Fn(Command)> = Rc::new({
        let weak = weak.clone();
        move |command| {
          if let Some(overlay) = weak.upgrade() {
            overlay.apply(|model| model.run(command));
          }
        }
      });
      Self {
        model: RefCell::new(model),
        windows: RefCell::default(),
        canvases: RefCell::default(),
        controls: Controls::new(&run),
        width: focused.area.width,
        main_loop: glib::MainLoop::new(None, false),
        result: Cell::new(None),
      }
    });
    for (index, monitor) in targets.monitors.iter().enumerate() {
      let is_primary = monitor.name == focused.name;
      let window = if is_primary {
        primary.clone()
      } else {
        let window = gtk::Window::builder().decorated(false).build();
        window.add_css_class("argvus-picker");
        window
      };
      surface::cover(&window, monitor, NAMESPACE);
      let canvas = overlay.canvas(monitor.area, index, frozen);
      if is_primary {
        window.set_keyboard_mode(KeyboardMode::Exclusive);
        window.set_focusable(true);
        overlay.connect_keys(&window);
        let content = gtk::Overlay::new();
        content.set_child(Some(&canvas));
        content.add_overlay(&overlay.controls.root);
        window.set_child(Some(&content));
      } else {
        window.set_child(Some(&canvas));
      }
      overlay.canvases.borrow_mut().push(canvas);
      let weak = Rc::downgrade(&overlay);
      window.connect_close_request(move |_| {
        if let Some(overlay) = weak.upgrade() {
          overlay.finish(Outcome::Close);
        }
        glib::Propagation::Stop
      });
      overlay.windows.borrow_mut().push(window);
    }
    overlay.refresh();
    for window in overlay.windows.borrow().iter() {
      window.present();
    }
    gtk::prelude::GtkWindowExt::set_focus(&primary, None::<&gtk::Widget>);
    overlay.detect_devices();
    overlay.watch_lock();
    overlay.watch_monitors();
    Ok(overlay)
  }

  /// Closes the overlay when a monitor comes, goes or changes size: the frozen
  /// picture and the positions would no longer match the screen.
  fn watch_monitors(self: &Rc<Self>) {
    let Some(display) = gdk::Display::default() else {
      return;
    };
    let monitors = display.monitors();
    let weak = Rc::downgrade(self);
    let close = move || {
      if let Some(overlay) = weak.upgrade() {
        overlay.finish(Outcome::Close);
      }
    };
    for monitor in monitors.iter::<gdk::Monitor>().flatten() {
      let close = close.clone();
      monitor.connect_geometry_notify(move |_| close());
    }
    monitors.connect_items_changed(move |_, _, _, _| close());
  }

  fn finish(&self, outcome: Outcome) {
    self.result.set(Some(outcome));
    self.main_loop.quit();
  }

  /// Changes the model and shows the result.
  fn apply(&self, change: impl FnOnce(&mut Model) -> Outcome) {
    let outcome = change(&mut self.model.borrow_mut());
    if outcome == Outcome::Update {
      self.refresh();
    } else {
      self.finish(outcome);
    }
  }

  fn refresh(&self) {
    self.controls.refresh(&self.model.borrow(), self.width);
    self.redraw();
  }

  fn redraw(&self) {
    for canvas in self.canvases.borrow().iter() {
      canvas.queue_draw();
    }
  }

  fn canvas(self: &Rc<Self>, area: Rect, index: usize, frozen: &Rc<Frozen>) -> Canvas {
    let plain = frozen.plain.frames.get(index).map(texture);
    let with_cursor = frozen.with_cursor.frames.get(index).map(texture);
    let weak = Rc::downgrade(self);
    let canvas = Canvas::new(move |canvas, snapshot| {
      if let Some(overlay) = weak.upgrade() {
        let model = overlay.model.borrow();
        let picture = if model.show_cursor && model.mode == Mode::Image {
          &with_cursor
        } else {
          &plain
        };
        if let Some(picture) = picture {
          let bounds = rectangle(0, 0, canvas.width(), canvas.height());
          snapshot.append_scaled_texture(picture, gtk::gsk::ScalingFilter::Linear, &bounds);
        }
        draw_selection(canvas, snapshot, area, &model);
      }
    });
    canvas.set_cursor_from_name(Some("crosshair"));
    self.connect_pointer(&canvas, area);
    canvas
  }

  fn connect_pointer(self: &Rc<Self>, canvas: &Canvas, area: Rect) {
    let layout = move |x: f64, y: f64| (area.x + x.round() as i32, area.y + y.round() as i32);

    let motion = gtk::EventControllerMotion::new();
    let weak = Rc::downgrade(self);
    motion.connect_motion(move |_, x, y| {
      if let Some(overlay) = weak.upgrade() {
        overlay.model.borrow_mut().hover(layout(x, y));
        // The bar does not depend on the pointer, so only the canvas changes.
        overlay.redraw();
      }
    });
    canvas.add_controller(motion);

    let drag = gtk::GestureDrag::new();
    let weak = Rc::downgrade(self);
    drag.connect_drag_begin(move |_, x, y| {
      if let Some(overlay) = weak.upgrade() {
        overlay.model.borrow_mut().press(layout(x, y));
        overlay.refresh();
      }
    });
    let weak = Rc::downgrade(self);
    drag.connect_drag_update(move |gesture, dx, dy| {
      if let (Some(overlay), Some((x, y))) = (weak.upgrade(), gesture.start_point()) {
        overlay.model.borrow_mut().drag_to(layout(x + dx, y + dy));
        overlay.refresh();
      }
    });
    let weak = Rc::downgrade(self);
    drag.connect_drag_end(move |_, _, _| {
      if let Some(overlay) = weak.upgrade() {
        overlay.model.borrow_mut().release();
        overlay.refresh();
      }
    });
    canvas.add_controller(drag);

    let click = gtk::GestureClick::new();
    let weak = Rc::downgrade(self);
    click.connect_released(move |_, presses, _, _| {
      if let Some(overlay) = weak.upgrade()
        && presses == 2
      {
        overlay.apply(Model::double_click);
      }
    });
    canvas.add_controller(click);

    let back = gtk::GestureClick::builder()
      .button(gdk::BUTTON_SECONDARY)
      .build();
    let weak = Rc::downgrade(self);
    back.connect_released(move |_, _, _, _| {
      if let Some(overlay) = weak.upgrade() {
        overlay.apply(|model| model.run(Command::Back));
      }
    });
    canvas.add_controller(back);
  }

  fn connect_keys(self: &Rc<Self>, window: &gtk::Window) {
    let keys = gtk::EventControllerKey::new();
    // Before the buttons: Enter must confirm even when one has the focus.
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = Rc::downgrade(self);
    let window_reference = window.downgrade();
    keys.connect_key_pressed(move |_, key, code, state| {
      match (weak.upgrade(), window_reference.upgrade()) {
        (Some(overlay), Some(window)) => overlay.key_pressed(&window, key, code, state),
        _ => glib::Propagation::Proceed,
      }
    });
    window.add_controller(keys);
  }

  fn key_pressed(
    &self,
    window: &gtk::Window,
    key: gdk::Key,
    code: u32,
    state: gdk::ModifierType,
  ) -> glib::Propagation {
    let control = state.contains(gdk::ModifierType::CONTROL_MASK);
    let shift = state.contains(gdk::ModifierType::SHIFT_MASK);
    let direction = match key {
      gdk::Key::Left | gdk::Key::KP_Left => Some(Direction::Left),
      gdk::Key::Right | gdk::Key::KP_Right => Some(Direction::Right),
      gdk::Key::Up | gdk::Key::KP_Up => Some(Direction::Up),
      gdk::Key::Down | gdk::Key::KP_Down => Some(Direction::Down),
      _ => None,
    };
    if let Some(direction) = direction {
      // The arrows belong to the selection, so the next Space does too.
      gtk::prelude::GtkWindowExt::set_focus(window, None::<&gtk::Widget>);
      self.apply(|model| model.arrow(direction, control, shift));
      return glib::Propagation::Stop;
    }
    if control || state.intersects(gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK) {
      return glib::Propagation::Proceed;
    }
    match key {
      gdk::Key::Escape => self.apply(|model| model.run(Command::Back)),
      gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::ISO_Enter => {
        self.apply(|model| model.run(Command::Confirm));
      }
      gdk::Key::F1 => self.apply(|model| model.run(Command::Help)),
      gdk::Key::space | gdk::Key::KP_Space => {
        if gtk::prelude::GtkWindowExt::focus(window).is_some_and(|focus| focus.is::<gtk::Button>())
        {
          return glib::Propagation::Proceed;
        }
        self.apply(Model::mark_corner);
      }
      gdk::Key::Tab | gdk::Key::ISO_Left_Tab => {
        let backwards = shift || key == gdk::Key::ISO_Left_Tab;
        if !self.model.borrow_mut().cycle(backwards) {
          return glib::Propagation::Proceed;
        }
        self.refresh();
      }
      _ => {
        let mode = self.model.borrow().mode;
        let Some(command) = command_of_key(key, code, mode) else {
          return glib::Propagation::Proceed;
        };
        self.apply(|model| model.run(command));
      }
    }
    glib::Propagation::Stop
  }

  /// Asks for the languages and the microphone without delaying the overlay.
  fn detect_devices(self: &Rc<Self>) {
    let weak = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let support = gio::spawn_blocking(text_support).await.unwrap_or_default();
      if let Some(overlay) = weak.upgrade() {
        overlay.model.borrow_mut().set_text_support(support);
        overlay.refresh();
      }
    });
    let weak = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let usable = gio::spawn_blocking(|| match Settings::load().microphone {
        Microphone::Off => false,
        Microphone::On => true,
        Microphone::Auto => recorder::microphone_is_usable(),
      })
      .await
      .unwrap_or_default();
      if let Some(overlay) = weak.upgrade() {
        overlay.model.borrow_mut().set_detected_microphone(usable);
        overlay.refresh();
      }
    });
  }

  /// A locked session must not leave a capture waiting behind the lock.
  fn watch_lock(self: &Rc<Self>) {
    let weak = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      loop {
        glib::timeout_future_seconds(1).await;
        let is_locked = gio::spawn_blocking(targets::session_is_locked)
          .await
          .unwrap_or_default();
        let Some(overlay) = weak.upgrade() else {
          return;
        };
        if is_locked {
          overlay.finish(Outcome::Close);
          return;
        }
      }
    });
  }
}

/// The languages of the optional package, with the preferred one selected.
fn text_support() -> TextSupport {
  if !assistive_tools_available() {
    return TextSupport::default();
  }
  let languages = ocr::languages().unwrap_or_default();
  let saved = saved_language();
  let selected = ocr::effective_language(&languages, saved.as_deref(), &argvus_i18n::user_locale())
    .and_then(|language| languages.iter().position(|model| model == language))
    .unwrap_or_default();
  TextSupport {
    languages,
    selected,
  }
}

fn saved_language() -> Option<String> {
  argvus_config_core::ConfigStore::from_environment()
    .and_then(|store| store.load_effective())
    .ok()?
    .get("/extensions/ocr_language")?
    .as_str()
    .map(str::to_owned)
}

/// The command of a key. In a layout without Latin letters, or where a digit
/// needs SHIFT, the other symbols printed on the same key are tried.
fn command_of_key(key: gdk::Key, code: u32, mode: Mode) -> Option<Command> {
  let command = |key: gdk::Key| command_for(key.to_unicode()?, mode);
  command(key).or_else(|| {
    gdk::Display::default()?
      .map_keycode(code)?
      .into_iter()
      .find_map(|(_, other)| command(other))
  })
}

fn texture(frame: &Frame) -> gdk::Texture {
  let (width, height) = frame.image.dimensions();
  gdk::MemoryTexture::new(
    width as i32,
    height as i32,
    gdk::MemoryFormat::R8g8b8,
    &glib::Bytes::from(frame.image.as_raw().as_slice()),
    width as usize * 3,
  )
  .upcast()
}

/// Darkens everything but the selection and draws its border.
fn draw_selection(canvas: &Canvas, snapshot: &gtk::Snapshot, area: Rect, model: &Model) {
  let accent = canvas.color();
  let (width, height) = (canvas.width(), canvas.height());
  let selected = model.highlighted().map(|selected| {
    Rect::new(
      selected.x - area.x,
      selected.y - area.y,
      selected.width,
      selected.height,
    )
  });
  let screen = Rect::new(0, 0, width, height);
  match selected.and_then(|selected| selected.intersection(screen)) {
    Some(clear) => {
      for shaded in [
        rectangle(0, 0, width, clear.y),
        rectangle(0, clear.bottom(), width, height - clear.bottom()),
        rectangle(0, clear.y, clear.x, clear.height),
        rectangle(clear.right(), clear.y, width - clear.right(), clear.height),
      ] {
        snapshot.append_color(&SHADE, &shaded);
      }
    }
    None => snapshot.append_color(&SHADE, &rectangle(0, 0, width, height)),
  }
  if let Some(selected) = selected {
    let outline = (selected.x, selected.y, selected.width, selected.height);
    // Inside the screen edge, so the border of a whole monitor is visible.
    let outline = if selected.x <= 0 && selected.width >= width {
      (BORDER, BORDER, width - 2 * BORDER, height - 2 * BORDER)
    } else {
      outline
    };
    for side in outer_border(outline, BORDER) {
      snapshot.append_color(&accent, &side);
    }
    if model.scope == Scope::Region {
      draw_handles(snapshot, selected, &accent);
      draw_size(canvas, snapshot, selected, model);
    }
  }
  if model.shows_crosshair() {
    let (x, y) = (model.crosshair.0 - area.x, model.crosshair.1 - area.y);
    let line = with_alpha(accent, 0.85);
    snapshot.append_color(&line, &rectangle(x, 0, 1, height));
    snapshot.append_color(&line, &rectangle(0, y, width, 1));
  }
}

fn draw_handles(snapshot: &gtk::Snapshot, area: Rect, accent: &gdk::RGBA) {
  let middle = (area.x + area.width / 2, area.y + area.height / 2);
  for (x, y) in [
    (area.x, area.y),
    (middle.0, area.y),
    (area.right(), area.y),
    (area.x, middle.1),
    (area.right(), middle.1),
    (area.x, area.bottom()),
    (middle.0, area.bottom()),
    (area.right(), area.bottom()),
  ] {
    snapshot.append_color(
      accent,
      &rectangle(x - HANDLE / 2, y - HANDLE / 2, HANDLE, HANDLE),
    );
  }
}

/// The size next to the selection, inside it when there is no room above.
fn draw_size(canvas: &Canvas, snapshot: &gtk::Snapshot, area: Rect, model: &Model) {
  let Some(size) = model.highlighted() else {
    return;
  };
  let layout = canvas.create_pango_layout(Some(&format!("{} × {}", size.width, size.height)));
  let (text_width, text_height) = layout.pixel_size();
  let y = if area.y > text_height + 12 {
    area.y - text_height - 10
  } else {
    area.y + 8
  };
  let x = area.x.max(4);
  snapshot.append_color(
    &gdk::RGBA::new(0.0, 0.0, 0.0, 0.78),
    &rectangle(x, y, text_width + 12, text_height + 4),
  );
  snapshot.save();
  snapshot.translate(&graphene::Point::new((x + 6) as f32, (y + 2) as f32));
  snapshot.append_layout(&layout, &gdk::RGBA::WHITE);
  snapshot.restore();
}
