//! Fetching, caching and projecting forecasts for both interfaces and the panel.
use super::*;
use serde_json::json;

fn coordinates(value: &str) -> Option<(f64, f64)> {
  let (lat, lon) = value.split_once(',')?;
  let lat = lat.trim().parse::<f64>().ok()?;
  let lon = lon.trim().parse::<f64>().ok()?;
  ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)).then_some((lat, lon))
}

fn resolve(location: &str, language: &str) -> Result<(f64, f64, String), String> {
  if location.is_empty() {
    let value = fetch("https://ipinfo.io/json", &[])?;
    let (lat, lon) = value["loc"]
      .as_str()
      .and_then(coordinates)
      .ok_or("Missing IP coordinates")?;
    let name = ["city", "country"]
      .iter()
      .filter_map(|key| value[key].as_str())
      .collect::<Vec<_>>()
      .join(", ");
    return Ok((lat, lon, name));
  }
  if let Some((lat, lon)) = coordinates(location) {
    return Ok((lat, lon, location.into()));
  }
  let place = search(location, language)?
    .into_iter()
    .next()
    .ok_or("Location not found")?;
  let (lat, lon) = coordinates(&place.location).ok_or("Invalid coordinates")?;
  Ok((lat, lon, place.name))
}

pub(super) fn condition(code: i64) -> (&'static str, &'static str, &'static str) {
  match code {
    0 => ("clear_sky", "weather-clear-symbolic", "☀"),
    1..=3 => ("partly_cloudy", "weather-few-clouds-symbolic", "☁"),
    45 | 48 => ("fog", "weather-fog-symbolic", "≋"),
    51..=57 => ("drizzle", "weather-showers-scattered-symbolic", "☂"),
    61..=67 => ("rain", "weather-showers-symbolic", "☂"),
    71..=77 => ("snow", "weather-snow-symbolic", "❄"),
    80..=82 => ("rain_showers", "weather-showers-symbolic", "☂"),
    85 | 86 => ("snow_showers", "weather-snow-symbolic", "❄"),
    95..=99 => ("thunderstorm", "weather-storm-symbolic", "ϟ"),
    _ => ("unknown", "weather-severe-alert-symbolic", "?"),
  }
}

fn wttr_code(value: &Value) -> i64 {
  match value.as_str().and_then(|code| code.parse::<i64>().ok()) {
    Some(113) => 0,
    Some(116 | 119 | 122) => 3,
    Some(143 | 248 | 260) => 45,
    Some(200 | 386 | 389 | 392 | 395) => 95,
    Some(179 | 182 | 185 | 227 | 230 | 281 | 284 | 311..=377) => 73,
    Some(176 | 263..=308) => 63,
    _ => -1,
  }
}

fn open_meteo(location: &str, language: &str) -> Result<Value, String> {
  let (lat, lon, name) = resolve(location, language)?;
  let data = fetch(
    "https://api.open-meteo.com/v1/forecast",
    &[
      ("latitude", &lat.to_string()),
      ("longitude", &lon.to_string()),
      ("timezone", "auto"),
      ("forecast_days", "7"),
      ("wind_speed_unit", "kmh"),
      (
        "current",
        "temperature_2m,relative_humidity_2m,apparent_temperature,wind_speed_10m,weather_code,is_day",
      ),
      (
        "hourly",
        "temperature_2m,weather_code,precipitation_probability,is_day",
      ),
      (
        "daily",
        "weather_code,temperature_2m_min,temperature_2m_max,precipitation_probability_max,sunrise,sunset",
      ),
    ],
  )?;
  normalize_open(&data, &name)
}

fn normalize_open(data: &Value, name: &str) -> Result<Value, String> {
  let current = &data["current"];
  if !current["temperature_2m"].is_number() {
    return Err("Missing current weather".into());
  }
  let daily = &data["daily"];
  let hourly = &data["hourly"];
  let days: Vec<_> = daily["time"].as_array().into_iter().flatten().enumerate().take(7)
    .filter(|(_, date)| date.is_string())
    .map(|(i, date)| json!({"date":date,"minC":daily["temperature_2m_min"][i],"maxC":daily["temperature_2m_max"][i],"weatherCode":daily["weather_code"][i],"rain":daily["precipitation_probability_max"][i],"sunrise":daily["sunrise"][i],"sunset":daily["sunset"][i]})).collect();
  let hours: Vec<_> = hourly["time"].as_array().into_iter().flatten().enumerate()
    .filter(|(_, time)| time.as_str().zip(current["time"].as_str()).is_some_and(|(time, now)| time >= now))
    .take(24).map(|(i,time)| json!({"time":time,"temp_C":hourly["temperature_2m"][i],"weatherCode":hourly["weather_code"][i],"rain":hourly["precipitation_probability"][i],"is_day":hourly["is_day"][i]})).collect();
  Ok(
    json!({"source":"Open-Meteo","current_condition":[{"temp_C":current["temperature_2m"],"FeelsLikeC":current["apparent_temperature"],"humidity":current["relative_humidity_2m"],"windspeedKmph":current["wind_speed_10m"],"weatherCode":current["weather_code"],"is_day":current["is_day"]}],"nearest_area":[{"areaName":[{"value":name}],"country":[{"value":""}]}],"forecast":days,"hourly":hours}),
  )
}

