use crate::{FIELDS, Form, choice_label};
use argvus_i18n::{Lang, tr};
use argvus_web_apps_core::{App, Error, Store};
use gtk::{gdk, gio, glib, prelude::*};
use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};
use std::{
  cell::{Cell, RefCell},
  process::ExitCode,
  rc::Rc,
};

pub(crate) fn run(store: Store, lang: Lang) -> ExitCode {
  let app = gtk::Application::builder()
    .application_id("sh.argvus.WebApps")
    .build();
  app.connect_activate(move |application| {
    if let Some(window) = application.active_window() {
      window.present();
      return;
    }
    Manager::open(application, store.clone(), lang);
  });
  let code = app.run_with_args::<&str>(&[]);
  ExitCode::from(code.get())
}

struct Manager {
  store: Store,
  lang: Lang,
  window: glib::WeakRef<gtk::ApplicationWindow>,
  stack: gtk::Stack,
  search: gtk::SearchEntry,
  list: gtk::ListBox,
  status: gtk::Label,
  actions: [gtk::Button; 4],
  apps: RefCell<Vec<App>>,
  visible: RefCell<Vec<App>>,
  busy: Cell<bool>,
}

impl Manager {
  fn open(application: &gtk::Application, store: Store, lang: Lang) {
    gtk::Widget::set_default_direction(match lang.direction() {
      argvus_i18n::TextDirection::LeftToRight => gtk::TextDirection::Ltr,
      argvus_i18n::TextDirection::RightToLeft => gtk::TextDirection::Rtl,
    });
    let layer_shell = gtk4_layer_shell::is_supported();
    let window = gtk::ApplicationWindow::builder()
      .application(application)
      .title(tr(lang, "title"))
      .default_width(760)
      .default_height(560)
      .decorated(!layer_shell)
      .build();
    if layer_shell {
      window.init_layer_shell();
      window.set_namespace(Some("argvus-web-apps"));
      window.set_layer(Layer::Overlay);
      window.set_keyboard_mode(KeyboardMode::Exclusive);
      window.set_exclusive_zone(-1);
    }
    window.add_css_class("web-apps");
    apply_theme(&window);
    argvus_theme_selector::accessibility::watch(&window, ".web-apps", ".web-apps");
    let panel = gtk::Box::new(gtk::Orientation::Vertical, 12);
    panel.add_css_class("panel");
    let header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let brand = gtk::Label::new(Some("ARGVUS"));
    brand.add_css_class("brand");
    let title = tr(lang, "title");
    let heading = gtk::Label::new(Some(title.strip_prefix("ARGVUS ").unwrap_or(title)));
    heading.add_css_class("heading");
    header.append(&brand);
    header.append(&heading);
    panel.append(&header);
    let stack = gtk::Stack::new();
    stack.set_vexpand(true);
    panel.append(&stack);
    let main = gtk::Box::new(gtk::Orientation::Vertical, 12);
    let search = gtk::SearchEntry::builder()
      .placeholder_text(tr(lang, "search"))
      .build();
    search.add_css_class("argvus-search");
    main.append(&search);
    let list = gtk::ListBox::new();
    list.set_activate_on_single_click(false);
    let scroller = gtk::ScrolledWindow::builder()
      .vexpand(true)
      .hscrollbar_policy(gtk::PolicyType::Never)
      .child(&list)
      .build();
    main.append(&scroller);
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let actions =
      ["new", "launch", "edit", "remove"].map(|key| gtk::Button::with_label(tr(lang, key)));
    actions[0].add_css_class("suggested-action");
    actions[3].add_css_class("destructive-action");
    for button in &actions {
      bar.append(button);
    }
    main.append(&bar);
    stack.add_named(&main, Some("list"));
    let status = gtk::Label::new(None);
    status.add_css_class("footer");
    status.set_xalign(0.0);
    status.set_wrap(true);
    panel.append(&status);
    window.set_child(Some(&panel));
    let manager = Rc::new(Self {
      store,
      lang,
      window: window.downgrade(),
      stack,
      search,
      list,
      status,
      actions,
      apps: RefCell::default(),
      visible: RefCell::default(),
      busy: Cell::new(false),
    });
    for (index, button) in manager.actions.iter().enumerate() {
      let manager = Rc::downgrade(&manager);
      button.connect_clicked(move |_| {
        if let Some(manager) = manager.upgrade() {
          manager.action(index);
        }
      });
    }
    manager.search.connect_search_changed({
      let manager = Rc::downgrade(&manager);
      move |_| {
        if let Some(manager) = manager.upgrade() {
          manager.render();
        }
      }
    });
    manager.list.connect_row_activated({
      let manager = Rc::downgrade(&manager);
      move |_, _| {
        if let Some(manager) = manager.upgrade() {
          manager.action(1);
        }
      }
    });
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed({
      let manager = Rc::clone(&manager);
      move |_, key, _, modifiers| {
        if manager.busy.get() {
          return glib::Propagation::Proceed;
        }
        let main = manager.stack.visible_child_name().as_deref() == Some("list");
        let control = modifiers.contains(gdk::ModifierType::CONTROL_MASK);
        match key {
          gdk::Key::Escape if !main => manager.main(),
          gdk::Key::Escape => {
            if let Some(window) = manager.window.upgrade() {
              window.close();
            }
          }
          gdk::Key::f if control && main => {
            manager.search.grab_focus();
          }
          gdk::Key::Down if main && manager.search.focus_child().is_some() => {
            if let Some(row) = manager.list.selected_row() {
              row.grab_focus();
            }
          }
          gdk::Key::n if control && main => manager.action(0),
          gdk::Key::e if control && main => manager.action(2),
          gdk::Key::Delete if control && main => manager.action(3),
          _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
      }
    });
    window.add_controller(keys);
    manager.search.grab_focus();
    window.present();
    manager.refresh();
  }

  fn message(&self, key: &str) {
    self.status.set_text(tr(self.lang, key));
  }

  fn selected(&self) -> Option<App> {
    let row = self.list.selected_row()?;
    self.visible.borrow().get(row.index() as usize).cloned()
  }

  fn render(&self) {
    let previous = self.selected().map(|app| app.id);
    while let Some(row) = self.list.first_child() {
      self.list.remove(&row);
    }
    let visible: Vec<_> = self
      .apps
      .borrow()
      .iter()
      .filter(|app| app.matches(&self.search.text()))
      .cloned()
      .collect();
    let mut selected = 0;
    for (index, app) in visible.iter().enumerate() {
      if previous.as_deref() == Some(&app.id) {
        selected = index as i32;
      }
      let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
      let icon = gtk::Image::from_icon_name(&app.installed_icon);
      icon.set_pixel_size(32);
      row.append(&icon);
      let text = gtk::Box::new(gtk::Orientation::Vertical, 4);
      for (value, class) in [(&app.name, "app-name"), (&app.url, "secondary")] {
        let label = gtk::Label::new(Some(value));
        label.add_css_class(class);
        label.set_xalign(0.0);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        text.append(&label);
      }
      text.set_hexpand(true);
      row.append(&text);
      let browser = gtk::Label::new(Some(&choice_label(
        self.lang,
        app.browser.as_deref().unwrap_or("auto"),
      )));
      browser.add_css_class("secondary");
      row.append(&browser);
      self.list.append(&row);
    }
    *self.visible.borrow_mut() = visible;
    self
      .list
      .select_row(self.list.row_at_index(selected).as_ref());
    self.message(if self.apps.borrow().is_empty() {
      "empty"
    } else if self.visible.borrow().is_empty() {
      "no_results"
    } else {
      "shortcuts"
    });
  }

  fn job<T: Send + 'static>(
    self: &Rc<Self>,
    operation: impl FnOnce(Store) -> Result<T, Error> + Send + 'static,
    done: impl FnOnce(&Rc<Self>, T) + 'static,
  ) {
    if self.busy.replace(true) {
      return;
    }
    self.stack.set_sensitive(false);
    self.message("loading");
    let store = self.store.clone();
    let manager = Rc::clone(self);
    glib::spawn_future_local(async move {
      let result = gio::spawn_blocking(move || operation(store)).await;
      manager.busy.set(false);
      manager.stack.set_sensitive(true);
      match result {
        Ok(Ok(result)) => done(&manager, result),
        Ok(Err(error)) => manager.message(error.key()),
        Err(_) => manager.message("error.storage"),
      }
    });
  }

