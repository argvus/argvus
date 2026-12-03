//! Saving, defaults, layout variants and theme application on the store.

use super::*;

#[test]
fn legacy_float_layout_is_normalized_without_changing_geometry() {
  let mut document: ConfigDocument = serde_json::from_value(serde_json::json!({
    "schema_version": CURRENT_SCHEMA_VERSION,
    "layout": {"variant": "float", "window": {"gaps_in": 17}}
  }))
  .unwrap();
  document.migrate_layout_variant();
  document.validate().unwrap();
  assert_eq!(
    document.get("/layout/variant").and_then(Value::as_str),
    Some("spaced")
  );
  assert_eq!(
    document
      .get("/layout/window/gaps_in")
      .and_then(Value::as_i64),
    Some(17)
  );
}

#[test]
fn float_variant_resets_geometry_to_the_documented_float_values() {
  let mut document = ConfigDocument::default();

  reset_layout_geometry(&mut document, "spaced").unwrap();

  assert_eq!(
    document
      .get("/layout/window/gaps_in")
      .and_then(Value::as_i64),
    Some(10)
  );
  assert_eq!(
    document
      .get("/layout/window/gaps_out_top")
      .and_then(Value::as_i64),
    Some(18)
  );
  assert_eq!(
    document
      .get("/layout/taskbar/margin_bottom")
      .and_then(Value::as_i64),
    Some(18)
  );
}

#[test]
fn sticky_variant_resets_taskbar_bottom_margin_to_two() {
  let mut document = ConfigDocument::default();

  reset_layout_geometry(&mut document, "sticky").unwrap();

  assert_eq!(
    document
      .get("/layout/taskbar/margin_bottom")
      .and_then(Value::as_i64),
    Some(2)
  );
}

