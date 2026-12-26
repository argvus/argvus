//! The history as a GTK surface, with thumbnails.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use argvus_capture_core::history::Entry;
use argvus_capture_core::output::Kind;
use argvus_capture_core::{CaptureError, Result};
use argvus_single_instance::{Claim, Target};
use argvus_theme_selector::picker;
use gtk::{gdk, gio, glib, prelude::*};

use super::{History, OPERATIONS, Operation, operation_for};
use crate::text::tr;

const NAMESPACE: &str = "argvus-capture-history";
const THUMBNAIL: (u32, u32) = (144, 81);
/// Thumbnails of older captures would take long and are rarely seen.
const MAX_THUMBNAILS: usize = 200;
const LIST_PAGE: &str = "list";
const CONFIRM_PAGE: &str = "confirm";

pub(super) fn run() -> Result<()> {
  let claim = argvus_single_instance::claim("capture-history", Target::Namespace(NAMESPACE))?;
  let Claim::Start(_guard) = claim else {
    return Ok(());
  };
  gtk::init().map_err(|error| CaptureError::Invalid(error.to_string()))?;
  crate::text::apply_direction();
  let view = View::open(History::load()?);
  view.main_loop.run();
  view.window.destroy();
  Ok(())
}

struct View {
  history: RefCell<History>,
  window: gtk::Window,
  pages: gtk::Stack,
  list: gtk::ListBox,
  choices: gtk::ListBox,
  status: gtk::Label,
  main_loop: glib::MainLoop,
}

impl View {
  fn open(history: History) -> Rc<Self> {
    let title = tr("history.title");
    let window = picker::window(NAMESPACE, title, &argvus_i18n::user_locale());
    let panel = picker::panel(&window, title);
    let pages = gtk::Stack::new();
    pages.set_vexpand(true);
    panel.append(&pages);

    let browser = gtk::Box::new(gtk::Orientation::Vertical, 12);
    let list = gtk::ListBox::new();
    let empty = gtk::Label::new(Some(tr("history.empty")));
    list.set_placeholder(Some(&empty));
    let scroll = picker::scroll(&list);
    // One click selects, so the other actions can be used on the row.
    list.set_activate_on_single_click(false);
    browser.append(&scroll);
    let status = gtk::Label::builder()
      .accessible_role(gtk::AccessibleRole::Status)
      .xalign(0.0)
      .ellipsize(gtk::pango::EllipsizeMode::End)
      .build();
    browser.append(&status);
    let buttons = gtk::FlowBox::builder()
      .selection_mode(gtk::SelectionMode::None)
      .max_children_per_line(OPERATIONS.len() as u32 + 1)
      .column_spacing(6)
      .row_spacing(6)
      .build();
    buttons.add_css_class("footer");
    browser.append(&buttons);
    pages.add_named(&browser, Some(LIST_PAGE));

    let confirmation = gtk::Box::new(gtk::Orientation::Vertical, 12);
    confirmation.append(
      &gtk::Label::builder()
        .label(tr("history.confirm_trash"))
        .xalign(0.0)
        .wrap(true)
        .build(),
    );
    let choices = gtk::ListBox::new();
    choices.append(&picker::row("", tr("cancel"), "", "Esc"));
    choices.append(&picker::row("user-trash", tr("history.trash"), "", ""));
    confirmation.append(&picker::scroll(&choices));
    pages.add_named(&confirmation, Some(CONFIRM_PAGE));

    let view = Rc::new(Self {
      history: RefCell::new(history),
      window,
      pages,
      list,
      choices,
      status,
      main_loop: glib::MainLoop::new(None, false),
    });
    view.fill();
    view.connect(&buttons);
    view.window.present();
    view.focus_selected();
    view.load_thumbnails();
    view
  }

  fn fill(&self) {
    self.list.remove_all();
    for entry in &self.history.borrow().entries {
      self.list.append(&entry_row(entry));
    }
    self.select_current();
  }

  fn select_current(&self) {
    let selected = self.history.borrow().selected as i32;
    self
      .list
      .select_row(self.list.row_at_index(selected).as_ref());
  }

  fn focus_selected(&self) {
    match self.list.selected_row() {
      Some(row) => row.grab_focus(),
      None => self.list.grab_focus(),
    };
  }

  fn connect(self: &Rc<Self>, buttons: &gtk::FlowBox) {
    for (key, operation, label, images_only) in OPERATIONS {
      let button = key_button(key, tr(label));
      let weak = Rc::downgrade(self);
      button.connect_clicked(move |_| {
        if let Some(view) = weak.upgrade() {
          view.run(operation);
        }
      });
      if images_only {
        let button = button.clone();
        let weak = Rc::downgrade(self);
        self.list.connect_row_selected(move |_, row| {
          let is_image = weak.upgrade().zip(row).is_some_and(|(view, row)| {
            // `fill` selects rows while it reads the history.
            view.history.try_borrow().is_ok_and(|history| {
              history
                .entries
                .get(row.index() as usize)
                .is_some_and(|entry| entry.kind == Kind::Image)
            })
          });
          button.set_sensitive(is_image);
        });
      }
      buttons.insert(&button, -1);
    }
    let back = key_button("Esc", tr("back"));
    let quit = self.main_loop.clone();
    back.connect_clicked(move |_| quit.quit());
    buttons.insert(&back, -1);

    let weak = Rc::downgrade(self);
    self.list.connect_row_selected(move |_, row| {
      if let (Some(view), Some(row)) = (weak.upgrade(), row)
        && let Ok(mut history) = view.history.try_borrow_mut()
      {
        history.selected = row.index() as usize;
      }
    });
    let weak = Rc::downgrade(self);
    self.list.connect_row_activated(move |_, _| {
      if let Some(view) = weak.upgrade() {
        view.run(Operation::Open);
      }
    });
    let weak = Rc::downgrade(self);
    self.choices.connect_row_activated(move |_, row| {
      if let Some(view) = weak.upgrade() {
        view.answer(row.index() == 1);
      }
    });
    let quit = self.main_loop.clone();
    self.window.connect_close_request(move |_| {
      quit.quit();
      glib::Propagation::Stop
    });

    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = Rc::downgrade(self);
    keys.connect_key_pressed(move |_, key, _, state| {
      let has_modifier = state.intersects(
        gdk::ModifierType::CONTROL_MASK
          | gdk::ModifierType::ALT_MASK
          | gdk::ModifierType::SUPER_MASK,
      );
      match weak.upgrade() {
        Some(view) if !has_modifier => view.key_pressed(key),
        _ => glib::Propagation::Proceed,
      }
    });
    self.window.add_controller(keys);
    // The first row was selected before these handlers existed.
    self.list.unselect_all();
    self.select_current();
  }

