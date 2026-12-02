use serde_json::Value;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn panel_forecast_reuses_only_the_matching_location_cache() {
  let temporary = tempfile::tempdir().unwrap();
  let root = temporary.path();
  let curl = root.join("curl");
  fs::write(
    &curl,
    r#"#!/bin/sh
[ ! -f "$HOME/offline" ] || exit 1
printf '%s\n' '{"current":{"temperature_2m":20,"relative_humidity_2m":75,"weather_code":0,"time":"2026-12-02T09:00"},"daily":{"time":["2026-12-02"],"temperature_2m_min":[17],"temperature_2m_max":[24]},"hourly":{"time":["2026-12-02T09:00"],"temperature_2m":[20]}}'
"#,
  )
  .unwrap();
  fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
  let run = |options: &[&str]| {
    Command::new(env!("CARGO_BIN_EXE_argvus"))
      .args(["weather", "forecast", "--json"])
      .args(options)
      .env("PATH", root)
      .env("HOME", root)
      .env("XDG_CONFIG_HOME", root)
      .env("ARGVUS_CONFIG_HOME", root)
      .env("XDG_CACHE_HOME", root)
      .env("ARGVUS_I18N_DIR", "../../resources/locales")
      .output()
      .unwrap()
  };
  let online = run(&["--", "12,34"]);
  assert!(online.status.success());
  let data: Value = serde_json::from_slice(&online.stdout).unwrap();
  assert_eq!(data["current_condition"][0]["humidity"], 75);
  assert!(data["current_condition"][0]["weatherDesc"][0]["value"].is_string());
  assert_eq!(data["nearest_area"][0]["areaName"][0]["value"], "12,34");
  assert_eq!(data["forecast"][0]["minC"], 17);
  assert_eq!(data["stale"], false);

  fs::write(root.join("offline"), "").unwrap();
  let cached = run(&["--", "12,34"]);
  assert!(cached.status.success());
  assert_eq!(
    serde_json::from_slice::<Value>(&cached.stdout).unwrap()["stale"],
    false
  );
  let stale = run(&["--refresh", "--", "12,34"]);
  assert!(stale.status.success());
  assert_eq!(
    serde_json::from_slice::<Value>(&stale.stdout).unwrap()["stale"],
    true
  );
  assert!(!run(&["--", "35,36"]).status.success());
}
