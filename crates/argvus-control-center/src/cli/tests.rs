use super::*;

fn args(values: &[&str]) -> Vec<String> {
  values.iter().map(ToString::to_string).collect()
}

#[cfg(all(
  feature = "apps",
  feature = "fonts",
  feature = "locale",
  feature = "system",
  feature = "network",
  feature = "about"
))]
#[test]
fn parses_direct_routes() {
  assert_eq!(
    parse(&args(&["apps"])).unwrap(),
    Some(InitialRoute::Settings(Page::DefaultApps))
  );
  assert_eq!(
    parse(&args(&["fonts"])).unwrap(),
    Some(InitialRoute::Settings(Page::Fonts))
  );
  assert_eq!(
    parse(&args(&["locale", "--keyboard"])).unwrap(),
    Some(InitialRoute::Settings(Page::Keyboard))
  );
  assert_eq!(
    parse(&args(&["input"])).unwrap(),
    Some(InitialRoute::Settings(Page::MouseTouchpad))
  );
  assert_eq!(
    parse(&args(&["system", "hostname"])).unwrap(),
    Some(InitialRoute::Settings(Page::Hostname))
  );
  assert_eq!(
    parse(&args(&["network", "firewall"])).unwrap(),
    Some(InitialRoute::Settings(Page::Firewall))
  );
  #[cfg(feature = "network")]
  for (page, expected) in [
    ("connections", NetworkPage::Connections),
    ("activate", NetworkPage::Activate),
    ("add", NetworkPage::AddConnection),
    ("--add", NetworkPage::AddConnection),
  ] {
    assert_eq!(
      parse(&args(&["network", page])).unwrap(),
      Some(InitialRoute::Network(expected))
    );
  }
  assert_eq!(
    parse(&args(&["about", "credits"])).unwrap(),
    Some(InitialRoute::About(Tab::Credits))
  );
}

#[cfg(all(
  feature = "apps",
  feature = "fonts",
  feature = "locale",
  feature = "language",
  feature = "system"
))]
#[test]
fn maps_every_settings_page() {
  let cases = [
    (
      vec!["apps", "terminal"],
      Page::AppSelector(Category::Terminal),
    ),
    (
      vec!["apps", "file-manager"],
      Page::AppSelector(Category::FileManager),
    ),
    (
      vec!["apps", "text-editor"],
      Page::AppSelector(Category::TextEditor),
    ),
    (
      vec!["apps", "terminal-editor"],
      Page::AppSelector(Category::TerminalEditor),
    ),
    (
      vec!["apps", "browser"],
      Page::AppSelector(Category::Browser),
    ),
    (
      vec!["apps", "image-viewer"],
      Page::AppSelector(Category::ImageViewer),
    ),
    (
      vec!["apps", "pdf-viewer"],
      Page::AppSelector(Category::PdfViewer),
    ),
    (
      vec!["apps", "video-player"],
      Page::AppSelector(Category::VideoPlayer),
    ),
    (
      vec!["apps", "audio-player"],
      Page::AppSelector(Category::AudioPlayer),
    ),
    (
      vec!["apps", "archive"],
      Page::AppSelector(Category::Archive),
    ),
    (
      vec!["apps", "launcher"],
      Page::AppSelector(Category::Launcher),
    ),
    (
      vec!["fonts", "taskbar"],
      Page::FontSelector(FontTarget::Taskbar),
    ),
    (
      vec!["fonts", "widget-telemetry"],
      Page::FontSelector(FontTarget::Sysinfo),
    ),
    (
      vec!["fonts", "control-panel"],
      Page::FontSelector(FontTarget::ControlPanel),
    ),
    (
      vec!["fonts", "system"],
      Page::FontSelector(FontTarget::System),
    ),
    (vec!["fonts", "apps"], Page::FontSelector(FontTarget::Apps)),
    (
      vec!["fonts", "terminal"],
      Page::FontSelector(FontTarget::Terminal),
    ),
    (
      vec!["fonts", "browser"],
      Page::FontSelector(FontTarget::Browser),
    ),
    (
      vec!["fonts", "antialiasing"],
      Page::SettingSelector(SettingKind::Antialiasing),
    ),
    (
      vec!["fonts", "hinting"],
      Page::SettingSelector(SettingKind::Hinting),
    ),
    (
      vec!["fonts", "subpixel"],
      Page::SettingSelector(SettingKind::Subpixel),
    ),
    (
      vec!["fonts", "dpi"],
      Page::SettingSelector(SettingKind::Dpi),
    ),
    (vec!["locale", "timezone"], Page::TimeZone),
    (vec!["locale", "date-time"], Page::DateTime),
    (vec!["locale", "regional-locale"], Page::RegionalLocale),
    (vec!["locale", "system-locales"], Page::SystemLocales),
    (vec!["locale", "keyboard"], Page::Keyboard),
    (vec!["locale", "keyboard-layout"], Page::KeyboardLayout),
    (vec!["locale", "keyboard-variant"], Page::KeyboardVariant),
    (vec!["locale", "console-keymap"], Page::ConsoleKeymap),
    (vec!["language"], Page::Language),
    (vec!["system"], Page::Hostname),
    (vec!["system", "hostname"], Page::Hostname),
    (vec!["system", "firewall"], Page::Firewall),
    (vec!["system", "--users"], Page::Users),
    (vec!["system", "groups"], Page::Groups),
  ];

  for (arguments, expected) in cases {
    assert_eq!(
      parse(&args(&arguments)).unwrap(),
      Some(InitialRoute::Settings(expected)),
      "arguments: {arguments:?}"
    );
  }
}

