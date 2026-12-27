//! About ARGVUS page: version, applications and project links.
use crate::app::App;
use crate::i18n::tr;

use super::{ARGVUS_URL, DONATE_URL, Doc, Row, simple_doc};

pub struct Module {
  pub name: &'static str,
  pub key: &'static str,
}

/// ARGVUS applications, in display order.
pub const APPS: &[Module] = &[
  Module {
    name: "ARGVUS Control Center",
    key: "control_center.about_app_control_center",
  },
  Module {
    name: "ARGVUS Greeter",
    key: "control_center.about_app_greeter",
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
    name: "ARGVUS Wellness",
    key: "control_center.about_app_wellness",
  },
  Module {
    name: "ARGVUS Files",
    key: "control_center.about_app_files",
  },
  Module {
    name: "ARGVUS Viewer",
    key: "control_center.about_app_viewer",
  },
  Module {
    name: "ARGVUS Capture",
    key: "control_center.about_app_capture",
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
];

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

  rows.push(Row::Divider {
    label: Some(tr(lang, "control_center.about_apps").to_string()),
  });
  rows.extend(APPS.iter().map(|app| Row::Module {
    name: app.name.to_string(),
    description: tr(lang, app.key).to_string(),
  }));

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

#[cfg(test)]
mod tests {
  use super::*;
  use crate::app::App;

  #[test]
  fn about_lists_every_application_in_both_languages() {
    use crate::i18n::Lang;
    for lang in [Lang::for_locale("pt-BR"), Lang::for_locale("en-US")] {
      let mut app = App::test();
      app.lang = lang;
      let text = doc(&app, 100, 0)
        .lines
        .iter()
        .map(ToString::to_string)
        .collect::<String>();
      assert!(text.contains(tr(lang, "control_center.about_apps")));
      for module in APPS {
        assert!(text.contains(module.name), "missing {}", module.name);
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
  fn only_applications_are_listed() {
    assert_eq!(APPS.len(), 27);
    assert!(APPS.iter().any(|app| app.name == "ARGVUS Greeter"));
    // Commands and packages use the lowercase `argvus` name.
    assert!(APPS.iter().all(|app| app.name.starts_with("ARGVUS ")));
  }

  #[test]
  fn every_application_description_is_translated() {
    use crate::i18n::Lang;
    let lang = Lang::for_locale("en-US");
    for app in APPS {
      assert_ne!(tr(lang, app.key), app.key, "{}", app.name);
    }
  }
}