  fn refresh(self: &Rc<Self>) {
    self.job(
      |store| store.list(),
      |manager, apps| {
        *manager.apps.borrow_mut() = apps;
        manager.render();
        manager.search.grab_focus();
      },
    );
  }

  fn main(&self) {
    self.stack.set_visible_child_name("list");
    if let Some(page) = self.stack.child_by_name("detail") {
      self.stack.remove(&page);
    }
    self.search.grab_focus();
    self.render();
  }

  fn action(self: &Rc<Self>, index: usize) {
    if self.busy.get() {
      return;
    }
    if index == 0 {
      self.form(None);
      return;
    }
    let Some(app) = self.selected() else {
      return;
    };
    match index {
      1 => self.job(
        move |store| store.launch(&app.id),
        |manager, ()| {
          if let Some(window) = manager.window.upgrade() {
            window.close();
          }
        },
      ),
      2 => self.form(Some(app)),
      3 => self.confirm(app, false),
      _ => {}
    }
  }

  fn page(&self) -> gtk::Box {
    if let Some(page) = self.stack.child_by_name("detail") {
      self.stack.remove(&page);
    }
    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let scroll = gtk::ScrolledWindow::builder().child(&content).build();
    self.stack.add_named(&scroll, Some("detail"));
    self.stack.set_visible_child_name("detail");
    self.status.set_text("");
    content
  }