#[test]
fn rejects_invalid_routes() {
  assert!(parse(&args(&["about", "unknown"])).is_err());
  assert!(parse(&args(&["fonts", "extra"])).is_err());
}

#[cfg(feature = "power")]
#[test]
fn parses_the_power_route() {
  assert_eq!(parse(&args(&["power"])).unwrap(), Some(InitialRoute::Power));
}

#[cfg(feature = "session")]
#[test]
fn parses_every_session_page() {
  let cases = [
    (vec!["session"], SessionPage::Home),
    (vec!["session", "summary"], SessionPage::Home),
    (vec!["session", "components"], SessionPage::Components),
    (vec!["session", "autostart"], SessionPage::Autostart),
    (vec!["session", "diagnostics"], SessionPage::Diagnostics),
    (vec!["session", "logs"], SessionPage::Logs),
  ];
  for (arguments, expected) in cases {
    assert_eq!(
      parse(&args(&arguments)).unwrap(),
      Some(InitialRoute::Session(expected)),
      "arguments: {arguments:?}"
    );
  }
  assert!(parse(&args(&["session", "unknown"])).is_err());
}

#[cfg(feature = "displays")]
#[test]
fn parses_displays_pages() {
  assert!(matches!(
    parse(&args(&["displays", "night-light"])).unwrap(),
    Some(InitialRoute::Displays(DisplayPage::NightLight))
  ));
  assert_eq!(
    parse(&args(&["displays"])).unwrap(),
    Some(InitialRoute::Displays(DisplayPage::Home))
  );
  assert_eq!(
    parse(&args(&["monitors", "vrr"])).unwrap(),
    Some(InitialRoute::Displays(DisplayPage::Picker {
      monitor: 0,
      setting: MonitorSetting::Vrr,
    }))
  );
  assert_eq!(
    parse(&args(&["displays", "orientation"])).unwrap(),
    Some(InitialRoute::Displays(DisplayPage::Picker {
      monitor: 0,
      setting: MonitorSetting::Orientation,
    }))
  );
  assert!(parse(&args(&["displays", "unknown"])).is_err());
}

