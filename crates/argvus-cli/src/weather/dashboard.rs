use super::*;
use argvus_tui::{
  picker as tui_picker,
  terminal::{TerminalGuard, install_panic_hook},
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::text::Line;
use std::{sync::mpsc, thread, time::Instant};

const TABS: [&str; 3] = ["weather.current", "weather.hourly", "weather.forecast"];

fn label(lang: Lang, key: &str) -> String {
  lang.tr(key)
}

fn value(data: &Value, suffix: &str) -> String {
  match data {
    Value::String(value) if !value.is_empty() => format!("{value}{suffix}"),
    Value::Number(value) => format!("{value}{suffix}"),
    _ => "—".into(),
  }
}

fn temperature(data: &Value, fahrenheit: bool) -> String {
  let number = data.as_f64().or_else(|| data.as_str()?.parse::<f64>().ok());
  number.filter(|number| number.is_finite()).map_or_else(
    || "—".into(),
    |number| {
      if fahrenheit {
        format!("{:.0}°F", number * 1.8 + 32.0)
      } else {
        format!("{number:.0}°C")
      }
    },
  )
}

fn hours(value: &Value) -> String {
  value.as_str().map_or_else(
    || "—".into(),
    |time| time.split_once('T').map_or(time, |(_, time)| time).into(),
  )
}

fn place_name(files: &Files, forecast: &Value) -> String {
  fs::read_to_string(&files.location)
    .ok()
    .and_then(|text| {
      text
        .lines()
        .nth(1)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
    })
    .unwrap_or_else(|| {
      let area = &forecast["nearest_area"][0];
      [&area["areaName"][0]["value"], &area["country"][0]["value"]]
        .into_iter()
        .filter_map(Value::as_str)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
    })
}

fn rows(
  data: &Value,
  tab: usize,
  lang: Lang,
  fahrenheit: bool,
) -> Vec<(&'static str, &'static str, String)> {
  let temp = |value| temperature(value, fahrenheit);
  let current = &data["current_condition"][0];
  let today = &data["forecast"][0];
  let condition = |entry: &Value| {
    let (key, icon, glyph) = forecast::condition(entry["weatherCode"].as_i64().unwrap_or(-1));
    (
      icon,
      glyph,
      label(lang, &format!("weather.condition.{key}")),
    )
  };
  if tab == 0 {
    let (icon, glyph, description) = condition(current);
    let mut rows = vec![(
      icon,
      glyph,
      format!("{} · {description}", temp(&current["temp_C"])),
    )];
    for (key, detail) in [
      ("weather.feels_like", temp(&current["FeelsLikeC"])),
      ("weather.humidity", value(&current["humidity"], "%")),
      ("weather.wind", value(&current["windspeedKmph"], " km/h")),
      (
        "weather.range",
        format!("{} / {}", temp(&today["minC"]), temp(&today["maxC"])),
      ),
      ("weather.sunrise", hours(&today["sunrise"])),
      ("weather.sunset", hours(&today["sunset"])),
    ] {
      rows.push(("", "", format!("{} · {detail}", label(lang, key))));
    }
    return rows;
  }
  let entries = &data[if tab == 1 { "hourly" } else { "forecast" }];
  entries
    .as_array()
    .into_iter()
    .flatten()
    .map(|entry| {
      let (icon, glyph, description) = condition(entry);
      let (date, temps) = if tab == 1 {
        (hours(&entry["time"]), temp(&entry["temp_C"]))
      } else {
        (
          value(&entry["date"], ""),
          format!("{} / {}", temp(&entry["minC"]), temp(&entry["maxC"])),
        )
      };
      (
        icon,
        glyph,
        format!(
          "{date} · {description} · {temps} · {} {}",
          label(lang, "weather.precipitation"),
          value(&entry["rain"], "%")
        ),
      )
    })
    .collect()
}

fn fahrenheit(files: &Files) -> bool {
  fs::read_to_string(&files.temperature_unit).is_ok_and(|unit| unit.trim() == "fahrenheit")
}

fn start(
  location: String,
  locale: String,
  force: bool,
) -> mpsc::Receiver<(String, Result<Value, String>)> {
  let (tx, rx) = mpsc::channel();
  thread::spawn(move || {
    let result = forecast::get(&location, &locale, force);
    let _ = tx.send((location, result));
  });
  rx
}

struct Dashboard {
  files: Files,
  locale: String,
  lang: Lang,
  location: String,
  data: Option<Value>,
  job: Option<mpsc::Receiver<(String, Result<Value, String>)>>,
  error: bool,
  last_request: Instant,
}

impl Dashboard {
  fn new(files: Files, locale: &str, lang: Lang) -> Self {
    let mut app = Self {
      files,
      locale: locale.into(),
      lang,
      location: String::new(),
      data: None,
      job: None,
      error: false,
      last_request: Instant::now(),
    };
    app.refresh(false);
    app
  }

  fn refresh(&mut self, force: bool) {
    let Ok(location) = self.files.current() else {
      self.error = true;
      return;
    };
    if self.location != location {
      self.data = None;
    } else if self.job.is_some() {
      return;
    }
    self.location = location.clone();
    self.job = Some(start(location, self.locale.clone(), force));
    self.last_request = Instant::now();
    self.error = false;
  }

  fn poll(&mut self) -> bool {
    if self
      .files
      .current()
      .is_ok_and(|location| location != self.location)
      || self.last_request.elapsed() >= Duration::from_secs(900)
    {
      self.refresh(false);
      return true;
    }
    let Some(job) = &self.job else { return false };
    match job.try_recv() {
      Ok((location, result)) => {
        self.job = None;
        if location == self.location {
          match result {
            Ok(data) => self.data = Some(data),
            Err(error) => {
              eprintln!("argvus weather: {error}");
              self.data = None;
              self.error = true;
            }
          }
        }
        true
      }
      Err(mpsc::TryRecvError::Empty) => false,
      Err(mpsc::TryRecvError::Disconnected) => {
        self.job = None;
        self.data = None;
        self.error = true;
        true
      }
    }
  }

  fn status(&self) -> String {
    if self.job.is_some() {
      return label(self.lang, "weather.loading");
    }
    let Some(data) = &self.data else {
      return label(self.lang, "weather.error");
    };
    let updated = data["updated"]
      .as_i64()
      .and_then(chrono::DateTime::from_timestamp_secs)
      .map_or_else(
        || "—".into(),
        |time| {
          time
            .with_timezone(&chrono::Local)
            .format("%x %H:%M")
            .to_string()
        },
      );
    let partial = data["forecast"]
      .as_array()
      .is_none_or(|days| days.len() < 7)
      || data["hourly"]
        .as_array()
        .is_none_or(|hours| hours.len() < 24);
    format!(
      "{} · {}{}{}",
      value(&data["source"], ""),
      updated,
      if self.error || data["stale"] == true {
        format!(" · {}", label(self.lang, "weather.stale"))
      } else {
        String::new()
      },
      if partial {
        format!(" · {}", label(self.lang, "weather.partial"))
      } else {
        String::new()
      }
    )
  }
}

mod gtk_dashboard;
pub(super) use gtk_dashboard::open as gtk;

enum SearchJob {
  Cities(Result<Vec<Place>, String>),
  Detect(Result<String, String>),
}

#[derive(Default)]
struct Locations {
  query: String,
  results: Vec<Place>,
  job: Option<mpsc::Receiver<SearchJob>>,
  selected: usize,
  search: bool,
  message: &'static str,
  confirm_clear: bool,
}

pub(super) fn tui(files: Files, locale: &str, lang: Lang) -> io::Result<()> {
  let mut app = Dashboard::new(files, locale, lang);
  let mut locations = None::<Locations>;
  let mut tab = 0;
  let mut index = 0;
  let mut theme = argvus_theme::LiveTheme::default();
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  let controls = Lang::for_domain(locale, "control-center");
  let hints = Lang::for_domain(locale, "clipboard");
  let settings = Lang::for_domain(locale, "weather-picker");
  loop {
    theme.refresh();
    app.poll();
    if let Some(page) = &mut locations
      && let Some(job) = &page.job
      && let Ok(result) = job.try_recv()
    {
      page.job = None;
      match result {
        SearchJob::Cities(Ok(cities)) => {
          page.results = cities;
          page.selected = 0;
          page.message = if page.results.is_empty() {
            "no_results"
          } else {
            ""
          };
        }
        SearchJob::Detect(Ok(name)) => {
          app.files.save("", None)?;
          report(lang, "", Some(&name));
          app.refresh(true);
          locations = None;
        }
        _ => page.message = "request_error",
      }
    }
    terminal.terminal_mut().draw(|frame| {
      let Some(view) = tui_picker::layout(
        frame,
        &theme,
        &lang.tr("weather.notification.title"),
        2,
        &controls.tr("control_center.terminal_window_is_too_small"),
      ) else {
        return;
      };
      let (heading, entries, selected, status, footer) = if let Some(page) = &locations {
        let mut lines = vec![format!("/ {}", page.query)];
        lines.extend(page.results.iter().map(|place| place.name.clone()));
        let status = if page.confirm_clear {
          label(settings, "confirm")
        } else if page.job.is_some() {
          label(lang, "weather.loading")
        } else if page.message == "request_error" {
          label(lang, "weather.error")
        } else if page.message.is_empty() {
          String::new()
        } else {
          label(settings, page.message)
        };
        (
          label(settings, "locations"),
          lines,
          page.selected,
          status,
          label(lang, "weather.location_keys"),
        )
      } else {
        let mut lines = app.data.as_ref().map_or_else(Vec::new, |data| {
          rows(data, tab, lang, fahrenheit(&app.files))
            .into_iter()
            .map(|(_, glyph, text)| format!("{glyph} {text}"))
            .collect()
        });
        if lines.is_empty() && app.data.is_some() {
          lines.push(label(lang, "weather.error"));
        }
        (
          label(lang, TABS[tab]),
          lines,
          index,
          app.status(),
          label(lang, "weather.keys"),
        )
      };
      frame.render_widget(
        ratatui::widgets::Paragraph::new(heading).style(tui_picker::accent(&theme)),
        view.controls,
      );
      tui_picker::results(
        frame,
        view.results,
        &theme,
        entries.into_iter().map(Line::from),
        Some(selected),
      );
      let description = if locations.is_none() {
        app.data.as_ref().map_or(status.clone(), |data| {
          format!("{}\n{status}", place_name(&app.files, data))
        })
      } else {
        status
      };
      frame.render_widget(
        ratatui::widgets::Paragraph::new(description).wrap(ratatui::widgets::Wrap { trim: true }),
        view.preview,
      );
      frame.render_widget(
        ratatui::widgets::Paragraph::new(format!("{footer} · Esc {}", hints.tr("close")))
          .wrap(ratatui::widgets::Wrap { trim: true }),
        view.footer,
      );
    })?;
    if !event::poll(Duration::from_millis(200))? {
      continue;
    }
    let Event::Key(key) = event::read()? else {
      continue;
    };
    if key.kind == KeyEventKind::Release {
      continue;
    }
    if let Some(page) = &mut locations {
      if page.confirm_clear {
        match key.code {
          KeyCode::Enter => {
            write_atomic(&app.files.recent, b"[]")?;
            page.results.clear();
            page.selected = 0;
            page.confirm_clear = false;
          }
          KeyCode::Esc => page.confirm_clear = false,
          _ => {}
        }
        continue;
      }
      match key.code {
        KeyCode::Esc if page.search => {
          page.search = false;
          page.job = None;
        }
        KeyCode::Esc => locations = None,
        KeyCode::Char('/') if !page.search => {
          page.search = true;
          page.selected = 0;
        }
        KeyCode::Char(c) if page.search && page.query.chars().count() < 120 => page.query.push(c),
        KeyCode::Backspace if page.search => {
          page.query.pop();
        }
        KeyCode::Enter if page.search && !page.query.trim().is_empty() => {
          let query = page.query.trim().to_owned();
          let language = locale.split(['-', '_']).next().unwrap_or("en").to_owned();
          let (tx, rx) = mpsc::channel();
          thread::spawn(move || {
            let _ = tx.send(SearchJob::Cities(search(&query, &language)));
          });
          page.job = Some(rx);
          page.search = false;
        }
        KeyCode::Char('a' | 'A') if !page.search => {
          let (tx, rx) = mpsc::channel();
          thread::spawn(move || {
            let _ = tx.send(SearchJob::Detect(detect()));
          });
          page.job = Some(rx);
        }
        KeyCode::Delete if !page.search => page.confirm_clear = true,
        KeyCode::Char('u' | 'U') if !page.search => {
          let value = if fahrenheit(&app.files) {
            "celsius"
          } else {
            "fahrenheit"
          };
          write_atomic(&app.files.temperature_unit, value.as_bytes())?;
          page.message = "temperature_unit";
        }
        KeyCode::Up => page.selected = page.selected.saturating_sub(1),
        KeyCode::Down => page.selected = (page.selected + 1).min(page.results.len()),
        KeyCode::Enter if !page.search && page.job.is_none() => {
          if let Some(place) = page
            .selected
            .checked_sub(1)
            .and_then(|i| page.results.get(i))
            .cloned()
          {
            app.files.save(&place.location, Some(&place.name))?;
            app.files.remember(place)?;
            app.refresh(false);
            locations = None;
          } else {
            page.search = true;
          }
        }
        _ => {}
      }
      continue;
    }
    match key.code {
      KeyCode::Esc => return Ok(()),
      KeyCode::Tab | KeyCode::Right => {
        tab = (tab + 1) % TABS.len();
        index = 0;
      }
      KeyCode::BackTab | KeyCode::Left => {
        tab = (tab + TABS.len() - 1) % TABS.len();
        index = 0;
      }
      KeyCode::Up => index = index.saturating_sub(1),
      KeyCode::Down => {
        let len = app
          .data
          .as_ref()
          .map_or(0, |data| rows(data, tab, lang, false).len());
        index = (index + 1).min(len.saturating_sub(1));
      }
      KeyCode::Char('r' | 'R') => app.refresh(true),
      KeyCode::Char('l' | 'L') => {
        locations = Some(Locations {
          results: app.files.recent()?,
          ..Locations::default()
        })
      }
      _ => {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn converts_temperatures_and_keeps_missing_values_distinct() {
    assert_eq!(temperature(&serde_json::json!(20), true), "68°F");
    assert_eq!(temperature(&serde_json::json!("0"), false), "0°C");
    assert_eq!(temperature(&Value::Null, false), "—");
  }
}