  fn form(self: &Rc<Self>, previous: Option<App>) {
    self.job(
      move |_| Ok(Form::new(previous)),
      |manager, form| manager.show_form(form),
    );
  }

  fn show_form(self: &Rc<Self>, form: Form) {
    let page = self.page();
    let mut readers = Vec::<Box<dyn Fn() -> String>>::new();
    for (index, key) in FIELDS.iter().enumerate() {
      let label = gtk::Label::new(Some(tr(self.lang, key)));
      label.set_xalign(0.0);
      page.append(&label);
      let choices: Vec<_> = form.choices(index).into_iter().map(str::to_owned).collect();
      if choices.is_empty() {
        let entry = gtk::Entry::builder().text(&form.values[index]).build();
        label.set_mnemonic_widget(Some(&entry));
        page.append(&entry);
        if index == 0 {
          entry.grab_focus();
        }
        readers.push(Box::new(move || entry.text().into()));
      } else {
        let labels: Vec<_> = choices
          .iter()
          .map(|value| choice_label(self.lang, value))
          .collect();
        let labels: Vec<_> = labels.iter().map(String::as_str).collect();
        let menu = gtk::DropDown::from_strings(&labels);
        menu.set_selected(
          choices
            .iter()
            .position(|value| *value == form.values[index])
            .unwrap_or_default() as u32,
        );
        page.append(&menu);
        readers.push(Box::new(move || {
          choices
            .get(menu.selected() as usize)
            .cloned()
            .unwrap_or_default()
        }));
      }
    }
    let save = gtk::Button::with_label(tr(self.lang, "save"));
    save.add_css_class("suggested-action");
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    bar.set_halign(gtk::Align::End);
    self.cancel_button(&bar);
    bar.append(&save);
    page.append(&bar);
    save.connect_clicked({
      let manager = Rc::downgrade(self);
      move |_| {
        let Some(manager) = manager.upgrade() else {
          return;
        };
        let mut form = form.clone();
        for (value, read) in form.values.iter_mut().zip(&readers) {
          *value = read();
        }
        manager.job(
          move |store| form.save(&store),
          |manager, _| {
            manager.main();
            manager.refresh();
          },
        );
      }
    });
  }

  fn cancel_button(self: &Rc<Self>, page: &gtk::Box) -> gtk::Button {
    let button = gtk::Button::with_label(tr(self.lang, "cancel"));
    page.append(&button);
    button.connect_clicked({
      let manager = Rc::downgrade(self);
      move |_| {
        if let Some(manager) = manager.upgrade() {
          manager.main();
        }
      }
    });
    button
  }

