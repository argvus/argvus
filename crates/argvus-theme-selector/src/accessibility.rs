//! Live contrast styles for the desktop application surfaces.

use std::{cell::Cell, time::Duration};

use gtk::{gio, glib, prelude::*};

/// Installs a temporary stylesheet scoped to this application's widgets.
pub fn watch(window: &impl IsA<gtk::Window>, scope: &str, surfaces: &str) {
  let window = window.as_ref();
  let display = WidgetExt::display(window);
  let provider = gtk::CssProvider::new();
  let blur = if (gtk::major_version(), gtk::minor_version()) >= (4, 22) {
    "backdrop-filter: none;"
  } else {
    ""
  };
  let foreground = "#ffffff";
  let background = "#000000";
  let accent = "#ffdf70";
  let css = format!(
    "@define-color argvus_high_contrast_accent {accent};
     {scope} {{ color: {foreground}; }}
     {surfaces} {{ background: {background}; color: {foreground}; {blur} }}
     {scope} label {{ color: {foreground}; }}
     {scope} .brand, {scope} .brand label, {scope} .lifecycle-brand {{ background: {accent}; color: {background}; }}
     {scope} .storage-popup-menu, {scope} .keycap {{ border-color: {foreground}; }}
     {scope} .weather-dashboard .high {{ color: {accent}; }}
     {scope} .weather-dashboard .low {{ color: #a6ddff; }}
     {scope} .weather-dashboard drawingarea {{ color: {accent}; }}
     {scope} button, {scope} entry, {scope} dropdown button, {scope} textview text {{
       background: #202020; color: {foreground}; border-color: {foreground};
     }}
     {scope} row:selected, {scope} row:hover, {scope} button:hover, {scope} button.selected,
     {scope} .storage-menu-row:hover, {scope} .storage-menu-row.pointer-over,
     {scope} .storage-menu-row.submenu-open {{
       background: #404040; color: {foreground};
     }}
     {scope} *:focus-visible {{ outline: 2px solid {accent}; outline-offset: -2px; }}"
  );
  let enabled = argvus_theme_core::accessibility::high_contrast();
  if enabled {
    provider.load_from_string(&css);
  }
  gtk::style_context_add_provider_for_display(
    &display,
    &provider,
    gtk::STYLE_PROVIDER_PRIORITY_USER + 2,
  );
  let refresh = {
    let provider = provider.clone();
    let enabled = Cell::new(enabled);
    move || {
      let current = argvus_theme_core::accessibility::high_contrast();
      if enabled.replace(current) != current {
        provider.load_from_string(if current { &css } else { "" });
      }
    }
  };
  let path = argvus_theme_core::accessibility::effects_path();
  let monitor = path.as_deref().and_then(|path| {
    gio::File::for_path(path.parent()?)
      .monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE)
      .ok()
  });
  let source = if let (Some(path), Some(monitor)) = (path, monitor.as_ref()) {
    let target = gio::File::for_path(path);
    monitor.connect_changed(move |_, file, other_file, _| {
      if file.equal(&target) || other_file.is_some_and(|file| file.equal(&target)) {
        refresh();
      }
    });
    None
  } else {
    Some(glib::timeout_add_local(
      Duration::from_millis(250),
      move || {
        refresh();
        glib::ControlFlow::Continue
      },
    ))
  };

  let source = std::cell::RefCell::new(source);
  window.connect_destroy(move |_| {
    if let Some(monitor) = &monitor {
      monitor.cancel();
    }
    if let Some(source) = source.borrow_mut().take() {
      source.remove();
    }
    gtk::style_context_remove_provider_for_display(&display, &provider);
  });
}
