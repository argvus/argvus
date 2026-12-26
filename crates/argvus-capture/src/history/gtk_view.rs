//! The history as a GTK surface, with thumbnails.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use argvus_capture_core::history::Entry;
use argvus_capture_core::output::Kind;
use argvus_capture_core::{CaptureError, Result, desktop};
use argvus_single_instance::{Claim, Target};
use argvus_theme_selector::picker;
use gtk::{gdk, gio, glib, prelude::*};

use super::{
  After, FILTERS, Filter, GTK_NAMESPACE, History, NEW_KEY, OPERATIONS, Operation, SEARCH_KEY,
  operation_for,
};
use crate::text::tr;

const THUMBNAIL: (u32, u32) = (144, 81);
/// Thumbnails of older captures would take long and are rarely seen.
const MAX_THUMBNAILS: usize = 200;
const LIST_PAGE: &str = "list";
const CONFIRM_PAGE: &str = "confirm";

pub(super) fn run() -> Result<()> {
  let claim = argvus_single_instance::claim("capture-history", Target::Namespace(GTK_NAMESPACE))?;
  let Claim::Start(_guard) = claim else {
    return Ok(());
  };
  gtk::init().map_err(|error| CaptureError::Invalid(error.to_string()))?;
  crate::text::apply_direction();
  let view = View::open(History::load(desktop::open)?);
  view.main_loop.run();
  view.window.destroy();
  Ok(())
}

struct View {
  history: RefCell<History>,
  window: gtk::Window,
  pages: gtk::Stack,
  filters: gtk::Box,
  search: gtk::SearchEntry,
  list: gtk::ListBox,
  empty: gtk::Label,
  choices: gtk::ListBox,
  status: gtk::Label,
  /// The pictures already read, kept while the filter and the search change.
  thumbnails: RefCell<HashMap<PathBuf, gdk::Texture>>,
  /// Counts the fillings of the list. A loader of an older one stops.
  filling: Cell<u32>,
  main_loop: glib::MainLoop,
}

