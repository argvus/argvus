//! GTK forecast board. The TUI shares the forecast state and formatting only.
use super::*;
use gtk::cairo::Context;
use std::f64::consts::{PI, TAU};

const HOUR_WIDTH: i32 = 84;
const DAY_WIDTH: i32 = 116;

fn text(value: &str, class: &str) -> gtk::Label {
  let text = gtk::Label::new(Some(value));
  text.add_css_class(class);
  text
}

fn condition_text(lang: Lang, code: i64) -> String {
  label(
    lang,
    &format!("weather.condition.{}", forecast::condition(code).0),
  )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sky {
  Sun,
  Moon,
  Partly,
  PartlyNight,
  Cloud,
  Fog,
  Rain,
  Snow,
  Storm,
  Unknown,
}

fn sky(value: &Value) -> Sky {
  let night = value["is_day"].as_i64() == Some(0);
  match value["weatherCode"].as_i64() {
    Some(0) if night => Sky::Moon,
    Some(0) => Sky::Sun,
    Some(1 | 2) if night => Sky::PartlyNight,
    Some(1 | 2) => Sky::Partly,
    Some(3) => Sky::Cloud,
    Some(45 | 48) => Sky::Fog,
    Some(51..=67 | 80..=82) => Sky::Rain,
    Some(71..=77 | 85 | 86) => Sky::Snow,
    Some(95..=99) => Sky::Storm,
    _ => Sky::Unknown,
  }
}

fn circle(cr: &Context, x: f64, y: f64, radius: f64) {
  cr.new_sub_path();
  cr.arc(x, y, radius, 0.0, TAU);
}

fn paint_icon(cr: &Context, sky: Sky, light: bool) -> Result<(), gtk::cairo::Error> {
  if matches!(sky, Sky::Sun | Sky::Partly | Sky::Moon | Sky::PartlyNight) {
    let moon = matches!(sky, Sky::Moon | Sky::PartlyNight);
    cr.set_source_rgb(
      if light { 0.86 } else { 1.0 },
      if light { 0.56 } else { 0.78 },
      0.06,
    );
    let x = if matches!(sky, Sky::Partly | Sky::PartlyNight) {
      24.0
    } else {
      32.0
    };
    if moon {
      // Clip the cutout to the main disc so it forms a crescent.
      cr.save()?;
      circle(cr, x, 29.0, 19.0);
      cr.clip();
      circle(cr, x, 29.0, 19.0);
      circle(cr, x + 9.0, 22.0, 17.0);
      cr.set_fill_rule(gtk::cairo::FillRule::EvenOdd);
      cr.fill()?;
      cr.restore()?;
    } else {
      circle(cr, x, 29.0, 13.0);
      cr.fill()?;
      cr.set_line_width(3.5);
      cr.set_line_cap(gtk::cairo::LineCap::Round);
      for ray in 0..8 {
        let angle = f64::from(ray) * TAU / 8.0;
        let (sin, cos) = angle.sin_cos();
        cr.move_to(x + 18.0 * cos, 29.0 + 18.0 * sin);
        cr.line_to(x + 23.0 * cos, 29.0 + 23.0 * sin);
      }
      cr.stroke()?;
    }
    cr.fill()?;
  }
  if matches!(
    sky,
    Sky::Partly | Sky::PartlyNight | Sky::Cloud | Sky::Fog | Sky::Rain | Sky::Snow | Sky::Storm
  ) {
    let shift = if matches!(sky, Sky::Partly | Sky::PartlyNight) {
      11.0
    } else {
      0.0
    };
    let shade = if light { 0.45 } else { 0.8 };
    cr.set_source_rgb(shade, shade + 0.03, shade + 0.07);
    for (x, y, radius) in [(19.0, 34.0, 9.0), (29.0, 25.0, 12.0), (42.0, 32.0, 10.0)] {
      circle(cr, x + shift, y, radius);
      cr.fill()?;
    }
    cr.rectangle(18.0 + shift, 33.0, 25.0, 10.0);
    cr.fill()?;
  }
  cr.set_line_width(2.5);
  cr.set_line_cap(gtk::cairo::LineCap::Round);
  match sky {
    Sky::Rain => {
      cr.set_source_rgb(0.12, if light { 0.35 } else { 0.57 }, 0.94);
      for x in [22.0, 32.0, 42.0] {
        cr.move_to(x, 47.0);
        cr.line_to(x - 4.0, 57.0);
      }
      cr.stroke()?;
    }
    Sky::Snow | Sky::Fog | Sky::Unknown => {
      let shade = if light { 0.30 } else { 0.84 };
      cr.set_source_rgb(shade, shade + 0.03, shade + 0.08);
      if sky == Sky::Snow {
        for x in [20.0, 32.0, 44.0] {
          circle(cr, x, 52.0, 2.7);
        }
        cr.fill()?;
      } else if sky == Sky::Fog {
        for y in [48.0, 54.0] {
          cr.move_to(16.0, y);
          cr.line_to(48.0, y);
        }
        cr.stroke()?;
      } else {
        cr.arc(32.0, 26.0, 10.0, PI, TAU + 0.8);
        cr.line_to(32.0, 40.0);
        cr.stroke()?;
        circle(cr, 32.0, 47.0, 2.2);
        cr.fill()?;
      }
    }
    Sky::Storm => {
      cr.set_source_rgb(if light { 0.74 } else { 1.0 }, 0.62, 0.05);
      cr.move_to(34.0, 36.0);
      cr.line_to(24.0, 49.0);
      cr.line_to(32.0, 49.0);
      cr.line_to(29.0, 60.0);
      cr.line_to(42.0, 45.0);
      cr.line_to(33.0, 45.0);
      cr.close_path();
      cr.fill()?;
    }
    _ => {}
  }
  Ok(())
}

#[allow(deprecated)]
fn high_contrast(area: &gtk::DrawingArea) -> bool {
  area
    .style_context()
    .lookup_color("argvus_high_contrast_accent")
    .is_some()
}

fn icon(size: i32, light: bool, weather: &Value, lang: Lang) -> gtk::DrawingArea {
  let area = gtk::DrawingArea::new();
  area.set_content_width(size);
  area.set_content_height(size);
  area.set_halign(gtk::Align::Center);
  area.set_tooltip_text(Some(&condition_text(
    lang,
    weather["weatherCode"].as_i64().unwrap_or(-1),
  )));
  area.update_property(&[gtk::accessible::Property::Label(&condition_text(
    lang,
    weather["weatherCode"].as_i64().unwrap_or(-1),
  ))]);
  let sky = sky(weather);
  area.set_draw_func(move |area, cr, width, height| {
    let scale = f64::from(width.min(height)) / 64.0;
    cr.translate((f64::from(width) - 64.0 * scale) / 2.0, 0.0);
    cr.scale(scale, scale);
    let _ = paint_icon(cr, sky, light && !high_contrast(area));
  });
  area
}

fn scale_points(values: &[Option<f64>]) -> Vec<Option<f64>> {
  let (low, high) = values
    .iter()
    .flatten()
    .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
      (low.min(*value), high.max(*value))
    });
  values
    .iter()
    .map(|value| {
      value.map(|value| {
        if high - low < 0.01 {
          0.5
        } else {
          (value - low) / (high - low)
        }
      })
    })
    .collect()
}

