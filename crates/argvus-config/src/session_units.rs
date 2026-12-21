//! Session components and the systemd user units that serve them.
//!
//! `argvus-sessionctl` used to keep this table in a shell `case`. Here the
//! table is data: each component name maps to the units that restart it, and
//! the taskbar telemetry state decides whether the optional telemetry unit is
//! part of the taskbar restart.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::ConfigStore;

const SHELL_UNIT: &str = "argvus-shell.service";
const TASKBAR_UNIT: &str = "argvus-taskbar.service";
const TELEMETRY_UNIT: &str = "argvus-widget-telemetry.service";

/// A component name that no unit serves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownComponent(pub String);

/// Resolves component names to units, in the order they were given.
///
/// Every name is checked before any unit is returned, so one unknown name
/// means nothing is restarted. `telemetry_enabled` is consulted only when the
/// `taskbar` component is present.
///
/// # Errors
///
/// Returns the first unknown component name.
pub fn units_for(
  components: &[&str],
  telemetry_enabled: impl Fn() -> bool,
) -> Result<Vec<&'static str>, UnknownComponent> {
  let mut units = Vec::new();
  for component in components {
    match *component {
      "taskbar" | "taskbars" => {
        units.push(TASKBAR_UNIT);
        if telemetry_enabled() {
          units.push(TELEMETRY_UNIT);
        }
      }
      "widget-telemetry" | "desktop-telemetry" | "telemetry" | "taskbar-sysinfo" | "sysinfo" => {
        units.push(TELEMETRY_UNIT)
      }
      "wallpaper" => units.push("argvus-wallpaper.service"),
      "hyprland" => units.push("argvus-hyprland.service"),
      "hypridle" | "idle" => units.push("argvus-hypridle.service"),
      "dunst" | "notifications" => units.push("argvus-dunst.service"),
      // The Control Panel is docked in the taskbar, inside the shared shell.
      "control-panel" | "shell" | "quickshell" => units.push(SHELL_UNIT),
      "clipboard" => {
        units.push("argvus-clipboard-text.service");
        units.push("argvus-clipboard-image.service");
      }
      "keyboard" | "keyboard-layout" => units.push("argvus-keyboard-layout.service"),
      "bluetooth" | "blueman" | "blueman-applet" => {
        units.push("argvus-blueman-applet.service");
      }
      "polkit" | "policykit" => units.push("argvus-polkit.service"),
      "secret-service" | "keyring" | "gnome-keyring" => {
        units.push("argvus-secret-service.service");
      }
      unknown => return Err(UnknownComponent(unknown.to_string())),
    }
  }
  Ok(units)
}

/// Uses the widget's own effective state, including its enabled block count.
pub(super) fn current_telemetry_enabled(cache_home: &Path) -> bool {
  if let Ok(output) = std::process::Command::new("argvus")
    .env("ARGVUS_MACHINE_OUTPUT", "1")
    .args(["widget-telemetry", "toggle", "status"])
    .output()
    && output.status.success()
  {
    match String::from_utf8_lossy(&output.stdout).trim() {
      "enabled" => return true,
      "disabled" => return false,
      _ => {}
    }
  }
  telemetry_enabled(cache_home, configured_telemetry_default)
}

/// Whether the taskbar widget telemetry is enabled.
///
/// The current state file wins. Without it, the legacy desktop state file is
/// read, then the legacy sysinfo state file. Only a first line of `enabled`
/// counts as enabled. When no state file exists, `configured_default` decides:
/// a new account has no state file, and the systemd unit must follow the same
/// master switch that the widget toggle reads.
pub fn telemetry_enabled(cache_home: &Path, configured_default: impl FnOnce() -> bool) -> bool {
  let taskbar = cache_home.join("taskbar");
  let state_file = [
    taskbar.join("widget-telemetry-state"),
    taskbar.join("desktop-telemetry-state"),
    taskbar.join("sysinfo-state"),
  ]
  .into_iter()
  .find(|path| path.is_file());
  match state_file {
    Some(path) => first_line(&path).as_deref() == Some("enabled"),
    None => configured_default(),
  }
}