impl View {
  fn open(history: History) -> Rc<Self> {
    let title = tr("history.title");
    let window = picker::window(GTK_NAMESPACE, title, &argvus_i18n::user_locale());
    let panel = picker::panel(&window, title);
    let pages = gtk::Stack::new();
    pages.set_vexpand(true);
    panel.append(&pages);

    let browser = gtk::Box::new(gtk::Orientation::Vertical, 12);
    let filters = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    filters.add_css_class("footer");
    browser.append(&filters);
    let search = gtk::SearchEntry::builder()
      .placeholder_text(tr("history.search_hint"))
      .build();
    search.add_css_class("argvus-search");
    browser.append(&search);
    let list = gtk::ListBox::new();
    let empty = gtk::Label::new(None);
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
      .max_children_per_line(OPERATIONS.len() as u32 + 3)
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
      filters,
      search,
      list,
      empty,
      choices,
      status,
      thumbnails: RefCell::default(),
      filling: Cell::new(0),
      main_loop: glib::MainLoop::new(None, false),
    });
    view.connect(&buttons);
    view.connect_filters();
    view.connect_search();
    view.fill();
    view.window.present();
    view.focus_selected();
    view
  }

  /// Shows the entries of the history, for example after a new search.
  fn fill(self: &Rc<Self>) {
    {
      let history = self.history.borrow();
      self.empty.set_label(history.empty_message());
      self.list.remove_all();
      for entry in &history.entries {
        self.list.append(&entry_row(entry));
      }
    }
    self.select_current();
    self.load_thumbnails();
  }

  fn connect_filters(self: &Rc<Self>) {
    let mut group: Option<gtk::ToggleButton> = None;
    for (key, filter, label) in FILTERS {
      let button = gtk::ToggleButton::builder()
        .child(&key_content(key, tr(label)))
        .focus_on_click(false)
        // Only the chosen filter has a background.
        .has_frame(false)
        .active(filter == Filter::default())
        .build();
      button.update_property(&[gtk::accessible::Property::Label(tr(label))]);
      button.set_group(group.as_ref());
      let weak = Rc::downgrade(self);
      button.connect_toggled(move |button| {
        if let Some(view) = weak.upgrade()
          && button.is_active()
        {
          view.history.borrow_mut().set_filter(filter);
          view.show_status();
          view.fill();
          view.focus_selected();
        }
      });
      self.filters.append(&button);
      group.get_or_insert(button);
    }
  }

  /// The same as a click on the button of `filter`.
  fn choose_filter(&self, filter: Filter) {
    let index = FILTERS.iter().position(|(_, other, _)| *other == filter);
    let button = std::iter::successors(self.filters.first_child(), WidgetExt::next_sibling)
      .nth(index.unwrap_or_default())
      .and_downcast::<gtk::ToggleButton>();
    if let Some(button) = button {
      button.set_active(true);
    }
  }

  fn connect_search(self: &Rc<Self>) {
    let weak = Rc::downgrade(self);
    self.search.connect_changed(move |search| {
      if let Some(view) = weak.upgrade() {
        view.history.borrow_mut().set_query(&search.text());
        view.show_status();
        view.fill();
      }
    });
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
    let search = key_button(SEARCH_KEY, tr("history.search"));
    let entry = self.search.clone();
    search.connect_clicked(move |_| {
      entry.grab_focus();
    });
    buttons.insert(&search, -1);
    let new = key_button(NEW_KEY, tr("history.new"));
    let weak = Rc::downgrade(self);
    new.connect_clicked(move |_| {
      if let Some(view) = weak.upgrade() {
        view.start_capture();
      }
    });
    buttons.insert(&new, -1);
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
  }

  fn is_searching(&self) -> bool {
    gtk::prelude::GtkWindowExt::focus(&self.window)
      .is_some_and(|focus| focus.is_ancestor(&self.search))
  }

  /// The keys while the search has the focus. The others are its text.
  fn search_key_pressed(&self, key: gdk::Key) -> glib::Propagation {
    match key {
      gdk::Key::Escape => {
        self.search.set_text("");
        self.focus_selected();
      }
      gdk::Key::Return | gdk::Key::KP_Enter => self.run(Operation::Open),
      gdk::Key::Down | gdk::Key::Up => self.focus_selected(),
      _ => return glib::Propagation::Proceed,
    }
    glib::Propagation::Stop
  }

  fn key_pressed(self: &Rc<Self>, key: gdk::Key) -> glib::Propagation {
    let confirms = self.pages.visible_child_name().as_deref() == Some(CONFIRM_PAGE);
    if !confirms && self.is_searching() {
      return self.search_key_pressed(key);
    }
    let character = key.to_unicode();
    match key {
      gdk::Key::slash if !confirms => {
        self.search.grab_focus();
      }
      gdk::Key::n | gdk::Key::N if !confirms => self.start_capture(),
      // Leaves one thing at a time: the search first, then the history.
      gdk::Key::Escape if !confirms && !self.search.text().is_empty() => self.search.set_text(""),
      gdk::Key::Escape if confirms => self.answer(false),
      gdk::Key::Escape => self.main_loop.quit(),
      gdk::Key::Return | gdk::Key::KP_Enter if !confirms => self.run(Operation::Open),
      gdk::Key::Delete | gdk::Key::KP_Delete if !confirms => self.run(Operation::Trash),
      _ if !confirms => {
        if let Some(filter) = character.and_then(Filter::from_key) {
          self.choose_filter(filter);
        } else if let Some(operation) = character.and_then(operation_for) {
          self.run(operation);
        } else {
          return glib::Propagation::Proceed;
        }
      }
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
    let after = self.history.borrow_mut().run(operation);
    self.finish(after);
  }

  fn start_capture(&self) {
    let after = self.history.borrow_mut().start_capture();
    self.finish(after);
  }

  fn finish(&self, after: After) {
    self.show_status();
    // This surface is above every window, so it would hide an opened file.
    if after != After::Stay {
      self.main_loop.quit();
    }
  }

  fn answer(self: &Rc<Self>, confirmed: bool) {
    self.pages.set_visible_child_name(LIST_PAGE);
    if confirmed {
      self.history.borrow_mut().trash();
      self.fill();
      self.show_status();
    }
    self.focus_selected();
  }

  fn show_status(&self) {
    self.status.set_label(&self.history.borrow().status);
  }

  /// Fills the pictures one by one, without blocking the list.
  fn load_thumbnails(self: &Rc<Self>) {
    let filling = self.filling.get().wrapping_add(1);
    self.filling.set(filling);
    let mut images: Vec<(PathBuf, gtk::Image)> = self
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
    images.retain(|(path, picture)| match self.thumbnails.borrow().get(path) {
      Some(texture) => {
        picture.set_paintable(Some(texture));
        false
      }
      None => true,
    });
    let weak = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      for (path, picture) in images {
        if weak
          .upgrade()
          .is_none_or(|view| view.filling.get() != filling)
        {
          return;
        }
        let file = path.clone();
        let thumbnail = gio::spawn_blocking(move || {
          let (width, height) = THUMBNAIL;
          Some(
            image::open(file)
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
          if let Some(view) = weak.upgrade() {
            view.thumbnails.borrow_mut().insert(path, texture.upcast());
          }
        }
      }
    });
  }
}

/// The key of a button followed by its label.
fn key_content(key: &str, label: &str) -> gtk::Box {
  let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
  let cap = gtk::Label::new(Some(key));
  cap.add_css_class("keycap");
  content.append(&cap);
  content.append(&gtk::Label::new(Some(label)));
  content
}

/// A button that also teaches its key.
fn key_button(key: &str, label: &str) -> gtk::Button {
  let button = gtk::Button::builder()
    .child(&key_content(key, label))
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
