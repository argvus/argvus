use super::super::{Notice, Value, tests::app};
use super::{forecast::BAR, *};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};
use serde_json::json;

const LOCALES: [&str; 18] = [
  "ar", "bn-BD", "de-DE", "en-US", "es-ES", "fr-FR", "hi-IN", "id-ID", "it-IT", "ja-JP", "ko-KR",
  "pt-BR", "pt-PT", "ru-RU", "tr-TR", "ur-PK", "vi-VN", "zh-CN",
];
/// Grid close to the one of the 1060 by 700 window.
const WINDOW: (u16, u16) = (100, 30);

fn forecast() -> Value {
  let hourly: Vec<_> = (0..24)
    .map(|index| {
      let hour = (10 + index) % 24;
      json!({
        "time": format!("2026-12-22T{hour:02}:00"), "temp_C": 24.6 + f64::from(index % 9),
        "weatherCode": 2, "rain": index * 100 / 23, "is_day": 1
      })
    })
    .collect();
  let daily: Vec<_> = (22..29)
    .map(|day| {
      json!({
        "date": format!("2026-12-{day}"), "minC": day - 1, "maxC": day + 9, "weatherCode": 95,
        "rain": if day == 24 { Value::Null } else { json!(day) },
        "sunrise": "2026-12-22T05:33", "sunset": "2026-12-22T19:01"
      })
    })
    .collect();
  json!({
    "source": "Open-Meteo", "updated": 1_797_943_815, "stale": false,
    "current_condition": [{
      "temp_C": 31.4, "FeelsLikeC": 38.7, "humidity": 67, "windspeedKmph": 5.2,
      "weatherCode": 1, "is_day": 1
    }],
    "forecast": daily, "hourly": hourly
  })
}

fn reading() -> Reading {
  Reading {
    place: "Lins, BR".into(),
    status: "Open-Meteo · 12/22/26 09:50".into(),
    fahrenheit: false,
  }
}

fn theme(name: &str) -> Theme {
  let mut theme = Theme::load_for_theme_name_and_accent(name, Some("#3070c0"));
  theme.rounded_corners = false;
  theme
}

fn render(
  theme: &Theme,
  app: &mut App,
  reading: &Reading,
  locale: &str,
  size: (u16, u16),
) -> Buffer {
  let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
  terminal
    .draw(|frame| draw(frame, theme, app, reading, Labels::new(locale)))
    .unwrap();
  terminal.backend().buffer().clone()
}

fn text(buffer: &Buffer) -> String {
  buffer
    .area
    .rows()
    .map(|row| {
      let cells = row.positions().map(|position| buffer[position].symbol());
      cells.collect::<String>() + "\n"
    })
    .collect()
}

fn app_with(tab: Tab, data: Value) -> App {
  let mut app = app();
  app.dashboard.data = Some(data);
  app.open_tab(tab);
  app
}

fn screen(tab: Tab, data: Value, size: (u16, u16)) -> String {
  let mut app = app_with(tab, data);
  text(&render(
    &theme("argvus-dark"),
    &mut app,
    &reading(),
    "en-US",
    size,
  ))
}

#[track_caller]
fn assert_shows(screen: &str, expected: &[&str]) {
  for text in expected {
    assert!(screen.contains(text), "{text:?} in\n{screen}");
  }
}

fn row_with<'a>(screen: &'a str, text: &str) -> &'a str {
  let row = screen.lines().find(|line| line.contains(text));
  row.unwrap_or_else(|| panic!("{text:?} in\n{screen}"))
}

#[test]
fn every_tab_is_visible_and_only_the_current_one_is_filled() {
  for name in ["argvus-dark", "argvus-light"] {
    let theme = theme(name);
    for tab in Tab::ALL {
      let mut app = app_with(tab, forecast());
      let buffer = render(&theme, &mut app, &reading(), "en-US", WINDOW);
      let screen = text(&buffer);
      assert_shows(
        &screen,
        &[
          " ARGVUS   Weather",
          "Lins, BR",
          "Open-Meteo · 12/22/26 09:50",
        ],
      );
      let row = screen
        .lines()
        .position(|line| line.contains("Next 24 hours"))
        .unwrap();
      let line = screen.lines().nth(row).unwrap();
      for (other, title) in [
        (Tab::Now, "Now"),
        (Tab::Hourly, "Next 24 hours"),
        (Tab::Daily, "7 days"),
      ] {
        let column = line[..line.find(title).unwrap()].chars().count();
        let cell = &buffer[(column as u16, row as u16)];
        assert_eq!(cell.bg == theme.selected_background, other == tab);
        assert_eq!(cell.fg == theme.selected_foreground, other == tab);
      }
    }
  }
}

