//! Validation of animation, taskbar, font and accent values, and pointer lookups.

use super::*;

#[test]
fn animation_settings_accept_hyprland_values_and_refuse_the_rest() {
  assert!(validate_animation_setting("animation_opening_style", &Value::from("gnomed")).is_ok());
  assert!(validate_animation_setting("animation_opening_style", &Value::from("wobble")).is_err());
  assert!(validate_animation_setting("animation_opening_style", &Value::from("fade")).is_err());
  assert!(
    validate_animation_setting("animation_opening_style", &Value::from("slidefade")).is_err()
  );
  assert!(
    validate_animation_setting("animation_workspace_in_style", &Value::from("popin")).is_err()
  );
  assert!(validate_animation_setting("animation_workspace_in_style", &Value::from("fade")).is_ok());
  assert!(validate_animation_setting("animation_layers_in_style", &Value::from("gnomed")).is_err());
  assert!(
    validate_animation_setting("animation_layers_in_style", &Value::from("slidefade")).is_err()
  );
  assert!(validate_animation_setting("animation_layers_out_style", &Value::from("popin")).is_ok());
  assert!(validate_animation_setting("animation_fade_curve", &Value::from("ease_out")).is_ok());
  assert!(validate_animation_setting("animation_fade_curve", &Value::from("ease-out")).is_err());
  assert!(validate_animation_setting("animation_opening_speed", &Value::from(5)).is_ok());
  assert!(validate_animation_setting("animation_opening_speed", &Value::from(11)).is_err());
  assert!(validate_animation_setting("animation_opening_speed", &Value::from(4.79)).is_ok());
  assert!(validate_animation_setting("animation_opening_popin", &Value::from(85)).is_ok());
  assert!(validate_animation_setting("animation_moving_enabled", &Value::Bool(false)).is_ok());
  assert!(validate_animation_setting("animation_moving_enabled", &Value::from(1)).is_err());
  assert!(validate_animation_setting("animation_bezier_y1", &Value::from(-1.0)).is_ok());
  assert!(validate_animation_setting("animation_bezier_y1", &Value::from(-1.5)).is_err());
  assert!(validate_animation_setting("animation_bezier_y2", &Value::from(2.5)).is_err());
  assert!(validate_animation_setting("animation_bezier_x1", &Value::from(-0.1)).is_err());
  assert!(validate_animation_setting("animation_spring_mass", &Value::from(0.2)).is_err());
  assert!(validate_animation_setting("animation_spring_stiffness", &Value::from(238.119)).is_ok());
  assert!(validate_animation_setting("animation_unknown", &Value::from(1)).is_err());
}

#[test]
fn stored_animation_values_are_migrated_before_validation() {
  let mut document = ConfigDocument::default();
  document.sections.insert(
    "effects".into(),
    serde_json::json!({
      "animation_layers_speed": 3.81,
      "animation_switching_style": "fade",
      "animation_opening_style": "slidefade",
      "animation_layers_in_style": "fade",
      "animation_bezier_y1": 2.5,
      "animation_bezier_y2": 0.5,
    }),
  );
  document.migrate_animation_settings();
  let effects = document.sections["effects"].as_object().unwrap();
  assert!(!effects.contains_key("animation_layers_speed"));
  assert!(!effects.contains_key("animation_switching_style"));
  assert!(!effects.contains_key("animation_opening_style"));
  assert_eq!(effects["animation_layers_in_style"], "fade");
  assert_eq!(effects["animation_bezier_y1"], 2.0);
  assert_eq!(effects["animation_bezier_y2"], 0.5);
  assert!(document.validate().is_ok());
}

