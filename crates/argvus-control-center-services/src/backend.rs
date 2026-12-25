//! Isolated integration with system tools and APIs of the Services page.
use crate::{
  journal::{self, JournalEntry},
  model::Unit,
};
use argvus_control_center_core::{
  process::{ProcessOutput, ProcessRequest, ProcessRunner, SystemProcessRunner},
  sanitize::terminal_text,
};
use serde_json::Value;
use std::collections::HashMap;
use std::time::Duration;

/// Loads one service scope: the units systemd has in memory and the installed
/// ones it has not loaded, such as disabled services. Those have no
/// description until [`describe`] reads it.
pub fn list(user: bool) -> Result<Vec<Unit>, String> {
  let (units, files) = rayon::join(|| list_units(user), || list_unit_files(user));
  let scope = if user { "user" } else { "system" };
  Ok(merge_unit_files(units?, files.unwrap_or_default(), scope))
}

/// Joins loaded units and unit files by name, sorted by name.
fn merge_unit_files(units: Vec<Unit>, files: Vec<(String, String)>, scope: &str) -> Vec<Unit> {
  let mut states: HashMap<String, String> = files.into_iter().collect();
  let mut merged: Vec<Unit> = units
    .into_iter()
    .map(|mut unit| {
      if let Some(state) = states.remove(&unit.name) {
        unit.file_state = state;
      }
      unit.scope = scope.into();
      unit
    })
    .collect();
  merged.extend(
    states
      .into_iter()
      .filter(|(name, state)| can_be_listed_unloaded(name, state))
      .map(|(name, file_state)| Unit {
        name,
        active: "inactive".into(),
        sub: "dead".into(),
        file_state,
        scope: scope.into(),
        ..Unit::default()
      }),
  );
  merged.sort_by(|left, right| left.name.cmp(&right.name));
  merged
}

/// Whether a unit file that is not loaded is a service the user can manage.
/// Templates need an instance name, an alias is another name of a listed unit,
/// and static or generated units cannot be enabled.
fn can_be_listed_unloaded(name: &str, file_state: &str) -> bool {
  const MANAGEABLE: [&str; 5] = ["enabled", "disabled", "indirect", "linked", "masked"];
  Unit::valid_name(name)
    && !name.ends_with("@.service")
    && MANAGEABLE.contains(&file_state.trim_end_matches("-runtime"))
}

/// Reads the description of the units that have none yet. Best effort: it is
/// only shown in the details and matched by the search.
pub fn describe(units: &mut [Unit], user: bool) {
  let mut request = ProcessRequest::new("systemctl")
    .arg("--no-pager")
    .arg("--property=Id,Description")
    .timeout(Duration::from_secs(5));
  if user {
    request = request.arg("--user");
  }
  request = request.arg("show").arg("--");
  let mut missing = false;
  for unit in units.iter().filter(|unit| unit.description.is_empty()) {
    request = request.arg(&unit.name);
    missing = true;
  }
  if !missing {
    return;
  }
  let Ok(output) = SystemProcessRunner.run(&request) else {
    return;
  };
  let mut descriptions = parse_descriptions(&String::from_utf8_lossy(&output.stdout));
  for unit in units.iter_mut().filter(|unit| unit.description.is_empty()) {
    if let Some(description) = descriptions.remove(&unit.name) {
      unit.description = description;
    }
  }
}

/// Parses the blocks of `systemctl show --property=Id,Description`, separated
/// by an empty line.
fn parse_descriptions(text: &str) -> HashMap<String, String> {
  text
    .split("\n\n")
    .filter_map(|block| {
      let value = |key| block.lines().find_map(|line| line.strip_prefix(key));
      Some((
        value("Id=")?.to_string(),
        terminal_text(value("Description=")?),
      ))
    })
    .collect()
}

fn list_units(user: bool) -> Result<Vec<Unit>, String> {
  let mut request = ProcessRequest::new("systemctl")
    .arg("--no-pager")
    .arg("--type=service")
    .arg("--all")
    .arg("--output=json")
    .timeout(Duration::from_secs(5));
  if user {
    request = request.arg("--user")
  }
  let out = SystemProcessRunner
    .run(&request)
    .map_err(|e| e.to_string())?;
  parse_units(&out)
}

fn list_unit_files(user: bool) -> Result<Vec<(String, String)>, String> {
  let mut files = ProcessRequest::new("systemctl")
    .arg("--no-pager")
    .arg("--type=service")
    .arg("--output=json")
    .arg("list-unit-files")
    .timeout(Duration::from_secs(5));
  if user {
    files = files.arg("--user");
  }
  let output = SystemProcessRunner.run(&files).map_err(|e| e.to_string())?;
  Ok(parse_unit_files(&output))
}