fn number(value: &Value) -> Option<f64> {
  value
    .as_f64()
    .or_else(|| value.as_str()?.parse().ok())
    .filter(|value: &f64| value.is_finite())
}

fn curve(entries: &[&Value], light: bool) -> gtk::DrawingArea {
  let points = scale_points(
    &entries
      .iter()
      .map(|value| number(&value["temp_C"]))
      .collect::<Vec<_>>(),
  );
  let area = gtk::DrawingArea::new();
  area.set_content_height(98);
  area.set_can_target(false);
  area.set_draw_func(move |area, cr, width, height| {
    let step = f64::from(width) / points.len().max(1) as f64;
    let bottom = f64::from(height);
    let (red, green) = if high_contrast(area) {
      (1.0, 0.875)
    } else if light {
      (0.68, 0.43)
    } else {
      (1.0, 0.75)
    };
    let mut index = 0;
    while index < points.len() {
      let Some(point) = points[index] else {
        index += 1;
        continue;
      };
      let start = index;
      let x = |index: usize| (index as f64 + 0.5) * step;
      let y = |value: f64| bottom * (0.82 - value * 0.64);
      cr.move_to(x(index), y(point));
      let mut previous = point;
      index += 1;
      while let Some(Some(point)) = points.get(index) {
        let middle = x(index) - step / 2.0;
        cr.curve_to(middle, y(previous), middle, y(*point), x(index), y(*point));
        previous = *point;
        index += 1;
      }
      if index == start + 1 {
        cr.new_path();
        circle(cr, x(start), y(previous), 2.2);
        cr.set_source_rgb(red, green, 0.04);
        let _ = cr.fill();
        continue;
      }
      cr.set_line_width(2.0);
      cr.set_source_rgb(red, green, 0.04);
      let _ = cr.stroke_preserve();
      cr.line_to(x(index - 1), bottom);
      cr.line_to(x(start), bottom);
      cr.close_path();
      cr.set_source_rgba(red, green, 0.08, 0.23);
      let _ = cr.fill();
    }
  });
  area
}

