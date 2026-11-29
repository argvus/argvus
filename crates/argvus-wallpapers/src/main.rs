//! Visual wallpaper selector and native file chooser entry point.
use argvus_i18n::I18n;
use argvus_theme_selector::{model, picker, preview};
use gtk::{gdk, gio, glib, prelude::*};
use std::{
  path::{Path, PathBuf},
  rc::Rc,
};

fn main() -> glib::ExitCode {
  match std::env::args().nth(1).as_deref() {
    Some("--pick-file") => {
      return match native_file() {
        Ok(Some(path)) => {
          print!("{}", path.display());
          glib::ExitCode::SUCCESS
        }
        Ok(None) => glib::ExitCode::SUCCESS,
        Err(error) => {
          eprintln!("{error}");
          glib::ExitCode::FAILURE
        }
      };
    }
    Some("--help") => {
      println!("usage: argvus wallpapers");
      return glib::ExitCode::SUCCESS;
    }
    Some(_) => return glib::ExitCode::FAILURE,
    None => {}
  }
  let app = gtk::Application::builder()
    .application_id("sh.argvus.Wallpapers")
    .build();
  app.connect_activate(|app| {
    if let Some(window) = app.active_window() {
      window.present();
    } else if let Ok(i18n) = I18n::new("appearance") {
      open(app, Rc::new(i18n));
    }
  });
  app.run_with_args::<&str>(&[])
}

fn native_file() -> Result<Option<PathBuf>, String> {
  gtk::init().map_err(|error| error.to_string())?;
  let dialog = gtk::FileDialog::builder().modal(true).build();
  let filter = gtk::FileFilter::new();
  filter.add_mime_type("image/*");
  let filters = gio::ListStore::new::<gtk::FileFilter>();
  filters.append(&filter);
  dialog.set_filters(Some(&filters));
  match glib::MainContext::default().block_on(dialog.open_future(None::<&gtk::Window>)) {
    Ok(file) => file
      .path()
      .map(Some)
      .ok_or_else(|| "Expected a local image".into()),
    Err(error)
      if error.matches(gtk::DialogError::Dismissed)
        || error.matches(gtk::DialogError::Cancelled) =>
    {
      Ok(None)
    }
    Err(error) => Err(error.to_string()),
  }
}

type Action = Rc<dyn Fn(usize)>;

struct Card {
  label: String,
  detail: String,
  image: Option<PathBuf>,
}

fn same_file(left: &Path, right: &Path) -> bool {
  left
    .canonicalize()
    .is_ok_and(|left| right.canonicalize().is_ok_and(|right| left == right))
}

