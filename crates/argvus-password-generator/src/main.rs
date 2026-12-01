//! GTK layer-shell password generator.
mod generator;

use argvus_i18n::{Lang, TextDirection};
use argvus_theme_selector::picker;
use generator::Mode;
use gtk::{gdk, gio, glib, prelude::*};
use std::{
  cell::RefCell,
  io::Write,
  process::{Command, Stdio},
  rc::Rc,
};

fn main() -> glib::ExitCode {
  match std::env::args_os().skip(1).collect::<Vec<_>>().as_slice() {
    [] => {}
    [arg] if arg == "--help" || arg == "-h" => {
      println!("usage: argvus password-generator");
      return glib::ExitCode::SUCCESS;
    }
    _ => {
      eprintln!("usage: argvus password-generator");
      return glib::ExitCode::FAILURE;
    }
  }
  let app = gtk::Application::builder()
    .application_id("sh.argvus.PasswordGenerator")
    .build();
  app.connect_activate(|app| {
    if let Some(window) = app.active_window() {
      window.present();
    } else {
      open(app);
    }
  });
  app.run_with_args::<&str>(&[])
}

fn open(app: &gtk::Application) {
  let locale = argvus_i18n::user_locale();
  let lang = Lang::for_domain(&locale, "password-generator");
  gtk::Widget::set_default_direction(match lang.direction() {
    TextDirection::LeftToRight => gtk::TextDirection::Ltr,
    TextDirection::RightToLeft => gtk::TextDirection::Rtl,
  });
  let title = lang.tr("title");
  let window = picker::window(
    "argvus-password-generator",
    &format!("ARGVUS {title}"),
    &locale,
  );
  window.set_default_size(520, 420);
  window.set_application(Some(app));
  let panel = picker::panel(&window, &title);
  let modes = gtk::Stack::new();
  let tabs = gtk::StackSwitcher::builder().stack(&modes).build();
  panel.append(&heading(&lang.tr("type")));
  panel.append(&tabs);
  panel.append(&heading(&lang.tr("customize")));
  panel.append(&modes);

  let value = gtk::Label::builder()
    .wrap(true)
    .wrap_mode(gtk::pango::WrapMode::WordChar)
    .justify(gtk::Justification::Center)
    .build();
  value.set_direction(gtk::TextDirection::Ltr);
  value.add_css_class("monospace");
  let result = gtk::Frame::builder()
    .child(&value)
    .height_request(72)
    .build();
  let status = heading("");
  let copy = gtk::Button::with_label(&lang.tr("copy"));
  copy.add_css_class("suggested-action");
  let refresh = gtk::Button::with_label(&lang.tr("refresh"));
  let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 10);
  buttons.set_homogeneous(true);
  buttons.append(&copy);
  buttons.append(&refresh);
  panel.append(&heading(&lang.tr("result")));
  panel.append(&result);
  panel.append(&status);
  panel.append(&buttons);

  let current = Rc::new(RefCell::new(None::<String>));
  let busy = Rc::new(std::cell::Cell::new(false));
  let generators = Rc::new(RefCell::new(Vec::<Box<dyn Fn() -> Option<String>>>::new()));
  let regenerate = {
    let modes = modes.downgrade();
    let (value, status, copy, current, busy, generators) = (
      value.clone(),
      status.clone(),
      copy.clone(),
      current.clone(),
      busy.clone(),
      generators.clone(),
    );
    Rc::new(move || {
      let Some(modes) = modes.upgrade() else { return };
      let Some(index) = modes
        .visible_child_name()
        .and_then(|name| name.parse::<usize>().ok())
      else {
        return;
      };
      let next = generators
        .borrow()
        .get(index)
        .and_then(|generate| generate());
      value.set_label(next.as_deref().unwrap_or(""));
      let message = if next.is_some() {
        String::new()
      } else {
        lang.tr("generation_error")
      };
      status.set_label(&message);
      copy.set_sensitive(next.is_some() && !busy.get());
      current.replace(next);
    })
  };

  for (index, (key, length, options)) in [
    ("random", 20, Some(("numbers", "symbols"))),
    ("words", 8, Some(("capitalize", "full"))),
    ("pin", 6, None),
  ]
  .into_iter()
  .enumerate()
  {
    let mode = move |first, second| match index {
      0 => Mode::Random {
        numbers: first,
        symbols: second,
      },
      1 => Mode::Words {
        capitalize: first,
        full: second,
      },
      _ => Mode::Pin,
    };
    let (min, max) = mode(false, false).limits();
    let page = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let label = heading(&lang.tr(if index == 1 { "parts" } else { "characters" }));
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, min as f64, max as f64, 1.0);
    scale.set_hexpand(true);
    scale.set_draw_value(false);
    scale.set_value(length as f64);
    scale.update_relation(&[gtk::accessible::Relation::LabelledBy(&[label.upcast_ref()])]);
    let count = gtk::Label::new(Some(&length.to_string()));
    count.set_width_chars(3);
    row.append(&label);
    row.append(&scale);
    row.append(&count);
    page.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    page.append(&row);
    let toggles = options.map(|(first, second)| {
      let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
      row.set_homogeneous(true);
      let first = append_switch(&row, &lang.tr(first));
      let second = append_switch(&row, &lang.tr(second));
      page.append(&row);
      for button in [&first, &second] {
        let regenerate = regenerate.clone();
        button.connect_active_notify(move |_| regenerate());
      }
      (first, second)
    });
    let scale_ref = scale.downgrade();
    let toggle_refs = toggles.map(|(first, second)| (first.downgrade(), second.downgrade()));
    generators.borrow_mut().push(Box::new(move || {
      let (first, second) = toggle_refs
        .as_ref()
        .map_or((false, false), |(first, second)| {
          (
            first.upgrade().is_some_and(|button| button.is_active()),
            second.upgrade().is_some_and(|button| button.is_active()),
          )
        });
      mode(first, second).generate(scale_ref.upgrade()?.value() as usize)
    }));
    let regenerate = regenerate.clone();
    scale.connect_value_changed(move |scale| {
      count.set_label(&(scale.value() as usize).to_string());
      regenerate();
    });
    modes.add_titled(&page, Some(&index.to_string()), &lang.tr(key));
  }

  let on_tab = regenerate.clone();
  modes.connect_visible_child_notify(move |_| on_tab());
  let on_refresh = regenerate.clone();
  refresh.connect_clicked(move |_| on_refresh());
  copy.connect_clicked(move |button| {
    let Some(secret) = current.borrow().clone() else {
      return;
    };
    busy.set(true);
    button.set_sensitive(false);
    let (button, status, current, busy) = (
      button.downgrade(),
      status.downgrade(),
      current.clone(),
      busy.clone(),
    );
    glib::spawn_future_local(async move {
      let copied = matches!(
        gio::spawn_blocking(move || copy_sensitive(&secret)).await,
        Ok(Ok(()))
      );
      busy.set(false);
      if let (Some(button), Some(status)) = (button.upgrade(), status.upgrade()) {
        button.set_sensitive(current.borrow().is_some());
        status.set_label(&lang.tr(if copied { "copied" } else { "copy_error" }));
      }
    });
  });
  let keys = gtk::EventControllerKey::new();
  let weak_window = window.downgrade();
  keys.connect_key_pressed(move |_, key, _, _| {
    if key == gdk::Key::Escape {
      if let Some(window) = weak_window.upgrade() {
        window.close();
      }
      return glib::Propagation::Stop;
    }
    glib::Propagation::Proceed
  });
  window.add_controller(keys);
  regenerate();
  window.present();
}

fn append_switch(parent: &gtk::Box, text: &str) -> gtk::Switch {
  let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
  let label = heading(text);
  label.set_hexpand(true);
  let toggle = gtk::Switch::builder().valign(gtk::Align::Center).build();
  toggle.update_relation(&[gtk::accessible::Relation::LabelledBy(&[label.upcast_ref()])]);
  row.append(&label);
  row.append(&toggle);
  parent.append(&row);
  toggle
}

fn heading(text: &str) -> gtk::Label {
  gtk::Label::builder()
    .label(text)
    .xalign(0.0)
    .wrap(true)
    .build()
}

fn copy_sensitive(secret: &str) -> std::io::Result<()> {
  let mut child = Command::new("wl-copy")
    .args(["--sensitive", "--type", "text/plain;charset=utf-8"])
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()?;
  let written = child
    .stdin
    .take()
    .ok_or_else(|| std::io::Error::other("clipboard input unavailable"))
    .and_then(|mut input| input.write_all(secret.as_bytes()));
  let status = child.wait()?;
  written?;
  if status.success() {
    Ok(())
  } else {
    Err(std::io::Error::other("clipboard copy failed"))
  }
}