fn parse_unit_files(output: &ProcessOutput) -> Vec<(String, String)> {
  serde_json::from_slice::<Value>(&output.stdout)
    .ok()
    .and_then(|value| value.as_array().cloned())
    .unwrap_or_default()
    .into_iter()
    .filter_map(|row| {
      Some((
        row.get("unit_file")?.as_str()?.into(),
        row.get("state")?.as_str()?.into(),
      ))
    })
    .collect()
}
pub fn parse_units(out: &ProcessOutput) -> Result<Vec<Unit>, String> {
  if out.timed_out {
    return Err("systemctl timed out".into());
  }
  let text = String::from_utf8_lossy(&out.stdout);
  if out.status.is_none_or(|s| s != 0) {
    return Err(
      terminal_text(&String::from_utf8_lossy(&out.stderr))
        .trim()
        .into(),
    );
  }
  let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
  let rows = value.as_array().ok_or("systemctl JSON was not an array")?;
  Ok(
    rows
      .iter()
      .filter_map(|v| {
        Some(Unit {
          name: terminal_text(v.get("unit")?.as_str()?),
          description: v
            .get("description")
            .and_then(Value::as_str)
            .map(terminal_text)
            .unwrap_or_default(),
          load: v
            .get("load")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .into(),
          active: v
            .get("active")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .into(),
          sub: v
            .get("sub")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .into(),
          file_state: v
            .get("unit_file_state")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .into(),
          main_pid: v.get("main_pid").and_then(Value::as_u64).map(|v| v as u32),
          fragment: v
            .get("fragment_path")
            .and_then(Value::as_str)
            .map(Into::into),
          scope: String::new(),
        })
      })
      .collect(),
  )
}
pub fn logs(
  unit: Option<&str>,
  previous: bool,
  priority: Option<&str>,
  limit: u32,
) -> Result<Vec<JournalEntry>, String> {
  let mut request = ProcessRequest::new("journalctl")
    .arg("--no-pager")
    .arg("--output=json")
    .arg("-n")
    .arg(limit.to_string());
  request = request.timeout(Duration::from_secs(5));
  if previous {
    request = request.arg("-b").arg("-1")
  } else {
    request = request.arg("-b").arg("0")
  }
  if let Some(unit) = unit {
    request = request.arg("-u").arg(unit)
  }
  if let Some(priority) = priority {
    request = request.arg("-p").arg(priority);
  }
  let out = SystemProcessRunner
    .run(&request)
    .map_err(|e| e.to_string())?;
  if out.status.is_none_or(|s| s != 0) {
    return Err(
      terminal_text(&String::from_utf8_lossy(&out.stderr))
        .trim()
        .into(),
    );
  }
  Ok(
    String::from_utf8_lossy(&out.stdout)
      .lines()
      .filter_map(|l| journal::parse_line(l).ok())
      .collect(),
  )
}
pub fn action_args(action: &str, unit: &str) -> Result<Vec<String>, String> {
  if !Unit::valid_name(unit) {
    return Err("invalid systemd unit name".into());
  }
  if ![
    "start",
    "stop",
    "restart",
    "enable",
    "disable",
    "enable-now",
    "disable-now",
  ]
  .contains(&action)
  {
    return Err("unsupported systemd action".into());
  }
  Ok(match action {
    "enable-now" => vec!["enable".into(), "--now".into(), unit.into()],
    "disable-now" => vec!["disable".into(), "--now".into(), unit.into()],
    _ => vec![action.into(), unit.into()],
  })
}
#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn normalizes_units() {
    let o=ProcessOutput{stdout:br#"[{"unit":"a.service","description":"A","load":"loaded","active":"failed","sub":"failed","unit_file_state":"enabled"}]"#.to_vec(),stderr:vec![],status:Some(0),timed_out:false,cancelled:false};
    let u = parse_units(&o).unwrap();
    assert!(u[0].failed());
    assert_eq!(u[0].file_state, "enabled");
  }
  #[test]
  fn installed_services_that_are_not_loaded_are_listed() {
    let loaded = Unit {
      name: "loaded.service".into(),
      active: "active".into(),
      ..Unit::default()
    };
    let files = [
      ("loaded.service", "enabled"),
      ("a-disabled.service", "disabled"),
      ("masked.service", "masked-runtime"),
      ("template@.service", "disabled"),
      ("other-name.service", "alias"),
      ("helper.service", "static"),
    ]
    .map(|(name, state)| (name.to_string(), state.to_string()));
    let units = merge_unit_files(vec![loaded], files.into(), "system");
    let summary: Vec<_> = units
      .iter()
      .map(|unit| {
        (
          unit.name.as_str(),
          unit.active.as_str(),
          unit.file_state.as_str(),
        )
      })
      .collect();
    assert_eq!(
      summary,
      [
        ("a-disabled.service", "inactive", "disabled"),
        ("loaded.service", "active", "enabled"),
        ("masked.service", "inactive", "masked-runtime"),
      ]
    );
    assert!(units.iter().all(|unit| unit.scope == "system"));
  }

  #[test]
  fn descriptions_are_matched_by_unit_and_not_by_order() {
    let parsed = parse_descriptions(
      "Description=B = b\nId=b.service\n\nId=a.service\nDescription=\n\nId=c.service\n",
    );
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed["b.service"], "B = b");
    assert_eq!(parsed["a.service"], "");
  }

  #[test]
  fn validates_actions() {
    assert!(action_args("restart", "NetworkManager.service").is_ok());
    assert!(action_args("restart", "bad unit.service").is_err());
  }
}