  fn confirm(self: &Rc<Self>, app: App, delete_profile: bool) {
    let page = self.page();
    let key = if delete_profile {
      "confirm_profile"
    } else {
      "confirm_remove"
    };
    let label = gtk::Label::new(Some(&format!("{}\n{}", tr(self.lang, key), app.name)));
    label.set_wrap(true);
    page.append(&label);
    let remove = gtk::Button::with_label(tr(
      self.lang,
      if delete_profile {
        "remove_profile"
      } else {
        "remove"
      },
    ));
    remove.add_css_class("destructive-action");
    page.append(&remove);
    if app.isolated && !delete_profile {
      let button = gtk::Button::with_label(tr(self.lang, "remove_profile"));
      page.append(&button);
      button.connect_clicked({
        let manager = Rc::downgrade(self);
        let app = app.clone();
        move |_| {
          if let Some(manager) = manager.upgrade() {
            manager.confirm(app.clone(), true);
          }
        }
      });
    }
    self.cancel_button(&page).grab_focus();
    remove.connect_clicked({
      let manager = Rc::downgrade(self);
      move |_| {
        if let Some(manager) = manager.upgrade() {
          let id = app.id.clone();
          manager.job(
            move |store| store.remove(&id, delete_profile),
            |manager, ()| {
              manager.main();
              manager.refresh();
            },
          );
        }
      }
    });
  }
}

fn css_color(color: ratatui::style::Color) -> String {
  match color {
    ratatui::style::Color::Rgb(red, green, blue) => format!("#{red:02x}{green:02x}{blue:02x}"),
    _ => "currentColor".into(),
  }
}

fn apply_theme(window: &gtk::ApplicationWindow) {
  let config = argvus_config_core::ConfigStore::from_environment()
    .and_then(|store| store.load_effective())
    .ok();
  let setting = |key| config.as_ref().and_then(|document| document.get(key));
  let enabled = |key| {
    setting(key)
      .and_then(serde_json::Value::as_bool)
      .unwrap_or(true)
  };
  let opacity = if enabled("/effects/transparency_control-center_enabled")
    && enabled("/effects/blur_control-center_enabled")
    && enabled("/effects/blur_global_enabled")
  {
    1.0
      - setting("/effects/transparency_control-center_value")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(15)
        .min(100) as f64
        / 100.0
  } else {
    1.0
  };
  let radius = config
    .as_ref()
    .map_or(0, |document| document.window_rounding());
  let border = setting("/layout/window/border_size")
    .and_then(serde_json::Value::as_u64)
    .unwrap_or(1);
  let theme = argvus_theme::Theme::load();
  let [bg, fg, accent, on_accent, error] = [
    theme.background,
    theme.foreground,
    theme.accent,
    theme.selected_foreground,
    theme.error,
  ]
  .map(css_color);
  let blur = if opacity < 1.0 && gtk::minor_version() >= 22 {
    "backdrop-filter: blur(20px);"
  } else {
    ""
  };
  let search =
    argvus_theme_selector::render::search_css(".web-apps", &fg, &accent, &format!("{radius}px"));
  let provider = gtk::CssProvider::new();
  provider.load_from_string(&format!(
    "window.web-apps {{ background: transparent; color: {fg}; font: 15px monospace; }}
     .web-apps .panel {{ background: alpha({bg}, {opacity}); {blur} border: {border}px solid alpha({fg}, .38); border-radius: {radius}px; padding: 20px; }}
     .web-apps .heading, .web-apps .brand {{ font-size: 22px; font-weight: bold; }}
     .web-apps .brand {{ background: {accent}; color: {on_accent}; padding: 4px 10px; }}
     .web-apps list {{ background: transparent; }}
     .web-apps row {{ padding: 8px; margin-bottom: 5px; }}
     .web-apps row, .web-apps button, .web-apps entry {{ border: 1px solid alpha({fg}, .22); border-radius: {radius}px; background: alpha({fg}, .045); color: {fg}; }}
     .web-apps row:selected, .web-apps row:hover, .web-apps button:hover {{ background: alpha({accent}, .24); border-color: {accent}; }}
     .web-apps row:focus-visible, .web-apps button:focus-visible, .web-apps entry:focus-within {{ outline: 2px solid {accent}; outline-offset: -2px; }}
     .web-apps button.suggested-action {{ background: {accent}; color: {on_accent}; border-color: {accent}; }}
     .web-apps button.suggested-action:hover {{ background: mix({accent}, {bg}, .12); }}
     .web-apps button.destructive-action {{ color: {error}; }}
     .web-apps .app-name {{ font-weight: bold; }}
     .web-apps .secondary {{ opacity: .75; font-size: 13px; }}
     .web-apps .footer {{ border-top: 1px solid {accent}; padding-top: 12px; }}
     {search}"
  ));
  gtk::style_context_add_provider_for_display(
    &gtk::prelude::WidgetExt::display(window),
    &provider,
    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
  );
}