fn wttr(location: &str) -> Result<Value, String> {
  let encoded: String = location
    .bytes()
    .map(|byte| format!("%{byte:02X}"))
    .collect();
  let data = fetch(&format!("https://wttr.in/{encoded}"), &[("format", "j1")])?;
  let mut current = data["current_condition"][0].clone();
  if !current.is_object() || !current["temp_C"].is_string() {
    return Err("Missing current weather".into());
  }
  current["weatherCode"] = json!(wttr_code(&current["weatherCode"]));
  let days: Vec<_> = data["weather"].as_array().into_iter().flatten().take(7).map(|day| {
    json!({"date":day["date"],"minC":day["mintempC"],"maxC":day["maxtempC"],"weatherCode":wttr_code(&day["hourly"][4]["weatherCode"]),"sunrise":day["astronomy"][0]["sunrise"],"sunset":day["astronomy"][0]["sunset"]})
  }).collect();
  let area = data["nearest_area"]
    .as_array()
    .filter(|area| !area.is_empty())
    .cloned()
    .unwrap_or_else(|| vec![json!({"areaName":[{"value":location}],"country":[{"value":""}]})]);
  Ok(
    json!({"source":"wttr.in","current_condition":[current],"nearest_area":area,"forecast":days,"hourly":[]}),
  )
}

#[derive(Deserialize, Serialize)]
struct Cached {
  location: String,
  updated: u64,
  forecast: Value,
}

fn cache_path() -> Option<PathBuf> {
  let home = std::env::var_os("XDG_CACHE_HOME")
    .filter(|value| Path::new(value).is_absolute())
    .map(PathBuf::from)
    .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))?;
  Some(home.join("argvus/weather.json"))
}

pub(super) fn get(location: &str, locale: &str, force: bool) -> Result<Value, String> {
  let path = cache_path();
  let cached = path
    .as_ref()
    .and_then(|path| fs::read(path).ok())
    .and_then(|data| serde_json::from_slice::<Cached>(&data).ok())
    .filter(|cached| {
      cached.location == location
        && now()
          .checked_sub(cached.updated)
          .is_some_and(|age| age <= 86400)
        && cached.forecast["current_condition"][0].is_object()
    });
  let fresh = cached
    .as_ref()
    .is_some_and(|cached| now().saturating_sub(cached.updated) < 900);
  let (cached, stale) = if fresh && !force {
    (cached.ok_or("Missing cache")?, false)
  } else {
    match open_meteo(location, locale.split(['-', '_']).next().unwrap_or("en"))
      .or_else(|_| wttr(location))
    {
      Ok(forecast) => {
        let cached = Cached {
          location: location.into(),
          updated: now(),
          forecast,
        };
        if let Some(path) = path
          && let Ok(bytes) = serde_json::to_vec(&cached)
        {
          let _ = write_atomic(&path, &bytes);
        }
        (cached, false)
      }
      Err(error) => (cached.ok_or(error)?, true),
    }
  };
  let mut value = cached.forecast;
  let current = &mut value["current_condition"][0];
  let code = current["weatherCode"].as_i64().unwrap_or(-1);
  let lang = Lang::for_domain(locale, "control-panel");
  current["weatherDesc"] =
    json!([{"value":lang.tr(&format!("weather.condition.{}",condition(code).0))}]);
  value["updated"] = json!(cached.updated);
  value["stale"] = json!(stale);
  Ok(value)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn normalizes_partial_forecast_without_inventing_measurements() {
    let source = json!({
      "current":{"temperature_2m":20,"time":"2026-12-02T09:00","weather_code":3},
      "daily":{"time":["2026-12-02"],"temperature_2m_max":[25]},
      "hourly":{"time":["2026-12-02T08:00","2026-12-02T09:00"],"temperature_2m":[18,20]}
    });
    let forecast = normalize_open(&source, "City").unwrap();
    assert_eq!(forecast["current_condition"][0]["weatherCode"], 3);
    assert_eq!(forecast["forecast"][0]["maxC"], 25);
    assert!(forecast["forecast"][0]["minC"].is_null());
    assert_eq!(forecast["hourly"].as_array().unwrap().len(), 1);
    assert_eq!(forecast["nearest_area"][0]["areaName"][0]["value"], "City");
    assert!(normalize_open(&Value::Null, "City").is_err());
    assert!(coordinates("NaN,0").is_none());
    assert_eq!(wttr_code(&json!("113")), 0);
  }
}