fn strip() -> (gtk::ScrolledWindow, gtk::Box) {
  let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
  let scroller = gtk::ScrolledWindow::builder()
    .hscrollbar_policy(gtk::PolicyType::Automatic)
    .vscrollbar_policy(gtk::PolicyType::Never)
    .min_content_height(245)
    .vexpand(true)
    .child(&content)
    .build();
  scroller.set_focusable(true);
  let keys = gtk::EventControllerKey::new();
  let adjustment = scroller.hadjustment();
  keys.connect_key_pressed(move |_, key, _, _| {
    let direction = match key {
      gdk::Key::Left => -1.0,
      gdk::Key::Right => 1.0,
      _ => return glib::Propagation::Proceed,
    };
    adjustment.set_value(adjustment.value() + direction * f64::from(HOUR_WIDTH));
    glib::Propagation::Stop
  });
  scroller.add_controller(keys);
  let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
  let adjustment = scroller.hadjustment();
  wheel.connect_scroll(move |_, _, dy| {
    adjustment.set_value(adjustment.value() + dy * 64.0);
    glib::Propagation::Stop
  });
  scroller.add_controller(wheel);
  (scroller, content)
}

fn card(width: i32) -> gtk::Box {
  let card = gtk::Box::new(gtk::Orientation::Vertical, 9);
  card.add_css_class("forecast-card");
  card.set_size_request(width, -1);
  card.set_hexpand(true);
  card
}

fn hourly(data: &Value, lang: Lang, fahrenheit: bool, light: bool) -> gtk::Box {
  let entries: Vec<_> = std::iter::once(&data["current_condition"][0])
    .chain(data["hourly"].as_array().into_iter().flatten())
    .take(25)
    .collect();
  let board = gtk::Box::new(gtk::Orientation::Vertical, 0);
  board.add_css_class("forecast-strip");
  let top = gtk::Box::new(gtk::Orientation::Horizontal, 0);
  let bottom = gtk::Box::new(gtk::Orientation::Horizontal, 0);
  top.set_homogeneous(true);
  bottom.set_homogeneous(true);
  for (i, entry) in entries.iter().enumerate() {
    let upper = card(HOUR_WIDTH);
    let time = if i == 0 {
      label(lang, "weather.current")
    } else {
      hours(&entry["time"])
    };
    upper.append(&text(&time, "hour"));
    upper.append(&icon(44, light, entry, lang));
    top.append(&upper);
    let lower = card(HOUR_WIDTH);
    lower.append(&text(&temperature(&entry["temp_C"], fahrenheit), "high"));
    lower.append(&text(&value(&entry["rain"], "%"), "detail"));
    bottom.append(&lower);
  }
  board.append(&top);
  let graph = curve(&entries, light);
  graph.set_direction(gtk::TextDirection::Ltr);
  top.set_direction(gtk::TextDirection::Ltr);
  bottom.set_direction(gtk::TextDirection::Ltr);
  board.append(&graph);
  board.append(&bottom);
  if entries.len() == 1 {
    board.append(&text(&label(lang, "weather.partial"), "detail"));
  }
  board
}

