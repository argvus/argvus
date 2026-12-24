//! About ARGVUS page: applications, terminal commands and system components.
use crate::app::App;
use crate::i18n::tr;

use super::{ARGVUS_URL, DONATE_URL, Doc, Row, simple_doc};

pub struct Module {
  pub name: &'static str,
  pub key: &'static str,
}

pub struct Group {
  pub key: &'static str,
  pub modules: &'static [Module],
}

pub fn doc(app: &App, width: usize, selected: usize) -> Doc<'static> {
  let lang = app.lang;
  let mut rows = vec![
    Row::Lead(
      tr(
        lang,
        "control_center.argvus_is_a_modular_collection_of_packages_that_together_provide_a_com",
      )
      .to_string(),
    ),
    Row::Spacer,
    kv_row(
      lang,
      "control_center.about_version",
      app.argvus_version().to_string(),
    ),
    kv_row(
      lang,
      "control_center.about_license",
      "GPL-3.0-only".to_string(),
    ),
    Row::Spacer,
  ];

  for group in groups() {
    rows.push(Row::Divider {
      label: Some(tr(lang, group.key).to_string()),
    });
    for module in group.modules {
      rows.push(Row::Module {
        name: module.name.to_string(),
        description: tr(lang, module.key).to_string(),
      });
    }
  }

  rows.push(Row::Spacer);
  rows.push(Row::Divider {
    label: Some(tr(lang, "control_center.links").to_string()),
  });
  rows.push(Row::Link {
    label: ARGVUS_URL.to_string(),
    url: ARGVUS_URL.to_string(),
  });
  rows.push(Row::Link {
    label: tr(lang, "control_center.support_the_project").to_string(),
    url: DONATE_URL.to_string(),
  });

  simple_doc(&rows, &app.theme, width, selected)
}

fn kv_row(lang: crate::i18n::Lang, key: &str, value: String) -> Row {
  Row::KeyValue {
    key: argvus_tui::text::pad_to_width(tr(lang, key), 8),
    value,
  }
}