fn open(app: &gtk::Application, i18n: Rc<I18n>) {
  gtk::Widget::set_default_direction(
    if i18n.direction() == argvus_i18n::TextDirection::RightToLeft {
      gtk::TextDirection::Rtl
    } else {
      gtk::TextDirection::Ltr
    },
  );
  let config = argvus_config_core::ConfigStore::from_environment()
    .and_then(|store| store.load_effective())
    .ok();
  let setting = |key| {
    config
      .as_ref()
      .and_then(|doc| doc.get(key))
      .and_then(serde_json::Value::as_str)
  };
  let active = setting("/appearance/theme")
    .unwrap_or("argvus-dark")
    .trim_end_matches("-spaced");
  let current = setting("/appearance/wallpaper").map(PathBuf::from);
  let catalog = Rc::new(model::Catalog::load(i18n.locale(), active.into()).unwrap_or_default());
  let title = i18n.tr("wallpapers.title");
  let window = picker::window("argvus-wallpapers", &title, i18n.locale());
  window.set_application(Some(app));
  let panel = picker::panel(&window, &title);
  let stack = gtk::Stack::new();
  panel.append(&stack);
  let status = gtk::Label::new(None);
  status.set_wrap(true);
  panel.append(&status);

  let action: Action = {
    let window = window.downgrade();
    let stack = stack.downgrade();
    let catalog = catalog.clone();
    let i18n = i18n.clone();
    let current = current.clone();
    let status = status.clone();
    Rc::new(move |index| {
      let (Some(window), Some(stack)) = (window.upgrade(), stack.upgrade()) else {
        return;
      };
      status.set_text("");
      if index == 0 {
        apply(&window, &status, &i18n, None);
        return;
      }
      let Some(theme) = catalog.themes.get(index - 1) else {
        return;
      };
      let paths = Rc::new(theme.wallpaper_collection());
      let cards = paths
        .iter()
        .map(|path| {
          let default = theme.wallpaper.as_ref() == Some(path);
          let active = current
            .as_ref()
            .or_else(|| catalog.current().and_then(|theme| theme.wallpaper.as_ref()))
            .is_some_and(|current| same_file(path, current));
          Card {
            label: if default {
              i18n.tr("wallpapers.default")
            } else {
              path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
            },
            detail: if active {
              i18n.tr("selector.active")
            } else {
              String::new()
            },
            image: Some(path.clone()),
          }
        })
        .collect();
      let apply_path: Action = {
        let window = window.downgrade();
        let status = status.clone();
        let i18n = i18n.clone();
        Rc::new(move |index| {
          if let (Some(window), Some(path)) = (window.upgrade(), paths.get(index)) {
            apply(&window, &status, &i18n, Some(path.clone()));
          }
        })
      };
      if let Some(old) = stack.child_by_name("collection") {
        stack.remove(&old);
      }
      let collection = page(cards, 0, false, &i18n, apply_path);
      collection.prepend(&gtk::Label::new(Some(model::name(theme, i18n.locale()))));
      stack.add_named(&collection, Some("collection"));
      stack.set_visible_child(&collection);
      focus_card(&collection);
    })
  };
  let mut cards: Vec<_> = catalog
    .themes
    .iter()
    .map(|theme| Card {
      label: model::name(theme, i18n.locale()).into(),
      detail: if theme.id == active {
        i18n.tr("selector.active")
      } else {
        String::new()
      },
      image: theme.wallpaper.clone(),
    })
    .collect();
  let selected = if cards.is_empty() {
    0
  } else {
    catalog.selected + 1
  };
  cards.insert(
    0,
    Card {
      label: i18n.tr("wallpapers.choose"),
      detail: String::new(),
      image: None,
    },
  );
  let themes = page(cards, selected, true, &i18n, action);
  stack.add_named(&themes, Some("themes"));
  let initial_search = page_search(themes.upcast_ref());
  let keys = gtk::EventControllerKey::new();
  keys.set_propagation_phase(gtk::PropagationPhase::Capture);
  let weak = window.downgrade();
  keys.connect_key_pressed(move |_, key, _, _| {
    let arrow = matches!(
      key,
      gdk::Key::Left | gdk::Key::Right | gdk::Key::Up | gdk::Key::Down
    );
    if !arrow && key != gdk::Key::Escape && key != gdk::Key::slash {
      return glib::Propagation::Proceed;
    }
    let Some(page) = stack.visible_child() else {
      return glib::Propagation::Proceed;
    };
    let Some(search) = page_search(&page) else {
      return glib::Propagation::Proceed;
    };
    let search_has_focus = weak
      .upgrade()
      .and_then(|window| gtk::prelude::GtkWindowExt::focus(&window))
      .is_some_and(|focus| focus == search || focus.is_ancestor(&search));
    if arrow {
      if search_has_focus {
        return glib::Propagation::Proceed;
      }
      if let Some(grid) = flow(&page) {
        move_selection(&grid, key);
        return glib::Propagation::Stop;
      }
      return glib::Propagation::Proceed;
    }
    if key == gdk::Key::slash {
      if search_has_focus {
        return glib::Propagation::Proceed;
      }
      search.grab_focus();
    } else if search_has_focus {
      search.set_text("");
      focus_card(&page);
    } else if stack.visible_child_name().as_deref() == Some("collection") {
      stack.set_visible_child_name("themes");
      stack.remove(&page);
      focus_card(&themes);
      status.set_text("");
    } else if let Some(window) = weak.upgrade() {
      window.close();
    }
    glib::Propagation::Stop
  });
  window.add_controller(keys);
  if let Some(search) = initial_search {
    search.grab_focus();
  }
  window.present();
}