fn daily(data: &Value, lang: Lang, fahrenheit: bool, light: bool) -> gtk::Box {
  let board = gtk::Box::new(gtk::Orientation::Horizontal, 0);
  board.set_homogeneous(true);
  board.add_css_class("forecast-strip");
  for entry in data["forecast"].as_array().into_iter().flatten().take(7) {
    let tile = card(DAY_WIDTH);
    let date = entry["date"].as_str().unwrap_or_default();
    let date_label = date_label(date, lang);
    let date = text(&date_label, "day");
    date.set_justify(gtk::Justification::Center);
    date.set_ellipsize(gtk::pango::EllipsizeMode::End);
    date.set_width_chars(1);
    tile.append(&date);
    tile.append(&icon(52, light, entry, lang));
    tile.append(&text(&temperature(&entry["maxC"], fahrenheit), "high"));
    tile.append(&text(&temperature(&entry["minC"], fahrenheit), "low"));
    tile.set_tooltip_text(Some(&condition_text(
      lang,
      entry["weatherCode"].as_i64().unwrap_or(-1),
    )));
    tile.set_focusable(true);
    let details = [
      ("weather.precipitation", value(&entry["rain"], "%")),
      ("weather.sunrise", hours(&entry["sunrise"])),
      ("weather.sunset", hours(&entry["sunset"])),
    ];
    for (key, detail) in details {
      let line = text(&format!("{} {detail}", label(lang, key)), "detail");
      line.set_wrap(true);
      line.set_width_chars(1);
      tile.append(&line);
    }
    board.append(&tile);
  }
  if board.first_child().is_none() {
    board.append(&text(&label(lang, "weather.error"), "detail"));
  }
  board
}

fn date_label(date: &str, lang: Lang) -> String {
  use chrono::Datelike as _;
  let Ok(date_value) = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d") else {
    return date.into();
  };
  let weekday = label(
    lang,
    &format!("calendar.day.{}", date_value.weekday().number_from_sunday()),
  );
  let month = label(lang, &format!("calendar.month.{}", date_value.month()));
  format!("{weekday}\n{} {month}", date_value.day())
}

fn replace_children(parent: &gtk::Box, child: Option<&impl IsA<gtk::Widget>>) {
  while let Some(old) = parent.first_child() {
    parent.remove(&old);
  }
  if let Some(child) = child {
    parent.append(child);
  }
}