#[test]
fn now_shows_the_conditions_and_the_details() {
  let screen = screen(Tab::Now, forecast(), WINDOW);
  let digits = digits::large("31°C").unwrap();
  assert_shows(
    &screen,
    &[
      "Current conditions",
      &digits[0],
      digits[2].trim_end(),
      "Partly cloudy",
      "Feels like 39°C",
      "Low / high 21°C / 31°C",
      "Details",
      "67%",
      "5.2 km/h",
      "05:33",
      "19:01",
      " Tab  Views",
      " Esc  Close",
    ],
  );
  assert_eq!(row_with(&screen, "Humidity").matches(BAR).count(), 23);
}

#[test]
fn hourly_lists_the_forecast_with_rain_bars() {
  let screen = screen(Tab::Hourly, forecast(), WINDOW);
  assert_shows(
    &screen,
    &[
      "Temperature trend",
      "Hourly forecast",
      "Time",
      "Conditions",
      "Temp.",
      "Precip.",
      "› 10:00",
      "Partly cloudy",
      " / 24 ",
    ],
  );
}

#[test]
fn rain_bars_follow_the_chance_of_rain() {
  let mut data = forecast();
  for (index, rain) in [json!(0), json!(1), json!(50), json!(100), Value::Null]
    .into_iter()
    .enumerate()
  {
    data["hourly"][index]["rain"] = rain;
  }
  let theme = theme("argvus-dark");
  let mut app = app_with(Tab::Hourly, data);
  // The selected row has colors of its own.
  app.table.select(Some(5));
  let buffer = render(&theme, &mut app, &reading(), "en-US", WINDOW);
  let bars = |hour: &str| {
    let screen = text(&buffer);
    let row = screen.lines().position(|line| line.contains(hour)).unwrap() as u16;
    let cells = (0..WINDOW.0).map(|column| &buffer[(column, row)]);
    let bars: Vec<_> = cells.filter(|cell| cell.symbol() == BAR).collect();
    let filled = bars.iter().filter(|cell| cell.fg == theme.accent).count();
    (filled, bars.len())
  };
  assert_eq!(bars("10:00"), (0, 18));
  assert_eq!(bars("11:00"), (1, 18));
  assert_eq!(bars("12:00"), (9, 18));
  assert_eq!(bars("13:00"), (18, 18));
  assert_eq!(bars("14:00"), (0, 0));
}

#[test]
fn hourly_scrolls_to_the_selection_and_stops_at_the_last_hour() {
  let mut app = app_with(Tab::Hourly, forecast());
  let theme = theme("argvus-dark");
  for _ in 0..40 {
    app.table.select_next();
  }
  let screen = text(&render(&theme, &mut app, &reading(), "en-US", WINDOW));
  assert_shows(&screen, &["› 09:00", "–24 / 24"]);
  assert_eq!(app.table.selected(), Some(23));
}

#[test]
fn daily_shows_every_day_and_its_range() {
  let screen = screen(Tab::Daily, forecast(), WINDOW);
  assert_shows(
    &screen,
    &[
      "Daily forecast",
      "Low",
      "High",
      "› Tue 22",
      "Mon 28",
      "Thunderstorm",
      "Temperature range",
      "▆ = 1°C",
      " 21°C – 31°C",
    ],
  );
  assert!(row_with(&screen, "Thu 24").contains("—"));
  let range = row_with(&screen, " 21°C – 31°C");
  // Eleven degrees, three filled columns each.
  assert_eq!(range.matches(chart::BLOCK).count(), 33);
}

#[test]
fn legend_keeps_the_color_of_the_range_title() {
  let theme = theme("argvus-dark");
  let mut app = app_with(Tab::Daily, forecast());
  let buffer = render(&theme, &mut app, &reading(), "en-US", WINDOW);
  let screen = text(&buffer);
  let row = screen
    .lines()
    .position(|line| line.contains("Temperature range"))
    .unwrap() as u16;
  for column in [3, 40] {
    assert_eq!(buffer[(column, row)].fg, theme.accent);
  }
}

#[test]
fn temperatures_follow_the_chosen_unit() {
  let theme = theme("argvus-dark");
  let reading = Reading {
    fahrenheit: true,
    ..reading()
  };
  let expected = [
    (Tab::Now, vec!["Feels like 102°F", "70°F / 88°F"]),
    (Tab::Hourly, vec!["76°F"]),
    (Tab::Daily, vec!["70°F", "88°F", "°F "]),
  ];
  for (tab, texts) in expected {
    let mut app = app_with(tab, forecast());
    let screen = text(&render(&theme, &mut app, &reading, "en-US", WINDOW));
    assert_shows(&screen, &texts);
    assert!(!screen.contains("°C"), "{screen}");
  }
}