#[test]
fn save_keeps_previous_valid_configuration_as_backup() {
  let directory = env::temp_dir().join(format!("argvus-config-test-{}-backup", std::process::id()));
  let _ = fs::remove_dir_all(&directory);
  let config_directory = directory.join("argvus");
  let store = ConfigStore {
    path: config_directory.join("config.json"),
    lock_path: config_directory.join(LOCK_FILE),
  };
  let mut first = ConfigDocument::default();
  first
    .set("/appearance/theme", Value::String("argvus-dark".into()))
    .unwrap();
  store.save(&first).unwrap();

  let mut second = first.clone();
  second
    .set("/appearance/theme", Value::String("argvus-light".into()))
    .unwrap();
  store.save(&second).unwrap();

  let backup = fs::read_to_string(config_directory.join("data/backups/config.json.bak")).unwrap();
  let backup_document: ConfigDocument = serde_json::from_str(&backup).unwrap();
  assert_eq!(
    backup_document
      .get("/appearance/theme")
      .and_then(Value::as_str),
    Some("argvus-dark")
  );
  assert_eq!(
    store
      .load()
      .unwrap()
      .get("/appearance/theme")
      .and_then(Value::as_str),
    Some("argvus-light")
  );
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn canonical_update_preserves_unrelated_sections() {
  let directory = env::temp_dir().join(format!(
    "argvus-config-test-{}-preserve",
    std::process::id()
  ));
  let _ = fs::remove_dir_all(&directory);
  let config_directory = directory.join("argvus");
  let store = ConfigStore {
    path: config_directory.join("config.json"),
    lock_path: config_directory.join(LOCK_FILE),
  };

  store
    .update("/power/lock_minutes", Value::Number(15.into()))
    .unwrap();
  store
    .update(
      "/appearance/theme",
      Value::String("argvus-dark-spaced".into()),
    )
    .unwrap();

  let document = store.load().unwrap();
  assert_eq!(
    document.get("/power/lock_minutes"),
    Some(&Value::Number(15.into()))
  );
  assert_eq!(
    document.get("/appearance/theme").and_then(Value::as_str),
    Some("argvus-dark-spaced")
  );
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn new_profiles_receive_effect_defaults_without_overwriting_values() {
  let empty = ConfigDocument::default();
  let path = env::temp_dir().join(format!(
    "argvus-config-defaults-{}.json",
    std::process::id()
  ));
  let _ = fs::remove_file(&path);
  let effective = ConfigDocument::load_effective(&path).unwrap();
  let effects = effective.sections.get("effects").unwrap();
  assert_eq!(effects.get("animations"), Some(&Value::Bool(true)));
  assert_eq!(
    effects.get("transparency_taskbar_value"),
    Some(&Value::Number(50.into()))
  );
  assert_eq!(
    effects.get("transparency_terminal_value"),
    Some(&Value::Number(50.into()))
  );
  assert_eq!(
    effects.get("transparency_launchers_value"),
    Some(&Value::Number(15.into()))
  );
  assert_eq!(
    effects.get("transparency_control-center_value"),
    Some(&Value::Number(15.into()))
  );
  assert_eq!(effects.get("blur_size").and_then(Value::as_f64), Some(6.0));
  assert_eq!(
    effects.get("blur_passes").and_then(Value::as_f64),
    Some(2.0)
  );
  assert_eq!(effects.get("blur_contrast"), Some(&Value::from(0.9)));
  assert!(effects.get("blur_global_value").is_none());
  assert_eq!(
    effects.get("blur_control-center_enabled"),
    Some(&Value::Bool(true))
  );
  for surface in ["taskbar", "control-panel", "terminal", "launchers"] {
    assert!(
      effects.get(format!("blur_{surface}_enabled")).is_none(),
      "obsolete per-surface blur switch must not be seeded"
    );
  }

  let mut existing = empty;
  existing
    .set(
      "/effects/transparency_control-center_value",
      Value::Number(80.into()),
    )
    .unwrap();
  let existing_path = path.with_extension("existing.json");
  fs::write(&existing_path, serde_json::to_vec(&existing).unwrap()).unwrap();
  let preserved = ConfigDocument::load_effective(&existing_path).unwrap();
  assert_eq!(
    preserved.get("/effects/transparency_control-center_value"),
    Some(&Value::Number(80.into()))
  );
  let _ = fs::remove_file(existing_path);
}

#[test]
fn ensure_materializes_defaults_and_preserves_explicit_false_and_zero() {
  let directory = env::temp_dir().join(format!("argvus-config-test-{}-ensure", std::process::id()));
  let _ = fs::remove_dir_all(&directory);
  let config_directory = directory.join("argvus");
  let store = ConfigStore {
    path: config_directory.join("config.json"),
    lock_path: config_directory.join(LOCK_FILE),
  };

  store.ensure().unwrap();
  assert!(store.module_directory().is_dir());
  let document = store.load().unwrap();
  assert_eq!(
    document.get("/appearance/theme").and_then(Value::as_str),
    Some("argvus-dark")
  );
  assert_eq!(
    document.get("/effects/animations"),
    Some(&Value::Bool(true))
  );

  store
    .set_explicit_for_test("/effects/animations", Value::Bool(false))
    .unwrap();
  store
    .set_explicit_for_test(
      "/effects/transparency_terminal_value",
      Value::Number(0.into()),
    )
    .unwrap();
  store.ensure().unwrap();
  let preserved = store.load().unwrap();
  assert_eq!(
    preserved.get("/effects/animations"),
    Some(&Value::Bool(false))
  );
  assert_eq!(
    preserved.get("/effects/transparency_terminal_value"),
    Some(&Value::Number(0.into()))
  );
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn ensure_does_not_replace_malformed_configuration() {
  let directory = env::temp_dir().join(format!(
    "argvus-config-test-{}-malformed",
    std::process::id()
  ));
  let _ = fs::remove_dir_all(&directory);
  let config_directory = directory.join("argvus");
  fs::create_dir_all(&config_directory).unwrap();
  let path = config_directory.join("config.json");
  fs::write(&path, b"{ invalid\n").unwrap();
  let store = ConfigStore {
    path: path.clone(),
    lock_path: config_directory.join(LOCK_FILE),
  };

  assert!(store.ensure().is_err());
  assert_eq!(fs::read_to_string(path).unwrap(), "{ invalid\n");
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn apply_theme_replaces_independent_appearance_overrides() {
  let directory = env::temp_dir().join(format!("argvus-config-test-{}-theme", std::process::id()));
  let _ = fs::remove_dir_all(&directory);
  let config_directory = directory.join("argvus");
  let store = ConfigStore {
    path: config_directory.join("config.json"),
    lock_path: config_directory.join(LOCK_FILE),
  };
  store.ensure().unwrap();
  let mut patch = Map::new();
  patch.insert("/appearance/accent".into(), Value::String("#ABCDEF".into()));
  patch.insert("/appearance/accent_custom".into(), Value::Bool(true));
  patch.insert(
    "/appearance/wallpaper".into(),
    Value::String("/tmp/custom.jxl".into()),
  );
  patch.insert("/appearance/wallpaper_custom".into(), Value::Bool(true));
  patch.insert(
    "/appearance/icon_theme".into(),
    Value::String("User Icons".into()),
  );
  patch.insert("/effects/animations".into(), Value::Bool(false));
  patch.insert("/effects/high_contrast".into(), Value::Bool(true));
  patch.insert("/fonts/legacy".into(), Value::String("User Font".into()));
  patch.insert(
    "/taskbar/workspaces/presentation".into(),
    Value::String("app-icons".into()),
  );
  store.patch(&patch).unwrap();
  store
    .apply_theme(
      "universe",
      Some("#EEEEEE"),
      Some("dark"),
      Some("/usr/share/backgrounds/universe.jxl"),
      false,
      false,
    )
    .unwrap();
  let document = store.load().unwrap();
  assert_eq!(
    document.get("/appearance/theme").and_then(Value::as_str),
    Some("universe")
  );
  assert_eq!(
    document.get("/layout/variant").and_then(Value::as_str),
    Some("sticky")
  );
  assert_eq!(
    document
      .get("/layout/window/gaps_in")
      .and_then(Value::as_i64),
    Some(2)
  );
  assert_eq!(
    document
      .get("/layout/window/rounded")
      .and_then(Value::as_bool),
    Some(false)
  );
  assert_eq!(
    document
      .get("/layout/taskbar/margin_bottom")
      .and_then(Value::as_i64),
    Some(2)
  );
  assert_eq!(
    document.get("/appearance/accent").and_then(Value::as_str),
    Some("#EEEEEE")
  );
  assert_eq!(
    document
      .get("/appearance/accent_custom")
      .and_then(Value::as_bool),
    Some(false)
  );
  assert_eq!(
    document
      .get("/appearance/wallpaper")
      .and_then(Value::as_str),
    Some("/usr/share/backgrounds/universe.jxl")
  );
  assert_eq!(
    document
      .get("/appearance/wallpaper_custom")
      .and_then(Value::as_bool),
    Some(false)
  );
  assert_eq!(
    document
      .get("/appearance/icon_theme")
      .and_then(Value::as_str),
    Some("")
  );
  assert_eq!(
    document.get("/effects/animations").and_then(Value::as_bool),
    Some(true)
  );
  assert_eq!(
    document
      .get("/effects/high_contrast")
      .and_then(Value::as_bool),
    Some(true)
  );
  assert_ne!(
    document.get("/fonts/legacy").and_then(Value::as_str),
    Some("User Font")
  );
  assert_eq!(
    document
      .get("/taskbar/workspaces/presentation")
      .and_then(Value::as_str),
    Some("labels")
  );
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn apply_theme_resets_custom_accent_even_without_legacy_reset_flags() {
  let directory = env::temp_dir().join(format!(
    "argvus-config-test-{}-accent-reset",
    std::process::id()
  ));
  let _ = fs::remove_dir_all(&directory);
  let config_directory = directory.join("argvus");
  let store = ConfigStore {
    path: config_directory.join("config.json"),
    lock_path: config_directory.join(LOCK_FILE),
  };
  store.ensure().unwrap();
  let mut patch = Map::new();
  patch.insert("/appearance/accent".into(), Value::String("#ABCDEF".into()));
  patch.insert("/appearance/accent_custom".into(), Value::Bool(true));
  store.patch(&patch).unwrap();

  // Theme selection always gives ownership back to the theme.
  store
    .apply_theme(
      "universe",
      Some("#EEEEEE"),
      Some("dark"),
      None,
      false,
      false,
    )
    .unwrap();
  let document = store.load().unwrap();
  assert_eq!(
    document.get("/appearance/accent").and_then(Value::as_str),
    Some("#EEEEEE")
  );
  assert_eq!(
    document
      .get("/appearance/accent_custom")
      .and_then(Value::as_bool),
    Some(false)
  );

  // Selecting an official theme clears the override so the theme wins.
  store
    .apply_theme("dracula", Some("#AAAAAA"), Some("dark"), None, false, true)
    .unwrap();
  let document = store.load().unwrap();
  assert_eq!(
    document.get("/appearance/accent").and_then(Value::as_str),
    Some("#AAAAAA")
  );
  assert_eq!(
    document
      .get("/appearance/accent_custom")
      .and_then(Value::as_bool),
    Some(false)
  );
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn apply_theme_restores_exported_profile_but_keeps_the_active_mode() {
  let directory = env::temp_dir().join(format!(
    "argvus-config-test-{}-theme-profile",
    std::process::id()
  ));
  let _ = fs::remove_dir_all(&directory);
  let config_directory = directory.join("argvus");
  let store = ConfigStore {
    path: config_directory.join("config.json"),
    lock_path: config_directory.join(LOCK_FILE),
  };
  store.ensure().unwrap();
  store
    .modify(|doc| {
      doc.set("/taskbar/shape/height", Value::from(36))?;
      doc.set("/appearance/application_interfaces/launcher", "tui".into())?;
      doc.set(password_generator::INTERFACE_POINTER, "tui".into())
    })
    .unwrap();
  store.apply_layout_variant("spaced").unwrap();

  let mut sections = BTreeMap::new();
  sections.insert(
    "layout".into(),
    serde_json::json!({
      "variant": "sticky",
      "window": { "gaps_in": 17, "border_size": 3, "rounded": true, "rounding": 8 },
      "taskbar": { "margin_top": 12, "margin_bottom": 12 }
    }),
  );
  sections.insert("effects".into(), serde_json::json!({ "animations": false }));
  sections.insert(
    "appearance".into(),
    serde_json::json!({
      "theme": "wrong-theme",
      "accent": "#BADBAD",
      "wallpaper_custom": true,
      "icon_theme": "Custom Icons",
      "application_interfaces": { "launcher": "gui" },
      "password_generator_interface": "gtk"
    }),
  );
  sections.insert(
    "fonts".into(),
    serde_json::json!({ "legacy": "Exported Font" }),
  );
  sections.insert(
    "taskbar".into(),
    serde_json::json!({ "shape": { "height": 28 }, "workspaces": { "presentation": "app-icons" } }),
  );
  let profile = ConfigDocument {
    schema_version: CURRENT_SCHEMA_VERSION,
    sections,
  };
  store
    .apply_theme_with_profile(
      "my-theme",
      Some("#AABBCC"),
      Some("dark"),
      Some("/theme/wallpaper.png"),
      Some(&profile),
    )
    .unwrap();
  let document = store.load().unwrap();
  assert_eq!(
    document
      .get("/appearance/application_interfaces/launcher")
      .and_then(Value::as_str),
    Some("tui")
  );
  assert_eq!(
    password_generator::Interface::from_document(&document),
    password_generator::Interface::Tui
  );
  assert_eq!(
    document.get("/taskbar/shape/height"),
    Some(&Value::from(36))
  );
  assert_eq!(
    document.get("/layout/variant").and_then(Value::as_str),
    Some("spaced")
  );
  assert_eq!(
    document.get("/appearance/theme").and_then(Value::as_str),
    Some("my-theme")
  );
  assert_eq!(
    document
      .get("/layout/window/gaps_in")
      .and_then(Value::as_i64),
    Some(17)
  );
  assert_eq!(
    document
      .get("/layout/window/border_size")
      .and_then(Value::as_i64),
    Some(3)
  );
  assert_eq!(
    document.get("/effects/animations").and_then(Value::as_bool),
    Some(false)
  );
  assert_eq!(
    document
      .get("/appearance/icon_theme")
      .and_then(Value::as_str),
    Some("Custom Icons")
  );
  assert_eq!(
    document.get("/fonts/legacy").and_then(Value::as_str),
    Some("Exported Font")
  );
  assert_eq!(
    document
      .get("/taskbar/workspaces/presentation")
      .and_then(Value::as_str),
    Some("app-icons")
  );
  assert_eq!(
    document.get("/appearance/accent").and_then(Value::as_str),
    Some("#AABBCC")
  );
  store
    .apply_theme_with_profile_and_mode_geometry(
      "my-theme",
      Some("#AABBCC"),
      Some("dark"),
      Some("/theme/wallpaper.png"),
      Some(&profile),
      true,
    )
    .unwrap();
  let document = store.load().unwrap();
  assert_eq!(
    document.get("/taskbar/shape/height"),
    Some(&Value::from(36))
  );
  assert_eq!(
    document
      .get("/layout/window/gaps_in")
      .and_then(Value::as_i64),
    Some(10),
    "Spaced mode geometry overrides the theme profile"
  );
  assert_eq!(
    document
      .get("/layout/taskbar/margin_bottom")
      .and_then(Value::as_i64),
    Some(18),
    "Spaced taskbar geometry overrides the theme profile"
  );
  assert_eq!(
    document.get("/effects/animations").and_then(Value::as_bool),
    Some(false),
    "non-geometric profile values still apply during a mode switch"
  );
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn mode_geometry_and_final_edge_survive_theme_reapplication() {
  let directory = env::temp_dir().join(format!("argvus-preset-edge-{}", std::process::id()));
  let store = ConfigStore::at(&directory);
  let wallpaper = "/custom/current-wallpaper.png";
  store
    .update("/appearance/wallpaper", wallpaper.into())
    .unwrap();
  store
    .update("/appearance/wallpaper_custom", true.into())
    .unwrap();
  for variant in ["sticky", "spaced"] {
    for position in ["top", "bottom"] {
      let selected = store
        .apply_layout_preset_geometry(variant, position)
        .unwrap();
      assert_eq!(
        selected
          .get("/layout/taskbar/position")
          .and_then(Value::as_str),
        Some(position)
      );
      let applied = store
        .apply_theme_with_profile_and_mode_geometry(
          "argvus-dark",
          None,
          None,
          Some("/theme/default.png"),
          None,
          true,
        )
        .unwrap();
      assert_eq!(
        applied
          .get("/layout/taskbar/position")
          .and_then(Value::as_str),
        Some(position)
      );
      assert_eq!(
        applied.get("/layout/variant").and_then(Value::as_str),
        Some(variant)
      );
      assert_eq!(
        applied.get("/appearance/wallpaper").and_then(Value::as_str),
        Some(wallpaper)
      );
      assert_eq!(
        applied
          .get("/appearance/wallpaper_custom")
          .and_then(Value::as_bool),
        Some(true)
      );
    }
  }
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn dock_pins_restore_in_order_and_reject_invalid_updates() {
  let directory = env::temp_dir().join(format!("argvus-dock-pins-{}", std::process::id()));
  let pins = serde_json::json!(["org.example.Editor", "browser"]);
  let store = ConfigStore::at(&directory);
  store.update("/dock/pins", pins.clone()).unwrap();
  assert!(
    store
      .update("/dock/pins", serde_json::json!(["browser", "browser"]))
      .is_err()
  );
  assert!(
    store
      .update("/dock/pins", serde_json::json!(["../browser"]))
      .is_err()
  );
  store
    .update("/dock/all_workspaces", serde_json::json!(false))
    .unwrap();
  store
    .update(
      "/dock/cross_workspace_activation",
      serde_json::json!("move"),
    )
    .unwrap();
  assert!(
    store
      .update(
        "/dock/cross_workspace_activation",
        serde_json::json!("invalid")
      )
      .is_err()
  );
  let reopened = ConfigStore::at(&directory);
  assert_eq!(
    reopened.load_effective().unwrap().get("/dock/pins"),
    Some(&pins)
  );
  let effective = reopened.load_effective().unwrap();
  assert_eq!(
    effective.get("/dock/all_workspaces"),
    Some(&serde_json::json!(false))
  );
  assert_eq!(
    effective.get("/dock/cross_workspace_activation"),
    Some(&serde_json::json!("move"))
  );
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn calendar_database_does_not_hide_legacy_config() {
  let root = env::temp_dir().join(format!("argvus-config-calendar-{}", std::process::id()));
  let store = ConfigStore::at(&root);
  fs::create_dir_all(&store.path).unwrap();
  fs::write(store.path.join("calendar-events.db"), b"calendar data").unwrap();
  fs::write(
    root.join("argvus/config.json"),
    serde_json::json!({
      "schema_version": CURRENT_SCHEMA_VERSION,
      "layout": {"variant": "spaced"}
    })
    .to_string(),
  )
  .unwrap();
  assert_eq!(
    store
      .load()
      .unwrap()
      .get("/layout/variant")
      .and_then(Value::as_str),
    Some("spaced")
  );
  fs::remove_dir_all(root).unwrap();
}