fn page_search(page: &gtk::Widget) -> Option<gtk::SearchEntry> {
  let first = page.first_child()?;
  first
    .clone()
    .downcast()
    .ok()
    .or_else(|| first.next_sibling()?.downcast().ok())
}

fn flow(page: &gtk::Widget) -> Option<gtk::FlowBox> {
  page
    .last_child()?
    .prev_sibling()?
    .downcast::<gtk::ScrolledWindow>()
    .ok()?
    .child()?
    .downcast::<gtk::Viewport>()
    .ok()?
    .child()?
    .downcast()
    .ok()
}

fn move_selection(grid: &gtk::FlowBox, key: gdk::Key) {
  let cards = || {
    (0..)
      .map_while(|index| grid.child_at_index(index))
      .filter(WidgetExt::is_visible)
  };
  let Some(current) = grid
    .selected_children()
    .into_iter()
    .find(WidgetExt::is_visible)
  else {
    if let Some(first) = cards().next() {
      grid.select_child(&first);
      first.grab_focus();
    }
    return;
  };
  let next = match key {
    gdk::Key::Left | gdk::Key::Right => {
      // Follow reading order across rows, including on a one-column grid.
      let forward = (key == gdk::Key::Right) != (grid.direction() == gtk::TextDirection::Rtl);
      if forward {
        cards().find(|card| card.index() > current.index())
      } else {
        cards()
          .take_while(|card| card.index() < current.index())
          .last()
      }
    }
    gdk::Key::Up | gdk::Key::Down => {
      let Some(origin) = current.compute_bounds(grid) else {
        return;
      };
      cards()
        .filter_map(|card| {
          let position = card.compute_bounds(grid)?;
          let horizontal = (position.x() - origin.x()).abs().round() as i32;
          let vertical = (position.y() - origin.y()).round() as i32;
          let distance = if key == gdk::Key::Up {
            -vertical
          } else {
            vertical
          };
          (distance > 0).then_some(((distance, horizontal), card))
        })
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, card)| card)
    }
    _ => None,
  };
  if let Some(card) = next {
    grid.select_child(&card);
    card.grab_focus();
  }
}

fn focus_card(page: &impl IsA<gtk::Widget>) {
  let Some(flow) = flow(page.as_ref()) else {
    return;
  };
  if let Some(card) = flow
    .selected_children()
    .into_iter()
    .find(WidgetExt::is_visible)
    .or_else(|| {
      (0..)
        .map_while(|index| flow.child_at_index(index))
        .find(WidgetExt::is_visible)
    })
  {
    flow.select_child(&card);
    card.grab_focus();
  } else {
    flow.grab_focus();
  }
}