#[test]
fn forecast_without_hours_or_rain_is_reported_as_partial() {
  let mut data = forecast();
  data["hourly"] = json!([]);
  data["current_condition"][0]["temp_C"] = json!("-7");
  for day in data["forecast"].as_array_mut().unwrap() {
    day["rain"] = Value::Null;
  }
  assert_shows(
    &screen(Tab::Hourly, data.clone(), WINDOW),
    &["Partial forecast"],
  );
  let digits = digits::large("-7°C").unwrap();
  assert_shows(&screen(Tab::Now, data.clone(), WINDOW), &[&digits[0]]);
  assert_shows(&screen(Tab::Daily, data, WINDOW), &["—", "Tue 22"]);
}

#[test]
fn missing_values_never_become_numbers() {
  let data = json!({"current_condition": [{}], "forecast": [{}], "hourly": [{}]});
  for tab in Tab::ALL {
    for size in [WINDOW, (28, 12)] {
      let screen = screen(tab, data.clone(), size);
      assert_shows(&screen, &["—"]);
      assert!(!screen.contains("0°C"), "{screen}");
    }
  }
}

#[test]
fn status_takes_the_place_of_a_missing_forecast() {
  let mut app = app();
  let reading = Reading {
    place: String::new(),
    status: "Loading...".into(),
    fahrenheit: false,
  };
  let buffer = render(&theme("argvus-dark"), &mut app, &reading, "en-US", WINDOW);
  assert_eq!(text(&buffer).matches("Loading...").count(), 2);
}

#[test]
fn short_terminal_lists_the_current_weather() {
  let mut app = app_with(Tab::Now, forecast());
  let theme = theme("argvus-dark");
  let size = (40, 12);
  let screen = text(&render(&theme, &mut app, &reading(), "en-US", size));
  assert_shows(&screen, &["31°C · Partly cloudy", "/ 7"]);
  for _ in 0..10 {
    app.table.select_next();
  }
  let screen = text(&render(&theme, &mut app, &reading(), "en-US", size));
  assert_shows(&screen, &["Sunset 19:01"]);
}

#[test]
fn location_page_shows_the_search_and_the_results() {
  let mut app = app();
  let place = |name: &str| super::super::Place {
    id: None,
    name: name.into(),
    location: "1,2".into(),
    used: None,
  };
  app.locations = Some(Locations {
    results: vec![place("Lins, Brazil"), place("Paris, France")],
    selected: 2,
    notice: Notice::UnitChanged,
    ..Locations::default()
  });
  let theme = theme("argvus-dark");
  let screen = text(&render(&theme, &mut app, &reading(), "en-US", WINDOW));
  assert_shows(
    &screen,
    &[
      "Type a city",
      "Temperature unit: °C",
      "Locations",
      "› Paris, France",
      " Del  Clear",
      " Esc  Back",
    ],
  );
  let page = app.locations.as_mut().unwrap();
  page.is_confirming_clear = true;
  let screen = text(&render(&theme, &mut app, &reading(), "en-US", WINDOW));
  assert_shows(
    &screen,
    &[
      "Clear recent locations?",
      " Enter  Clear recent",
      " Esc  Cancel",
    ],
  );
}

#[test]
fn every_locale_fits_every_size_without_raw_keys() {
  let theme = theme("argvus-light");
  for locale in LOCALES {
    let labels = Labels::new(locale);
    assert_eq!(key_hints(None, labels).len(), 5, "{locale}");
    let page = Locations::default();
    assert_eq!(key_hints(Some(&page), labels).len(), 6, "{locale}");
    for size in [
      (1, 1),
      (28, 12),
      (40, 15),
      (60, 24),
      (76, 18),
      WINDOW,
      (200, 60),
    ] {
      for tab in Tab::ALL {
        let mut app = app_with(tab, forecast());
        let screen = text(&render(&theme, &mut app, &reading(), locale, size));
        assert!(!screen.contains("weather."), "{locale} {size:?}\n{screen}");
      }
      let mut app = app();
      app.locations = Some(Locations::default());
      let screen = text(&render(&theme, &mut app, &reading(), locale, size));
      assert!(!screen.contains("weather."), "{locale} {size:?}\n{screen}");
    }
  }
}

#[test]
fn no_size_breaks_the_layout() {
  let theme = theme("argvus-dark");
  for width in (0..=120).step_by(7) {
    for height in 0..=36 {
      for tab in Tab::ALL {
        let mut app = app_with(tab, forecast());
        render(&theme, &mut app, &reading(), "en-US", (width, height));
      }
    }
  }
}