  fn key_pressed(&self, key: gdk::Key) -> glib::Propagation {
    let confirms = self.pages.visible_child_name().as_deref() == Some(CONFIRM_PAGE);
    match key {
      gdk::Key::Escape if confirms => self.answer(false),
      gdk::Key::Escape => self.main_loop.quit(),
      gdk::Key::Return | gdk::Key::KP_Enter if !confirms => self.run(Operation::Open),
      gdk::Key::Delete | gdk::Key::KP_Delete if !confirms => self.run(Operation::Trash),
      _ if !confirms => match key.to_unicode().and_then(operation_for) {
        Some(operation) => self.run(operation),
        None => return glib::Propagation::Proceed,
      },
      _ => return glib::Propagation::Proceed,
    }
    glib::Propagation::Stop
  }

  fn run(&self, operation: Operation) {
    if operation == Operation::Trash {
      if self.history.borrow().current().is_some() {
        self.pages.set_visible_child_name(CONFIRM_PAGE);
        let cancel = self.choices.row_at_index(0);
        self.choices.select_row(cancel.as_ref());
        if let Some(cancel) = cancel {
          cancel.grab_focus();
        }
      }
      return;
    }
    let closes = self.history.borrow_mut().run(operation);
    self.show_status();
    if closes {
      self.main_loop.quit();
    }
  }

  fn answer(&self, confirmed: bool) {
    self.pages.set_visible_child_name(LIST_PAGE);
    if confirmed {
      let (index, before) = {
        let history = self.history.borrow();
        (history.selected, history.entries.len())
      };
      self.history.borrow_mut().trash();
      // Only the removed row goes, so the thumbnails stay.
      if self.history.borrow().entries.len() < before
        && let Some(row) = self.list.row_at_index(index as i32)
      {
        self.list.remove(&row);
      }
      self.select_current();
      self.show_status();
    }
    self.focus_selected();
  }

  fn show_status(&self) {
    self.status.set_label(&self.history.borrow().status);
  }

  /// Fills the pictures one by one, without blocking the list.
  fn load_thumbnails(self: &Rc<Self>) {
    let images: Vec<(PathBuf, gtk::Image)> = self
      .history
      .borrow()
      .entries
      .iter()
      .enumerate()
      .filter(|(_, entry)| entry.kind == Kind::Image)
      .take(MAX_THUMBNAILS)
      .filter_map(|(index, entry)| {
        let content = self.list.row_at_index(index as i32)?.child()?;
        let picture = content.first_child().and_downcast::<gtk::Image>()?;
        Some((entry.path.clone(), picture))
      })
      .collect();
    glib::spawn_future_local(async move {
      for (path, picture) in images {
        let thumbnail = gio::spawn_blocking(move || {
          let (width, height) = THUMBNAIL;
          Some(
            image::open(path)
              .ok()?
              .thumbnail(width, height)
              .into_rgba8(),
          )
        });
        if let Ok(Some(pixels)) = thumbnail.await {
          let (width, height) = pixels.dimensions();
          let texture = gdk::MemoryTexture::new(
            width as i32,
            height as i32,
            gdk::MemoryFormat::R8g8b8a8,
            &glib::Bytes::from_owned(pixels.into_raw()),
            width as usize * 4,
          );
          picture.set_paintable(Some(&texture));
        }
      }
    });
  }
}

/// A button that also teaches its key.
fn key_button(key: &str, label: &str) -> gtk::Button {
  let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
  let cap = gtk::Label::new(Some(key));
  cap.add_css_class("keycap");
  content.append(&cap);
  content.append(&gtk::Label::new(Some(label)));
  let button = gtk::Button::builder()
    .child(&content)
    .focus_on_click(false)
    .has_frame(false)
    .build();
  button.update_property(&[gtk::accessible::Property::Label(label)]);
  button
}

fn entry_row(entry: &Entry) -> gtk::ListBoxRow {
  let icon = match entry.kind {
    Kind::Image => "image-x-generic",
    Kind::Video => "video-x-generic",
  };
  let detail = format!("{} · {}", entry.date(), entry.readable_size());
  let row = picker::row(icon, &entry.name(), &detail, "");
  if let Some(picture) = row
    .child()
    .and_then(|content| content.first_child())
    .and_downcast::<gtk::Image>()
  {
    picture.set_pixel_size(THUMBNAIL.1 as i32);
    picture.set_size_request(THUMBNAIL.0 as i32, THUMBNAIL.1 as i32);
  }
  row
}