/// The master switch `effects.widget_telemetry_enabled` from the stored
/// configuration. The packaged default is on, so an unreadable configuration
/// keeps the widget on.
pub fn configured_telemetry_default() -> bool {
  ConfigStore::from_environment()
    .and_then(|store| store.load_effective())
    .ok()
    .and_then(|document| {
      document
        .get("/effects/widget_telemetry_enabled")
        .and_then(Value::as_bool)
    })
    .unwrap_or(true)
}

/// Reads the first line of a state file, or `None` when it cannot be read.
fn first_line(path: &PathBuf) -> Option<String> {
  fs::read_to_string(path)
    .ok()
    .map(|text| text.lines().next().unwrap_or("").to_string())
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::env;

  fn unique_cache(name: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("argvus-units-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("taskbar")).expect("cache directory");
    root
  }

  #[test]
  fn taskbar_adds_telemetry_only_when_enabled() {
    assert_eq!(
      units_for(&["taskbar"], || true).expect("known component"),
      vec![TASKBAR_UNIT, TELEMETRY_UNIT]
    );
    assert_eq!(
      units_for(&["taskbar"], || false).expect("known component"),
      vec![TASKBAR_UNIT]
    );
  }

  #[test]
  fn telemetry_is_not_consulted_without_taskbar() {
    let units =
      units_for(&["wallpaper"], || panic!("must not be called")).expect("known component");
    assert_eq!(units, vec!["argvus-wallpaper.service"]);
  }

  #[test]
  fn control_panel_resolves_to_the_shell_that_hosts_it() {
    assert_eq!(
      units_for(&["control-panel"], || panic!("must not be called")).expect("known component"),
      vec![SHELL_UNIT]
    );
  }

  #[test]
  fn hyprland_resolves_to_its_reload_service() {
    assert_eq!(
      units_for(&["hyprland"], || panic!("must not be called")).expect("known component"),
      vec!["argvus-hyprland.service"]
    );
  }

  #[test]
  fn aliases_resolve_to_the_same_units() {
    assert_eq!(
      units_for(&["taskbar"], || false).expect("alias"),
      units_for(&["taskbars"], || false).expect("alias")
    );
    assert_eq!(
      units_for(&["clipboard"], || false).expect("clipboard"),
      vec![
        "argvus-clipboard-text.service",
        "argvus-clipboard-image.service"
      ]
    );
  }

  #[test]
  fn one_unknown_component_rejects_the_whole_request() {
    let error = units_for(&["wallpaper", "nope"], || false).expect_err("unknown component");
    assert_eq!(error, UnknownComponent("nope".into()));
  }

  #[test]
  fn telemetry_state_follows_the_legacy_precedence() {
    let cache = unique_cache("precedence");
    let taskbar = cache.join("taskbar");

    fs::write(taskbar.join("sysinfo-state"), "enabled\n").expect("legacy state");
    assert!(telemetry_enabled(&cache, || false));

    fs::write(taskbar.join("desktop-telemetry-state"), "disabled\n").expect("desktop state");
    assert!(
      !telemetry_enabled(&cache, || true),
      "desktop legacy overrides sysinfo"
    );

    fs::write(taskbar.join("widget-telemetry-state"), "enabled\n").expect("current state");
    assert!(
      telemetry_enabled(&cache, || false),
      "current state overrides legacy"
    );
    let _ = fs::remove_dir_all(cache);
  }

  #[test]
  fn configured_default_applies_only_without_a_state_file() {
    let cache = unique_cache("default");
    let taskbar = cache.join("taskbar");

    assert!(
      telemetry_enabled(&cache, || true),
      "new account follows the default on"
    );
    assert!(!telemetry_enabled(&cache, || false), "and the default off");

    fs::write(taskbar.join("widget-telemetry-state"), "disabled\n").expect("current state");
    assert!(
      !telemetry_enabled(&cache, || true),
      "an explicit disabled state beats the default"
    );
    let _ = fs::remove_dir_all(cache);
  }

  #[test]
  fn state_file_skips_reading_the_configured_default() {
    let cache = unique_cache("skip-default");
    fs::write(cache.join("taskbar/widget-telemetry-state"), "enabled\n").expect("current state");
    assert!(telemetry_enabled(&cache, || panic!("must not be read")));
    let _ = fs::remove_dir_all(cache);
  }
}
