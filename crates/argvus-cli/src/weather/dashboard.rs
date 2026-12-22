use super::*;
use std::{sync::mpsc, thread, time::Instant};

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
  degrees(data, fahrenheit).map_or_else(
    || "—".into(),
    |degrees| format!("{degrees}°{}", if fahrenheit { "F" } else { "C" }),
  )
}

/// Whole degrees in the chosen unit, as every temperature is displayed.
fn degrees(data: &Value, fahrenheit: bool) -> Option<i64> {
  let celsius = number(data)?;
  let degrees = if fahrenheit {
    celsius * 1.8 + 32.0
  } else {
    celsius
  };
  // Rounds like `{:.0}`; the cast saturates and cannot produce "-0".
  Some(degrees.round_ties_even() as i64)
}

fn number(value: &Value) -> Option<f64> {
  value
    .as_f64()
    .or_else(|| value.as_str()?.parse().ok())
    .filter(|value: &f64| value.is_finite())
}

fn condition_text(lang: Lang, code: i64) -> String {
  label(
    lang,
    &format!("weather.condition.{}", forecast::condition(code)),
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
  /// Off in the terminal interface, where the text would cover the screen.
  logs_errors: bool,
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
      logs_errors: true,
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
              if self.logs_errors {
                eprintln!("argvus weather: {error}");
              }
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
mod tui;
pub(super) use gtk_dashboard::open as gtk;
pub(super) use tui::open as tui;

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn converts_temperatures_and_keeps_missing_values_distinct() {
    assert_eq!(temperature(&serde_json::json!(20), true), "68°F");
    assert_eq!(temperature(&serde_json::json!("0"), false), "0°C");
    assert_eq!(temperature(&Value::Null, false), "—");
    assert_eq!(temperature(&serde_json::json!(-0.4), false), "0°C");
    assert_eq!(temperature(&serde_json::json!(24.6), false), "25°C");
  }
}
