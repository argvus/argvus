//! Domain state and models consumed by the UI of the Session page.
use argvus_i18n::{Lang, tr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionPage {
  Home,
  Components,
  Autostart,
  Diagnostics,
  Logs,
  LogDetail(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentStatus {
  Running,
  Stopped,
  Failed,
}

impl ComponentStatus {
  pub fn running(&self) -> bool {
    matches!(self, Self::Running)
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
  pub id: String,
  pub display_name: String,
  pub description: String,
  pub process: Vec<String>,
  pub unit: Option<String>,
  pub essential: bool,
  pub status: ComponentStatus,
  pub pid: Option<u32>,
}

impl Component {
  /// Name that `argvus sessionctl restart` gives to this component. The session
  /// itself has none, since restarting it would close this window, and nothing
  /// in ARGVUS starts the network agent.
  pub fn restart_name(&self) -> Option<&str> {
    match self.id.as_str() {
      "argvus-session" | "network-agent" => None,
      "polkit-agent" => Some("polkit"),
      "notification" => Some("dunst"),
      "bluetooth-agent" => Some("bluetooth"),
      "hyprpaper" => Some("wallpaper"),
      id => Some(id),
    }
  }

  pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
      && id.len() <= 64
      && id
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutostartEntry {
  /// Desktop entry ID (basename of the .desktop file).
  pub id: String,
  pub name: String,
  pub command: String,
  /// Whether the entry comes from a system directory being shadowed locally.
  pub from_system: bool,
  pub enabled: bool,
  /// Absolute path of the effective entry file.
  pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticsEntry {
  pub ok: bool,
  pub warn: bool,
  pub label: String,
  pub detail: String,
}

impl DiagnosticsEntry {
  pub fn good(label: impl Into<String>, detail: impl Into<String>) -> Self {
    Self {
      ok: true,
      warn: false,
      label: label.into(),
      detail: detail.into(),
    }
  }

  pub fn warning(label: impl Into<String>, detail: impl Into<String>) -> Self {
    Self {
      ok: true,
      warn: true,
      label: label.into(),
      detail: detail.into(),
    }
  }

  pub fn bad(label: impl Into<String>, detail: impl Into<String>) -> Self {
    Self {
      ok: false,
      warn: false,
      label: label.into(),
      detail: detail.into(),
    }
  }
}

/// The list of components ARGVUS starts through `argvus-sessionctl`. The
/// process names give the PID of a unit that has none, and find the programs
/// that were started without their unit.
pub fn manifest(lang: Lang) -> Vec<Component> {
  vec![
    component(
      lang,
      "argvus-session",
      tr(lang, "control_center.session_argvus"),
      vec![],
      Some("argvus-session.target"),
      true,
    ),
    component(
      lang,
      "shell",
      "Shell",
      vec![],
      Some("argvus-shell.service"),
      true,
    ),
    component(
      lang,
      "taskbar",
      "Taskbar",
      vec![],
      Some("argvus-taskbar.service"),
      false,
    ),
    component(
      lang,
      "widget-telemetry",
      "Widget Telemetry",
      vec![],
      Some("argvus-widget-telemetry.service"),
      false,
    ),
    component(
      lang,
      "keyboard-layout",
      tr(lang, "control_center.keyboard_layout"),
      vec![],
      Some("argvus-keyboard-layout.service"),
      true,
    ),
    component(
      lang,
      "polkit-agent",
      tr(lang, "control_center.session_component_polkit_agent"),
      vec!["hyprpolkitagent", "polkit-kde-authentication-agent-1"],
      Some("hyprpolkitagent.service"),
      true,
    ),
    component(
      lang,
      "secret-service",
      "Secret Service",
      vec!["gnome-keyring-daemon"],
      Some("argvus-secret-service.service"),
      false,
    ),
    component(
      lang,
      "clipboard",
      tr(lang, "control_center.dock_clipboard"),
      vec!["copyq"],
      Some("argvus-clipboard-text.service"),
      false,
    ),
    component(
      lang,
      "notification",
      tr(lang, "control_center.notifications"),
      vec!["swaync", "dunst", "mako"],
      Some("argvus-dunst.service"),
      false,
    ),
    component(
      lang,
      "network-agent",
      tr(lang, "control_center.session_component_network_agent"),
      vec!["nm-applet"],
      None,
      false,
    ),
    component(
      lang,
      "bluetooth-agent",
      tr(lang, "control_center.session_component_bluetooth_agent"),
      vec!["blueman-applet"],
      Some("argvus-blueman-applet.service"),
      false,
    ),
    component(
      lang,
      "hypridle",
      "Hypridle",
      vec!["hypridle"],
      Some("argvus-hypridle.service"),
      false,
    ),
    component(
      lang,
      "hyprpaper",
      "Hyprpaper",
      vec!["hyprpaper"],
      None,
      false,
    ),
  ]
}

fn component(
  lang: Lang,
  id: &str,
  display_name: &str,
  process: Vec<&str>,
  unit: Option<&str>,
  essential: bool,
) -> Component {
  let description = format!("control_center.session_about_{}", id.replace('-', "_"));
  Component {
    id: id.into(),
    display_name: display_name.into(),
    description: lang.tr(&description),
    process: process.into_iter().map(Into::into).collect(),
    unit: unit.map(Into::into),
    essential,
    status: ComponentStatus::Stopped,
    pid: None,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn manifest_contains_essential_components() {
    let components = manifest(Lang::for_locale("en-US"));
    assert!(
      components
        .iter()
        .any(|c| c.id == "argvus-session" && c.essential)
    );
    assert!(components.iter().any(|c| c.id == "shell" && c.essential));
    assert!(components.iter().all(|c| Component::valid_id(&c.id)));
    assert!(components.iter().any(|c| {
      c.id == "secret-service" && c.unit.as_deref() == Some("argvus-secret-service.service")
    }));
  }

  /// The names and units come from the session itself, so a renamed unit fails
  /// here instead of showing a running component as stopped.
  #[test]
  fn components_match_the_units_of_the_session() {
    for component in manifest(Lang::for_locale("en-US")) {
      let Some(name) = component.restart_name() else {
        continue;
      };
      let units = argvus_config_core::session_units::units_for(&[name], || false)
        .unwrap_or_else(|error| panic!("{error:?}"));
      // Two units only start a program that has its own name: check that one.
      let started_by_another = ["polkit-agent", "hyprpaper"].contains(&component.id.as_str());
      if !started_by_another {
        assert!(
          units.contains(&component.unit.as_deref().unwrap()),
          "{}: {units:?}",
          component.id
        );
      }
    }
  }

  #[test]
  fn component_ids_are_strict() {
    assert!(Component::valid_id("keyboard-layout"));
    assert!(Component::valid_id("polkit-agent"));
    assert!(!Component::valid_id("bad id"));
    assert!(!Component::valid_id("bad/id"));
  }

  #[test]
  fn diagnostics_entry_has_three_kinds() {
    assert!(DiagnosticsEntry::good("a", "b").ok);
    assert!(DiagnosticsEntry::warning("a", "b").warn);
    assert!(!DiagnosticsEntry::bad("a", "b").ok);
  }

  #[test]
  fn components_are_described_in_the_language_in_use() {
    for component in manifest(Lang::for_locale("en-US")) {
      let text = format!("{} {}", component.display_name, component.description);
      assert!(text.is_ascii(), "{text}");
      assert!(!text.contains("control_center."), "{text}");
    }
    let german = manifest(Lang::for_locale("de-DE"));
    assert_eq!(german[0].display_name, "ARGVUS-Sitzung");
  }
}