fn page(cards: Vec<Card>, selected: usize, themes: bool, i18n: &I18n, action: Action) -> gtk::Box {
  let panel = gtk::Box::new(gtk::Orientation::Vertical, 12);
  let search = gtk::SearchEntry::builder()
    .placeholder_text(i18n.tr(if themes {
      "selector.search"
    } else {
      "wallpapers.search"
    }))
    .build();
  search.add_css_class("argvus-search");
  panel.append(&search);
  let empty = gtk::Label::new(Some(&i18n.tr(if themes {
    "selector.empty"
  } else {
    "wallpapers.empty"
  })));
  panel.append(&empty);
  let flow = gtk::FlowBox::builder()
    .selection_mode(gtk::SelectionMode::Single)
    .column_spacing(12)
    .row_spacing(12)
    .max_children_per_line(3)
    .activate_on_single_click(true)
    .homogeneous(true)
    .valign(gtk::Align::Start)
    .build();
  flow.add_css_class("wallpaper-grid");
  let viewport = gtk::Viewport::builder().child(&flow).build();
  viewport.set_scroll_to_focus(true);
  let scroll = gtk::ScrolledWindow::builder()
    .vexpand(true)
    .hscrollbar_policy(gtk::PolicyType::Never)
    .child(&viewport)
    .build();
  panel.append(&scroll);
  let enter = i18n.tr(if themes {
    "accent.select"
  } else {
    "selector.apply"
  });
  let escape = i18n.tr(if themes {
    "selector.close"
  } else {
    "wallpapers.back"
  });
  picker::footer(
    &panel,
    &[
      ("← ↑ ↓ →", ""),
      ("/", &i18n.tr("picker.search")),
      ("Enter", &enter),
      ("Esc", &escape),
    ],
  );
  let labels: Vec<_> = cards.iter().map(|card| card.label.to_lowercase()).collect();
  let count = cards.len();
  for (index, card) in cards.into_iter().enumerate() {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let picture = gtk::Picture::builder()
      .width_request(240)
      .height_request(135)
      .content_fit(gtk::ContentFit::Cover)
      .build();
    if let Some(path) = card.image {
      let loaded = std::cell::Cell::new(false);
      let lifetime = std::sync::Arc::new(());
      picture.connect_map(move |picture| {
        if loaded.replace(true) {
          return;
        }
        let path = path.clone();
        let lifetime = std::sync::Arc::downgrade(&lifetime);
        let picture = picture.downgrade();
        glib::MainContext::default().spawn_local(async move {
          if let Ok(Some(bytes)) = gio::spawn_blocking(move || {
            preview::wallpaper_png_if(&path, || lifetime.strong_count() > 0)
          })
          .await
            && let Some(picture) = picture.upgrade()
            && let Ok(texture) = gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes))
          {
            picture.set_paintable(Some(&texture));
          }
        });
      });
      content.append(&picture);
    } else if themes && index == 0 {
      let icon = gtk::Image::from_icon_name("list-add-symbolic");
      icon.set_size_request(240, 135);
      content.append(&icon);
    } else {
      content.append(&picture);
    }
    let label = gtk::Label::new(Some(&card.label));
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    content.append(&label);
    if !card.detail.is_empty() {
      content.append(&gtk::Label::new(Some(&card.detail)));
    }
    let child = gtk::FlowBoxChild::builder()
      .focusable(true)
      .child(&content)
      .build();
    flow.insert(&child, -1);
  }
  if let Some(card) = flow.child_at_index(selected as i32) {
    flow.select_child(&card);
  }
  empty.set_visible(count <= usize::from(themes));
  let filtered = flow.clone();
  search.connect_changed(move |search| {
    let query = search.text().trim().to_lowercase();
    let mut first = None;
    let mut matches = 0;
    for (index, label) in labels.iter().enumerate() {
      if let Some(card) = filtered.child_at_index(index as i32) {
        let choose = themes && index == 0;
        let matched = label.contains(&query);
        matches += usize::from(matched && !choose);
        card.set_visible(matched || choose);
        if card.is_visible() && first.is_none() {
          first = Some(card);
        }
      }
    }
    empty.set_visible(matches == 0);
    if !filtered
      .selected_children()
      .iter()
      .any(WidgetExt::is_visible)
      && let Some(first) = first
    {
      filtered.select_child(&first);
    }
  });
  let activate = action.clone();
  flow.connect_child_activated(move |_, card| activate(card.index() as usize));
  search.connect_activate(move |_| {
    if let Some(card) = flow
      .selected_children()
      .first()
      .filter(|card| card.is_visible())
    {
      action(card.index() as usize);
    }
  });
  panel
}