#[test]
fn defaults_report_nested_values_that_are_not_objects() {
  for (section, value, path) in [
    (
      "layout",
      serde_json::json!({ "taskbar": 5 }),
      "layout.taskbar",
    ),
    (
      "taskbar",
      serde_json::json!({ "icons": "x" }),
      "taskbar.icons",
    ),
    (
      "taskbar",
      serde_json::json!({ "icons": { "utilities": [] } }),
      "taskbar.icons.utilities",
    ),
    (
      "hyprland",
      serde_json::json!({ "input": { "mouse": 1 } }),
      "hyprland.input.mouse",
    ),
  ] {
    let mut document = ConfigDocument::default();
    document.sections.insert(section.to_owned(), value);
    let error = apply_defaults(&mut document).unwrap_err();
    assert!(error.to_string().contains(path), "{path}: {error}");
  }
  let mut document = ConfigDocument::default();
  apply_defaults(&mut document).unwrap();
  assert_eq!(
    document.get("/taskbar/icons/focus_enabled"),
    Some(&Value::Bool(true))
  );
  assert_eq!(
    document.get("/taskbar/workspaces/presentation"),
    Some(&Value::String("labels".into()))
  );
  assert_eq!(
    document.get("/taskbar/icons/tray_enabled"),
    Some(&Value::Bool(true))
  );
  assert_eq!(
    document.get("/taskbar/icons/mode_enabled"),
    Some(&Value::Bool(false))
  );
  assert_eq!(
    document.get("/taskbar/icons/wellness_enabled"),
    Some(&Value::Bool(false))
  );
  let mut enabled = ConfigDocument::default();
  enabled
    .set("/taskbar/icons/mode_enabled", Value::Bool(true))
    .unwrap();
  apply_defaults(&mut enabled).unwrap();
  assert_eq!(
    enabled.get("/taskbar/icons/mode_enabled"),
    Some(&Value::Bool(true))
  );
  let mut disabled = ConfigDocument::default();
  disabled
    .set("/taskbar/icons/focus_enabled", Value::Bool(false))
    .unwrap();
  apply_defaults(&mut disabled).unwrap();
  assert_eq!(
    disabled.get("/taskbar/icons/focus_enabled"),
    Some(&Value::Bool(false))
  );
  assert!(
    document
      .get("/layout/taskbar")
      .is_some_and(Value::is_object)
  );
  assert_eq!(
    document.get("/layout/taskbar/margin_bottom"),
    Some(&Value::from(2))
  );

  let mut float = ConfigDocument::default();
  float
    .set("/layout/variant", Value::String("spaced".into()))
    .unwrap();
  apply_defaults(&mut float).unwrap();
  assert_eq!(
    float.get("/layout/taskbar/margin_bottom"),
    Some(&Value::from(18))
  );

  let mut customized = ConfigDocument::default();
  customized
    .set("/layout/taskbar/margin_bottom", Value::from(0))
    .unwrap();
  apply_defaults(&mut customized).unwrap();
  assert_eq!(
    customized.get("/layout/taskbar/margin_bottom"),
    Some(&Value::from(0)),
    "defaults must preserve explicit user margins"
  );
}

#[test]
fn taskbar_workspace_presentation_and_module_visibility_are_validated() {
  for presentation in ["labels", "app-icons"] {
    let mut document = ConfigDocument::default();
    document
      .set(
        "/taskbar/workspaces/presentation",
        Value::String(presentation.into()),
      )
      .unwrap();
    document.validate().unwrap();
  }
  for value in [Value::String("unknown".into()), Value::Bool(true)] {
    let mut document = ConfigDocument::default();
    let error = document
      .set("/taskbar/workspaces/presentation", value)
      .and_then(|()| document.validate())
      .unwrap_err();
    assert!(
      error
        .to_string()
        .contains("taskbar.workspaces.presentation")
    );
  }
  let mut invalid_module = ConfigDocument::default();
  let error = invalid_module
    .set("/taskbar/icons/tray_enabled", Value::String("yes".into()))
    .and_then(|()| invalid_module.validate())
    .unwrap_err();
  assert!(error.to_string().contains("tray_enabled"));
}

#[test]
fn taskbar_position_accepts_only_horizontal_edges() {
  for position in ["top", "bottom"] {
    let mut document = ConfigDocument::default();
    document
      .set("/layout/taskbar/position", Value::String(position.into()))
      .unwrap();
    document.validate().unwrap();
  }
  for position in ["left", "right"] {
    let mut document = ConfigDocument::default();
    let error = document
      .set("/layout/taskbar/position", Value::String(position.into()))
      .and_then(|()| document.validate())
      .unwrap_err();
    assert!(error.to_string().contains("layout.taskbar.position"));
  }
}