pub fn groups() -> [Group; 3] {
  [
    Group {
      key: "control_center.about_apps",
      modules: &[
        Module {
          name: "ARGVUS Control Center",
          key: "control_center.about_app_control_center",
        },
        Module {
          name: "ARGVUS AI Agents",
          key: "control_center.about_app_ai_agents",
        },
        Module {
          name: "ARGVUS Password Generator",
          key: "control_center.about_app_password_generator",
        },
        Module {
          name: "ARGVUS Emoji",
          key: "control_center.about_app_emoji",
        },
        Module {
          name: "ARGVUS Removable Devices",
          key: "control_center.about_app_removable_devices",
        },
        Module {
          name: "ARGVUS Weather",
          key: "control_center.about_app_weather",
        },
        Module {
          name: "ARGVUS TODO",
          key: "control_center.about_app_todo",
        },
        Module {
          name: "ARGVUS Disk Usage Analyzer",
          key: "control_center.about_app_disk_usage",
        },
        Module {
          name: "ARGVUS Launcher",
          key: "control_center.launcher_search",
        },
        Module {
          name: "ARGVUS Web Apps",
          key: "control_center.about_app_web_apps",
        },
        Module {
          name: "ARGVUS Calculator",
          key: "control_center.about_app_calculator",
        },
        Module {
          name: "ARGVUS Backup",
          key: "control_center.about_app_backup",
        },
        Module {
          name: "ARGVUS Clipboard",
          key: "control_center.about_app_clipboard",
        },
        Module {
          name: "ARGVUS Ferret",
          key: "control_center.about_app_ferret",
        },
        Module {
          name: "ARGVUS Clock",
          key: "control_center.about_app_clock",
        },
        Module {
          name: "ARGVUS Connect",
          key: "control_center.about_app_connect",
        },
        Module {
          name: "ARGVUS Focus",
          key: "control_center.about_app_focus",
        },
        Module {
          name: "ARGVUS Layout Mode",
          key: "control_center.about_app_layout_mode",
        },
        Module {
          name: "ARGVUS Wallpapers",
          key: "control_center.about_app_wallpapers",
        },
        Module {
          name: "ARGVUS Theme Selector",
          key: "control_center.about_app_theme_selector",
        },
        Module {
          name: "ARGVUS System Monitor",
          key: "control_center.about_app_system_monitor",
        },
        Module {
          name: "ARGVUS Snake",
          key: "control_center.about_app_snake",
        },
      ],
    },
    Group {
      key: "control_center.about_terminal_commands",
      modules: &[
        Module {
          name: "argvus update",
          key: "control_center.about_cli_update",
        },
        Module {
          name: "argvus welcome",
          key: "control_center.about_cli_welcome",
        },
        Module {
          name: "argvus config",
          key: "control_center.about_cli_config",
        },
        Module {
          name: "argvus theme",
          key: "control_center.about_cli_theme",
        },
        Module {
          name: "argvus terminal",
          key: "control_center.about_cli_terminal",
        },
        Module {
          name: "argvus projects",
          key: "control_center.about_cli_projects",
        },
        Module {
          name: "argvus ssh",
          key: "control_center.about_cli_ssh",
        },
        Module {
          name: "argvus keys",
          key: "control_center.about_cli_keys",
        },
        Module {
          name: "argvus gpg",
          key: "control_center.about_cli_gpg",
        },
        Module {
          name: "argvus git",
          key: "control_center.about_cli_git",
        },
        Module {
          name: "argvus snippets",
          key: "control_center.about_cli_snippets",
        },
        Module {
          name: "argvus firewall",
          key: "control_center.about_cli_firewall",
        },
        Module {
          name: "argvus sensors",
          key: "control_center.about_cli_sensors",
        },
        Module {
          name: "argvus networkctl",
          key: "control_center.about_cli_networkctl",
        },
        Module {
          name: "argvus bluetoothctl",
          key: "control_center.about_cli_bluetoothctl",
        },
        Module {
          name: "argvus displayctl",
          key: "control_center.about_cli_displayctl",
        },
        Module {
          name: "argvus ocr",
          key: "control_center.about_cli_ocr",
        },
        Module {
          name: "argvus dictation",
          key: "control_center.about_cli_dictation",
        },
        Module {
          name: "argvus screen-reader",
          key: "control_center.about_cli_screen_reader",
        },
        Module {
          name: "argvus accessibility",
          key: "control_center.about_cli_accessibility",
        },
      ],
    },
    Group {
      key: "control_center.about_system_components",
      modules: &[
        Module {
          name: "argvus",
          key: "control_center.about_master_package_command_and_shared_runtime",
        },
        Module {
          name: "argvus-session",
          key: "control_center.about_session_lifecycle_targets_and_hyprland_integration",
        },
        Module {
          name: "argvus-hyprland",
          key: "control_center.about_hyprland_configuration_and_argvus_shell_scripts",
        },
        Module {
          name: "argvus-portal",
          key: "control_center.about_wayland_portals_dbus_and_integration_preferences",
        },
        Module {
          name: "argvus-shell",
          key: "control_center.about_component_shell",
        },
        Module {
          name: "argvus-appearance",
          key: "control_center.about_themes_fonts_wallpapers_and_visual_integration",
        },
        Module {
          name: "argvus greeter",
          key: "control_center.about_argvus_graphical_login_screen",
        },
        Module {
          name: "argvus-lock",
          key: "control_center.about_screen_locking_and_lock_screen_themes",
        },
        Module {
          name: "argvus-display",
          key: "control_center.about_monitor_and_layout_management",
        },
        Module {
          name: "argvus-power",
          key: "control_center.about_power_menu_idle_and_session_actions",
        },
        Module {
          name: "argvus network",
          key: "control_center.about_networkmanager_wi_fi_and_bluetooth",
        },
        Module {
          name: "argvus accounts",
          key: "control_center.about_account_and_user_settings",
        },
        Module {
          name: "argvus-notifications",
          key: "control_center.about_component_notifications",
        },
      ],
    },
  ]
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::app::App;

  #[test]
  fn about_doc_mentions_all_modules() {
    use crate::app::Tab;
    let mut app = App::test();
    app.active_tab = Tab::About;
    let doc = doc(&app, 100, 0);
    assert!(doc.actions.iter().any(|a| a.url == ARGVUS_URL));
    let text = doc.lines.iter().map(|l| l.to_string()).collect::<String>();
    assert!(text.contains("argvus-session"));
    assert!(text.contains("argvus-portal"));
    assert!(text.contains("ARGVUS Disk Usage Analyzer"));
    assert!(text.contains("argvus screen-reader"));
  }

  #[test]
  fn every_group_is_represented_in_both_languages() {
    use crate::i18n::Lang;
    for lang in [Lang::for_locale("pt-BR"), Lang::for_locale("en-US")] {
      let mut app = App::test();
      app.lang = lang;
      let doc = doc(&app, 80, 0);
      let text = doc.lines.iter().map(|l| l.to_string()).collect::<String>();
      for group in groups() {
        let label = tr(lang, group.key);
        assert!(
          text.contains(label),
          "missing group '{}' for {:?}",
          label,
          lang
        );
      }
    }
  }

  #[test]
  fn about_offers_site_and_support_links() {
    let doc = doc(&App::test(), 80, 0);
    assert!(doc.actions.iter().any(|a| a.url == ARGVUS_URL));
    assert!(doc.actions.iter().any(|a| a.url == DONATE_URL));
  }

  #[test]
  fn groups_cover_every_module_name() {
    let names = groups()
      .iter()
      .flat_map(|group| group.modules.iter())
      .map(|module| module.name)
      .collect::<Vec<_>>();
    assert_eq!(names.len(), 55);
    assert!(names.contains(&"argvus"));
    assert!(names.contains(&"argvus-shell"));
    assert!(names.contains(&"ARGVUS Removable Devices"));
    assert!(
      !names
        .iter()
        .any(|name| name.contains("control-panel") || name.contains("taskbar-calendar"))
    );
  }

  #[test]
  fn every_module_description_is_translated() {
    use crate::i18n::Lang;
    let lang = Lang::for_locale("en-US");
    for group in groups() {
      assert_ne!(tr(lang, group.key), group.key);
      for module in group.modules {
        assert_ne!(tr(lang, module.key), module.key, "{}", module.name);
      }
    }
  }
}