#[cfg(feature = "appearance")]
#[test]
fn parses_appearance_pages() {
  assert_eq!(
    parse(&args(&["appearance", "application-interfaces"])).unwrap(),
    Some(InitialRoute::Appearance(
      AppearancePage::ApplicationInterfaces
    ))
  );

  for (route, application) in [
    ("ai-agents", Application::AiAgents),
    ("removable-devices", Application::RemovableDevices),
    ("web-apps", Application::WebApps),
    ("projects", Application::Projects),
    ("ssh", Application::Ssh),
    ("wallpapers-app", Application::Wallpapers),
    ("password-generator", Application::PasswordGenerator),
  ] {
    assert_eq!(
      parse(&args(&["appearance", route])).unwrap(),
      Some(InitialRoute::Appearance(
        AppearancePage::ApplicationInterface(application)
      ))
    );
  }

  // Offered only when the independent package is installed.
  assert_eq!(
    parse(&args(&["appearance", "connect"])).is_ok_and(|route| {
      route
        == Some(InitialRoute::Appearance(
          AppearancePage::ApplicationInterface(Application::Connect),
        ))
    }),
    Application::Connect.is_available()
  );
  assert_eq!(
    parse(&args(&["appearance", "backup"])).is_ok_and(|route| {
      route
        == Some(InitialRoute::Appearance(
          AppearancePage::ApplicationInterface(Application::Backup),
        ))
    }),
    Application::Backup.is_available()
  );
  assert_eq!(
    parse(&args(&["appearance", "wellness"])).is_ok_and(|route| {
      route
        == Some(InitialRoute::Appearance(
          AppearancePage::ApplicationInterface(Application::Wellness),
        ))
    }),
    Application::Wellness.is_available()
  );
  assert_eq!(
    parse(&args(&["appearance", "firewall"])).unwrap(),
    Some(InitialRoute::Appearance(
      AppearancePage::ApplicationInterface(Application::Firewall)
    ))
  );

  assert_eq!(
    parse(&args(&["appearance"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::Home))
  );
  assert_eq!(
    parse(&args(&["appearance", "themes"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::Themes))
  );
  assert_eq!(
    parse(&args(&["appearance", "wallpapers"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::Wallpapers))
  );
  assert_eq!(
    parse(&args(&["appearance", "icons"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::Icons))
  );
  assert_eq!(
    parse(&args(&["appearance", "accent"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::Accents))
  );
  assert_eq!(
    parse(&args(&["appearance", "taskbar"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::Taskbar))
  );
  assert_eq!(
    parse(&args(&["appearance", "taskbar-position"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::TaskbarPosition))
  );
  assert_eq!(
    parse(&args(&["appearance", "position"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::TaskbarPosition))
  );
  assert_eq!(
    parse(&args(&["appearance", "taskbar-height"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::TaskbarHeight))
  );
  assert_eq!(
    parse(&args(&["appearance", "taskbar-border"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::TaskbarBorder))
  );
  assert_eq!(
    parse(&args(&["appearance", "taskbar-group"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::Taskbar))
  );
  assert_eq!(
    parse(&args(&["appearance", "utility-group"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::Taskbar))
  );
  assert_eq!(
    parse(&args(&["appearance", "widget-telemetry"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::WidgetTelemetry))
  );
  assert!(parse(&args(&["appearance", "unknown"])).is_err());
}

#[test]
fn parses_the_config_route() {
  assert_eq!(
    parse(&args(&["config"])).unwrap(),
    Some(InitialRoute::Config)
  );
}

#[cfg(feature = "diagnostics")]
#[test]
fn system_doctor_and_legacy_routes_share_all_pages() {
  for route in ["system-doctor", "diagnostics", "diagnostic"] {
    for (selector, page) in [
      ("summary", DiagnosticPage::Home),
      ("services", DiagnosticPage::Services),
      ("boot", DiagnosticPage::Boot),
      ("graphics", DiagnosticPage::Graphics),
      ("network", DiagnosticPage::Network),
      ("audio", DiagnosticPage::Audio),
      ("bluetooth", DiagnosticPage::Bluetooth),
      ("storage", DiagnosticPage::Storage),
      ("packages", DiagnosticPage::Packages),
      ("argvus", DiagnosticPage::Argvus),
    ] {
      assert_eq!(
        parse(&args(&[route, selector])).unwrap(),
        Some(InitialRoute::Diagnostics(page))
      );
    }
  }
}

#[cfg(feature = "printers")]
#[test]
fn printers_route_takes_no_arguments() {
  assert_eq!(
    parse(&args(&["printers"])).unwrap(),
    Some(InitialRoute::Printers)
  );
  assert!(parse(&args(&["printers", "remove", "Office"])).is_err());
}

#[cfg(feature = "snapshot")]
#[test]
fn snapshot_route_has_no_arbitrary_page_or_action_arguments() {
  assert_eq!(
    parse(&args(&["snapshot"])).unwrap(),
    Some(InitialRoute::Snapshot)
  );
  assert!(parse(&args(&["snapshot", "delete", "1"])).is_err());
}

#[cfg(feature = "appearance")]
#[test]
fn hyprland_windows_route_opens_the_wobble_controls() {
  assert_eq!(
    parse(&args(&["hyprland", "animations", "windows"])).unwrap(),
    Some(InitialRoute::Appearance(AppearancePage::AnimationsGroup {
      group: argvus_control_center_appearance::AnimationGroup::Windows
    }))
  );
  assert!(parse(&args(&["hyprland", "animations", "windows", "extra"])).is_err());
}

#[test]
fn shortcut_routes_preserve_the_hub_and_add_create_and_list() {
  for alias in ["shortcuts", "keybindings", "keyboard"] {
    for (suffix, page) in [
      (None, Page::Keybindings),
      (Some("create"), Page::CustomShortcut),
      (Some("list"), Page::AllShortcuts),
    ] {
      let mut arguments = vec![alias.to_owned()];
      if let Some(suffix) = suffix {
        arguments.push(suffix.into());
      }
      assert_eq!(
        parse(&arguments).unwrap(),
        Some(InitialRoute::Settings(page))
      );
    }
    assert!(parse(&args(&[alias, "invalid"])).is_err());
    assert!(parse(&args(&[alias, "create", "extra"])).is_err());
  }
}

#[test]
fn parses_windows_hub_and_dedicated_mode() {
  assert_eq!(
    parse(&args(&["hyprland"])).unwrap(),
    Some(InitialRoute::Hyprland)
  );
  assert_eq!(
    parse(&args(&["hyprland", "windows"])).unwrap(),
    Some(InitialRoute::HyprlandWindows)
  );
  assert_eq!(
    parse(&args(&["hyprland", "windows", "mode"])).unwrap(),
    Some(InitialRoute::Settings(Page::WindowMode))
  );
  assert_eq!(
    parse(&args(&["window-mode"])).unwrap(),
    Some(InitialRoute::Settings(Page::WindowMode))
  );
  assert!(parse(&args(&["hyprland", "windows", "unknown"])).is_err());
  assert!(parse(&args(&["hyprland", "windows", "mode", "extra"])).is_err());
}

#[cfg(all(feature = "apps", feature = "appearance"))]
#[test]
fn windows_routes_preserve_legacy_aliases() {
  assert_eq!(
    parse(&args(&["hyprland", "windows", "rules"])).unwrap(),
    parse(&args(&["window-rules"])).unwrap()
  );
  assert_eq!(
    parse(&args(&["hyprland", "windows", "spaces"])).unwrap(),
    parse(&args(&["appearance", "window-spaces"])).unwrap()
  );
}

#[cfg(feature = "audio")]
#[test]
fn microphone_test_cli_and_search_open_the_same_page() {
  let lang = argvus_i18n::Lang::for_locale("en-US");
  let registry = crate::app::search_catalog::build_search_registry(lang);
  let entry = registry
    .entries()
    .iter()
    .find(|entry| entry.id == "audio.microphone-test")
    .unwrap();
  assert_eq!(entry.category, "Hardware & Connectivity > Audio > Input");
  let route = parse(&["audio".into(), "microphone-test".into()]).unwrap();
  assert!(matches!(
    route,
    Some(InitialRoute::Audio(AudioPage::MicrophoneTest))
  ));
  let mut app = crate::app::App::new(InitialRoute::Home);
  app.open_search_route(&entry.route);
  assert_eq!(app.audio.page, AudioPage::MicrophoneTest);
}