#[test]
fn taskbar_defaults_to_24_pixels_and_accepts_only_offered_sizes() {
  let mut document = ConfigDocument::default();
  apply_defaults(&mut document).unwrap();
  assert_eq!(
    document.get("/taskbar/shape/height"),
    Some(&Value::from(24))
  );
  assert_eq!(
    document.get("/taskbar/shape/border_width"),
    Some(&Value::Null)
  );
  document.validate().unwrap();

  document
    .set("/taskbar/shape/height", Value::from(36))
    .unwrap();
  document
    .set("/taskbar/shape/border_width", Value::from(0))
    .unwrap();
  document.validate().unwrap();

  for (pointer, value) in [
    ("/taskbar/shape/height", Value::from(30)),
    ("/taskbar/shape/border_width", Value::from(4)),
    ("/taskbar/shape/height", Value::from("36")),
  ] {
    let mut invalid = document.clone();
    let error = invalid
      .set(pointer, value)
      .and_then(|()| invalid.validate())
      .unwrap_err();
    assert!(
      error.to_string().contains("taskbar.shape"),
      "{pointer}: {error}"
    );
  }
}

#[test]
fn get_resolves_array_index_pointers() {
  let mut document = ConfigDocument::default();
  document.sections.insert(
    "projects".to_owned(),
    serde_json::json!({ "roots": ["~/Projects", "~/Work"] }),
  );
  assert_eq!(
    document.get("/projects/roots/0"),
    Some(&Value::String("~/Projects".to_owned()))
  );
  assert_eq!(
    document.get("/projects/roots/1"),
    Some(&Value::String("~/Work".to_owned()))
  );
  assert_eq!(document.get("/projects/roots/2"), None);
  assert_eq!(document.get("/projects/roots/x"), None);
}

#[test]
fn updates_nested_values_and_validates_accent() {
  let mut document = ConfigDocument::default();
  document
    .set("/appearance/accent", Value::String("#AABBCC".into()))
    .unwrap();
  assert_eq!(
    document.get("/appearance/accent").and_then(Value::as_str),
    Some("#AABBCC")
  );
  assert!(
    document
      .set("/appearance/accent", Value::String("bad".into()))
      .is_err()
  );
}

#[test]
fn scope_contains_only_requested_sections() {
  let mut document = ConfigDocument::default();
  document
    .set("/appearance/theme", Value::String("argvus-dark".into()))
    .unwrap();
  document
    .set("/default_apps/browser", Value::String("firefox".into()))
    .unwrap();
  let scoped = document.scoped(ConfigScope::Appearance);
  assert!(scoped.sections.contains_key("appearance"));
  assert!(!scoped.sections.contains_key("defaults"));
}

#[test]
fn validates_structured_font_ranges() {
  let mut document = ConfigDocument::default();
  document
    .set(
      "/fonts/targets/apps",
      serde_json::json!({
          "family": "IBM Plex Mono",
          "style": "Regular",
          "size": 14
      }),
    )
    .unwrap();
  assert!(
    document
      .set("/fonts/rendering/dpi", Value::Number(300.into()))
      .is_err()
  );
}

#[test]
fn language_is_no_longer_a_writable_config_setting() {
  let mut document = ConfigDocument::default();
  for (pointer, value) in [
    ("/session/language", serde_json::json!("pt-BR")),
    ("/session", serde_json::json!({"language": "pt-BR"})),
  ] {
    let error = document.set(pointer, value).unwrap_err().to_string();
    assert!(error.contains("locale.conf"));
    assert!(document.get("/session/language").is_none());
  }
  document
    .sections
    .insert("session".into(), serde_json::json!({"language": "pt-BR"}));
  assert!(document.validate().is_ok(), "old documents remain loadable");
  document
    .set("/appearance/theme", serde_json::json!("argvus-dark"))
    .unwrap();
}

#[test]
fn wobble_validates_types_and_released_hyprland_bounds() {
  for (key, valid, invalid) in [
    ("wobble_enabled", Value::Bool(true), Value::from(1)),
    ("wobble_stiffness", Value::from(0.0001), Value::from(0)),
    ("wobble_damping", Value::from(0), Value::from(-1)),
    ("wobble_mass", Value::from(1000), Value::from(1001)),
    ("wobble_intensity", Value::from(2), Value::from(3)),
    ("wobble_mesh", Value::from(32), Value::from(8.5)),
  ] {
    let mut document = ConfigDocument::default();
    document.set(&format!("/effects/{key}"), valid).unwrap();
    assert!(document.validate().is_ok(), "{key}");
    assert!(
      document.set(&format!("/effects/{key}"), invalid).is_err(),
      "{key}"
    );
    assert_eq!(
      document
        .set(&format!("/effects/{key}"), Value::Bool(false))
        .is_ok(),
      key == "wobble_enabled",
      "{key}"
    );
  }
}