fn apply(window: &gtk::Window, status: &gtk::Label, i18n: &Rc<I18n>, path: Option<PathBuf>) {
  let choosing = path.is_none();
  window.set_sensitive(false);
  if choosing {
    window.set_visible(false);
  }
  let window = window.clone();
  let status = status.clone();
  let i18n = i18n.clone();
  glib::MainContext::default().spawn_local(async move {
    let result = gio::spawn_blocking(move || {
      let path = match path {
        Some(path) => Some(path),
        None => argvus_control_center_core::picker::pick_file(
          "argvus-wallpaper-picker",
          "wallpaper-selection",
        )
        .map_err(|error| ("wallpapers.open_error", error))?,
      };
      let Some(path) = path else { return Ok(false) };
      if preview::wallpaper_png(&path).is_none() {
        return Err(("wallpapers.invalid", path.display().to_string()));
      }
      argvus_control_center_appearance::persist_wallpaper_canonical(&path)
        .map_err(|error| ("wallpapers.apply_error", error))?;
      verify_wallpaper(&path).map_err(|error| ("wallpapers.apply_error", error))?;
      Ok(true)
    })
    .await;
    if matches!(result, Ok(Ok(true))) {
      window.close();
      return;
    }
    window.set_sensitive(true);
    if choosing {
      window.present();
    }
    match result {
      Ok(Err((key, error))) => {
        eprintln!("argvus-wallpapers: {error}");
        status.set_text(&i18n.tr(key));
      }
      Err(_) => status.set_text(&i18n.tr("wallpapers.apply_error")),
      _ => {}
    }
  });
}

fn verify_wallpaper(path: &Path) -> Result<(), String> {
  let confirmed = std::process::Command::new("hyprctl")
    .args(["hyprpaper", "listactive"])
    .output()
    .is_ok_and(|output| {
      output.status.success() && active_on_monitor(&String::from_utf8_lossy(&output.stdout), path)
    });
  if confirmed || active_in_swaybg(path) {
    Ok(())
  } else {
    Err(format!(
      "The wallpaper backend did not confirm {}",
      path.display()
    ))
  }
}

fn active_in_swaybg(path: &Path) -> bool {
  use std::os::unix::ffi::OsStrExt;

  let arguments = std::process::Command::new("systemctl")
    .args([
      "--user",
      "show",
      "argvus-wallpaper.service",
      "--property=MainPID",
      "--value",
    ])
    .output()
    .ok()
    .filter(|output| output.status.success())
    .and_then(|output| String::from_utf8(output.stdout).ok())
    .and_then(|pid| pid.trim().parse::<u32>().ok())
    .filter(|pid| *pid != 0)
    .and_then(|pid| std::fs::read(format!("/proc/{pid}/cmdline")).ok());
  let Some(arguments) = arguments else {
    return false;
  };
  let mut arguments = arguments.split(|byte| *byte == 0);
  if !arguments.next().is_some_and(|binary| {
    Path::new(std::ffi::OsStr::from_bytes(binary)).file_name() == Some("swaybg".as_ref())
  }) {
    return false;
  }
  let current = arguments.skip_while(|argument| *argument != b"-i").nth(1);
  current.is_some_and(|current| same_file(Path::new(std::ffi::OsStr::from_bytes(current)), path))
}

fn active_on_monitor(output: &str, path: &Path) -> bool {
  output.lines().any(|line| {
    line
      .split_once(": ")
      .or_else(|| line.split_once(" = "))
      .is_some_and(|(_, current)| Path::new(current) == path || same_file(Path::new(current), path))
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn verifies_active_wallpaper_with_unicode_and_spaces() {
    let path = Path::new("/images/Verão azul.png");
    assert!(active_on_monitor(
      "DP-1: /images/Verão azul.png
",
      path
    ));
    assert!(!active_on_monitor(
      "DP-1: /images/Verão azul.png.old
",
      path
    ));
    assert!(!active_on_monitor(
      "error: unable to connect
",
      path
    ));
  }
}