pub(in crate::weather) fn open(files: Files, locale: &str, lang: Lang) -> Result<(), Failure> {
  // The lock lives as long as the window: a second launch does not open another.
  let Some(_single) = crate::single::overlay("weather", "argvus-weather")? else {
    return Ok(());
  };
  gtk::init().map_err(|error| Failure::new(error.to_string()))?;
  gtk::Widget::set_default_direction(if lang.direction() == TextDirection::RightToLeft {
    gtk::TextDirection::Rtl
  } else {
    gtk::TextDirection::Ltr
  });
  let app = Rc::new(RefCell::new(Dashboard::new(files, locale, lang)));
  let active = argvus_theme::loader::Loader::new().active_name();
  let light = argvus_theme::Theme::load_for_theme_name(&active).is_light;
  let title = label(lang, "weather.notification.title");
  let window = picker::window("argvus-weather", &format!("ARGVUS {title}"), locale);
  let panel = gtk::Box::new(gtk::Orientation::Vertical, 14);
  panel.add_css_class("weather-dashboard");
  panel.add_css_class(if light { "light" } else { "dark" });
  panel.set_vexpand(true);
  let pages = gtk::Stack::new();
  pages.set_vexpand(true);
  pages.add_named(&panel, Some("forecast"));
  window.set_child(Some(&pages));
  let location_panel = gtk::Box::new(gtk::Orientation::Vertical, 12);
  location_panel.add_css_class("panel");
  let location_header = gtk::Box::new(gtk::Orientation::Horizontal, 12);
  let brand = text("ARGVUS", "brand");
  location_header.append(&brand);
  let heading = text(&lang.tr("weather.location.title"), "heading");
  location_header.append(&heading);
  location_panel.append(&location_header);
  pages.add_named(&location_panel, Some("location"));

  let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 16);
  let brand = text("ARGVUS", "brand");
  toolbar.append(&brand);
  let heading = text(&title, "heading");
  toolbar.append(&heading);
  let tabs = gtk::Box::new(gtk::Orientation::Horizontal, 12);
  tabs.set_hexpand(true);
  tabs.set_halign(gtk::Align::Center);
  let hourly_tab = text(&label(lang, "weather.hourly_tab"), "weather-tab");
  let daily_tab = text(&label(lang, "weather.daily_tab"), "weather-tab");
  tabs.append(&hourly_tab);
  tabs.append(&daily_tab);
  toolbar.append(&tabs);
  panel.append(&toolbar);
  let settings = Lang::for_domain(locale, "weather-picker");
  let hints = Lang::for_domain(locale, "clipboard");
  picker::footer(
    &panel,
    &[
      ("Tab", &settings.tr("tabs")),
      ("← →", &hints.tr("navigate")),
      ("R", &lang.tr("weather.refresh")),
      ("L", &lang.tr("weather.configure")),
      ("U", &settings.tr("temperature_unit")),
      ("Esc", &hints.tr("close")),
    ],
  );

  let hero = gtk::Box::new(gtk::Orientation::Horizontal, 12);
  let hero_icon = gtk::Box::new(gtk::Orientation::Vertical, 0);
  hero_icon.set_valign(gtk::Align::Center);
  hero.append(&hero_icon);
  let overview = gtk::Box::new(gtk::Orientation::Vertical, 4);
  overview.set_hexpand(true);
  hero.append(&overview);
  let city_name = text(&label(lang, "weather.configure"), "city");
  city_name.set_xalign(0.0);
  city_name.set_max_width_chars(48);
  city_name.set_ellipsize(gtk::pango::EllipsizeMode::End);
  overview.append(&city_name);
  let temperature_line = gtk::Box::new(gtk::Orientation::Horizontal, 12);
  let current = text("", "temperature");
  temperature_line.append(&current);
  let condition = text("", "detail");
  condition.set_wrap(true);
  temperature_line.append(&condition);
  overview.append(&temperature_line);
  let summary = text("", "detail");
  summary.set_xalign(0.0);
  summary.set_wrap(true);
  summary.set_width_chars(1);
  overview.append(&summary);
  panel.append(&hero);

  let stack = gtk::Stack::new();
  let (hour_scroll, hour_content) = strip();
  let (day_scroll, day_content) = strip();
  stack.add_named(&hour_scroll, Some("hourly"));
  stack.add_named(&day_scroll, Some("daily"));
  panel.append(&stack);
  hourly_tab.add_css_class("active");

  let footer = gtk::Box::new(gtk::Orientation::Horizontal, 8);
  let status = text("", "detail");
  status.set_wrap(true);
  status.set_hexpand(true);
  status.set_xalign(0.0);
  footer.append(&status);
  panel.append(&footer);
  let render = Rc::new({
    let app = Rc::clone(&app);
    move || {
      let app = app.borrow();
      status.set_label(&app.status());
      let Some(data) = &app.data else {
        replace_children(&hero_icon, None::<&gtk::DrawingArea>);
        replace_children(&hour_content, None::<&gtk::Box>);
        replace_children(&day_content, None::<&gtk::Box>);
        city_name.set_label(&label(lang, "weather.configure"));
        current.set_label("");
        condition.set_label("");
        summary.set_label("");
        return;
      };
      let entry = &data["current_condition"][0];
      let day = &data["forecast"][0];
      let fahrenheit = fahrenheit(&app.files);
      let place = place_name(&app.files, data);
      city_name.set_label(if place.is_empty() { "—" } else { &place });
      replace_children(&hero_icon, Some(&icon(84, light, entry, lang)));
      current.set_label(&temperature(&entry["temp_C"], fahrenheit));
      condition.set_label(&format!(
        "{}\n{} {}",
        condition_text(lang, entry["weatherCode"].as_i64().unwrap_or(-1)),
        label(lang, "weather.feels_like"),
        temperature(&entry["FeelsLikeC"], fahrenheit)
      ));
      summary.set_label(
        &[
          ("weather.humidity", value(&entry["humidity"], "%")),
          ("weather.wind", value(&entry["windspeedKmph"], " km/h")),
          ("weather.sunrise", hours(&day["sunrise"])),
          ("weather.sunset", hours(&day["sunset"])),
        ]
        .into_iter()
        .map(|(key, value)| format!("{} {value}", label(lang, key)))
        .collect::<Vec<_>>()
        .join(" · "),
      );
      replace_children(&hour_content, Some(&hourly(data, lang, fahrenheit, light)));
      replace_children(&day_content, Some(&daily(data, lang, fahrenheit, light)));
    }
  });
  render();
  let clock = glib::timeout_add_local(Duration::from_millis(250), {
    let app = Rc::clone(&app);
    let render = Rc::clone(&render);
    move || {
      if app.borrow_mut().poll() {
        render();
      }
      glib::ControlFlow::Continue
    }
  });
  let return_to_forecast: Rc<dyn Fn()> = Rc::new({
    let pages = pages.clone();
    let app = Rc::clone(&app);
    let render = Rc::clone(&render);
    move || {
      pages.set_visible_child_name("forecast");
      app.borrow_mut().refresh(false);
      render();
      pages.grab_focus();
    }
  });
  build_location(
    Files::new()?,
    locale,
    lang,
    &window,
    &location_panel,
    Some(Rc::clone(&return_to_forecast)),
    glib::MainLoop::new(None, false),
  );

  let done = glib::MainLoop::new(None, false);
  let quit = done.clone();
  window.connect_close_request(move |_| {
    quit.quit();
    glib::Propagation::Stop
  });
  let keys = gtk::EventControllerKey::new();
  keys.set_propagation_phase(gtk::PropagationPhase::Capture);
  let quit = done.clone();
  let pages_for_keys = pages.clone();
  let location_for_keys = location_panel.clone();
  let app_for_keys = Rc::clone(&app);
  let render_for_keys = Rc::clone(&render);
  let stack_for_keys = stack.clone();
  let current_tab = Rc::new(Cell::new(false));
  keys.connect_key_pressed(move |_, key, _, modifiers| {
    if pages_for_keys.visible_child_name().as_deref() == Some("location") {
      return glib::Propagation::Proceed;
    }
    if modifiers.intersects(
      gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK,
    ) {
      return glib::Propagation::Proceed;
    }
    match key {
      gdk::Key::Escape => quit.quit(),
      gdk::Key::Tab | gdk::Key::ISO_Left_Tab => {
        let daily = !current_tab.get();
        current_tab.set(daily);
        stack_for_keys.set_visible_child_name(if daily { "daily" } else { "hourly" });
        if daily {
          hourly_tab.remove_css_class("active");
          daily_tab.add_css_class("active");
        } else {
          daily_tab.remove_css_class("active");
          hourly_tab.add_css_class("active");
        }
      }
      gdk::Key::Left | gdk::Key::Right => {
        let scroll = if current_tab.get() {
          &day_scroll
        } else {
          &hour_scroll
        };
        let adjustment = scroll.hadjustment();
        let direction = if key == gdk::Key::Left { -1.0 } else { 1.0 };
        adjustment.set_value(
          adjustment.value()
            + direction
              * if current_tab.get() {
                f64::from(DAY_WIDTH)
              } else {
                f64::from(HOUR_WIDTH)
              },
        );
      }
      gdk::Key::r | gdk::Key::R => {
        app_for_keys.borrow_mut().refresh(true);
        render_for_keys();
      }
      gdk::Key::l | gdk::Key::L => {
        pages_for_keys.set_visible_child_name("location");
        location_for_keys.child_focus(gtk::DirectionType::TabForward);
      }
      gdk::Key::u | gdk::Key::U => {
        let result = {
          let app = app_for_keys.borrow();
          let value = if fahrenheit(&app.files) {
            b"celsius\n".as_slice()
          } else {
            b"fahrenheit\n".as_slice()
          };
          write_atomic(&app.files.temperature_unit, value)
        };
        match result {
          Ok(()) => render_for_keys(),
          Err(error) => eprintln!("argvus weather: {error}"),
        }
      }
      _ => return glib::Propagation::Proceed,
    }
    glib::Propagation::Stop
  });
  window.add_controller(keys);
  window.present();
  done.run();
  clock.remove();
  window.destroy();
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  #[test]
  fn weather_icons_use_daylight_only_when_provided() {
    assert_eq!(sky(&json!({"weatherCode":0,"is_day":0})), Sky::Moon);
    assert_eq!(sky(&json!({"weatherCode":0,"is_day":1})), Sky::Sun);
    assert_eq!(sky(&json!({"weatherCode":2,"is_day":0})), Sky::PartlyNight);
    assert_eq!(sky(&json!({"weatherCode":2})), Sky::Partly);
    assert_eq!(sky(&json!({"weatherCode":63,"is_day":0})), Sky::Rain);
  }

  #[test]
  fn scaling_preserves_gaps_and_constant_temperatures() {
    assert_eq!(
      scale_points(&[Some(12.0), None, Some(12.0)]),
      [Some(0.5), None, Some(0.5)]
    );
    assert_eq!(
      scale_points(&[Some(-5.0), Some(5.0)]),
      [Some(0.0), Some(1.0)]
    );
    assert_eq!(scale_points(&[None]), [None]);
  }
}