#[test]
fn wobble_defaults_preserve_existing_choices() {
  let mut document = ConfigDocument::default();
  document
    .set("/effects/wobble_enabled", Value::Bool(true))
    .unwrap();
  document
    .set("/effects/wobble_mesh", Value::from(16))
    .unwrap();
  apply_defaults(&mut document).unwrap();
  assert_eq!(
    document.get("/effects/wobble_enabled"),
    Some(&Value::Bool(true))
  );
  assert_eq!(document.get("/effects/wobble_mesh"), Some(&Value::from(16)));
  assert_eq!(
    document.get("/effects/wobble_stiffness"),
    Some(&Value::from(100))
  );
}

#[test]
fn launcher_rejects_unknown_sources_duplicate_order_and_relative_paths() {
  for value in [
    serde_json::json!({"sources":["applications","applications"]}),
    serde_json::json!({"sources":["shell"]}),
    serde_json::json!({"roots":["relative"]}),
    serde_json::json!({"index_enabled":"yes"}),
  ] {
    let mut document = ConfigDocument::default();
    assert!(document.set("/launcher", value).is_err());
  }
}

#[test]
fn launcher_accepts_exactly_the_three_display_modes() {
  for mode in ["classic", "windowed_grid", "fullscreen_grid"] {
    let mut document = ConfigDocument::default();
    document
      .set("/launcher", serde_json::json!({"display_mode": mode}))
      .unwrap();
    document.validate().unwrap();
  }
  for value in [
    serde_json::json!({"display_mode": "windowed_list"}),
    serde_json::json!({"display_mode": ""}),
    serde_json::json!({"display_mode": 1}),
  ] {
    let mut document = ConfigDocument::default();
    assert!(document.set("/launcher", value).is_err());
  }
}

#[test]
fn missing_display_mode_defaults_to_classic() {
  let mut document = ConfigDocument::default();
  apply_defaults(&mut document).unwrap();
  assert_eq!(
    document.get("/launcher/display_mode"),
    Some(&Value::from("classic"))
  );
}

#[test]
fn fresh_installation_display_mode_comes_from_packaged_defaults() {
  let packaged: Value =
    serde_json::from_str(include_str!("../usr/share/argvus/config/launcher.json")).unwrap();
  assert_eq!(
    packaged.get("display_mode"),
    Some(&Value::from("windowed_grid"))
  );
}

#[test]
fn fresh_installation_indexes_home_files_by_default() {
  let packaged: Value =
    serde_json::from_str(include_str!("../usr/share/argvus/config/launcher.json")).unwrap();
  assert_eq!(packaged.get("index_enabled"), Some(&Value::from(true)));
  assert_eq!(
    packaged.get("roots"),
    Some(&Value::from(Vec::<String>::new()))
  );
}

#[test]
fn password_generator_interface_defaults_and_validates_choices() {
  use crate::password_generator::{INTERFACE_POINTER, Interface};

  let mut document = ConfigDocument::default();
  assert_eq!(Interface::from_document(&document), Interface::Tui);
  apply_defaults(&mut document).unwrap();
  assert_eq!(
    document.get(INTERFACE_POINTER).and_then(Value::as_str),
    Some("tui")
  );

  document.set(INTERFACE_POINTER, "gtk".into()).unwrap();
  document.validate().unwrap();
  assert_eq!(Interface::from_document(&document), Interface::Gtk);

  let error = document
    .set(INTERFACE_POINTER, "invalid".into())
    .unwrap_err();
  assert!(error.to_string().contains("password_generator_interface"));
}

#[test]
fn application_interfaces_accept_unknown_applications_but_only_gui_or_tui() {
  let mut document = ConfigDocument::default();
  document
    .set("/appearance/application_interfaces/connect", "gui".into())
    .unwrap();
  // A name added by a newer ARGVUS must not make an older command refuse
  // the whole configuration.
  document
    .set(
      "/appearance/application_interfaces/future_app_2",
      "tui".into(),
    )
    .unwrap();
  document.validate().unwrap();

  for (pointer, value) in [
    (
      "/appearance/application_interfaces/launcher",
      Value::from("x"),
    ),
    (
      "/appearance/application_interfaces/launcher",
      Value::from(1),
    ),
    (
      "/appearance/application_interfaces/Bad-Name",
      Value::from("gui"),
    ),
    ("/appearance/application_interfaces", Value::from("gui")),
  ] {
    let mut candidate = document.clone();
    let error = candidate.set(pointer, value).unwrap_err();
    assert!(
      error.to_string().contains("application_interfaces"),
      "{pointer}: {error}"
    );
  }
}
