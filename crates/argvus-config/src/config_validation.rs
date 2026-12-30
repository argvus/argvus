//! Validation of each configuration section and the allowed values of effects and animations.

use super::*;

pub(super) fn validate_appearance(document: &ConfigDocument) -> ConfigResult<()> {
  let Some(appearance) = document.sections.get("appearance") else {
    return Ok(());
  };
  let object = appearance.as_object().expect("validated section object");
  if let Some(theme) = object.get("theme")
    && theme.as_str().is_none_or(|value| value.trim().is_empty())
  {
    return Err(ConfigError::Invalid(
      "appearance.theme must be a non-empty string".into(),
    ));
  }
  if let Some(accent) = object.get("accent") {
    let valid = accent.as_str().is_some_and(|value| {
      let value = value.strip_prefix('#').unwrap_or(value);
      value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
    });
    if !valid {
      return Err(ConfigError::Invalid(
        "appearance.accent must be #RRGGBB".into(),
      ));
    }
  }
  if let Some(accent_custom) = object.get("accent_custom")
    && !accent_custom.is_boolean()
  {
    return Err(ConfigError::Invalid(
      "appearance.accent_custom must be a boolean".into(),
    ));
  }
  if object
    .get("wallpaper_custom")
    .is_some_and(|value| !value.is_boolean())
  {
    return Err(ConfigError::Invalid(
      "appearance.wallpaper_custom must be a boolean".to_owned(),
    ));
  }
  if let Some(mode) = object.get("gtk_mode")
    && !mode
      .as_str()
      .is_some_and(|value| matches!(value, "light" | "dark" | "auto" | "sticky"))
  {
    return Err(ConfigError::Invalid(
      "appearance.gtk_mode is invalid".into(),
    ));
  }
  // Application names stay open: commands built from an older `argvus-config`,
  // such as ARGVUS Ferret, must still load a configuration that names an
  // application added later. Each reader only looks up the names it knows.
  if let Some(interfaces) = object.get("application_interfaces") {
    let valid = interfaces.as_object().is_some_and(|interfaces| {
      interfaces.iter().all(|(app, interface)| {
        is_application_name(app) && matches!(interface.as_str(), Some("gui" | "tui"))
      })
    });
    if !valid {
      return Err(ConfigError::Invalid(
        "appearance.application_interfaces is invalid".into(),
      ));
    }
  }
  if let Some(value) = document.get(password_generator::INTERFACE_POINTER)
    && value
      .as_str()
      .and_then(password_generator::Interface::parse)
      .is_none()
  {
    return Err(ConfigError::Invalid(
      "appearance.password_generator_interface must be tui or gtk".into(),
    ));
  }
  if let Some(icon_theme) = object.get("icon_theme") {
    let valid = icon_theme.as_str().is_some_and(|value| {
      value.len() <= 128 && value != "." && value != ".." && !value.contains(['/', '\0'])
    });
    if !valid {
      return Err(ConfigError::Invalid(
        "appearance.icon_theme must be a plain icon theme name".into(),
      ));
    }
  }
  Ok(())
}

/// Whether `name` can key `appearance.application_interfaces`: a short
/// identifier of lowercase ASCII letters, digits and underscores.
fn is_application_name(name: &str) -> bool {
  (1..=64).contains(&name.len())
    && name
      .bytes()
      .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

pub(super) fn validate_layout(document: &ConfigDocument) -> ConfigResult<()> {
  validate_numeric_section(document, "layout", 0, 100)?;
  if let Some(position) = document.get("/layout/taskbar/position")
    && !position
      .as_str()
      .is_some_and(|value| matches!(value, "top" | "bottom"))
  {
    return Err(ConfigError::Invalid(
      "layout.taskbar.position must be top or bottom".into(),
    ));
  }
  if let Some(variant) = document
    .get(json_pointers::LAYOUT_VARIANT)
    .and_then(Value::as_str)
    && !matches!(variant, "sticky" | "spaced")
  {
    return Err(ConfigError::Invalid(
      "layout.variant must be sticky or spaced".into(),
    ));
  }
  Ok(())
}

/// Hyprland blur parameters stored under `effects`. Each entry is the key, the
/// inclusive range accepted by the schema and whether it must be an integer.
pub(super) const BLUR_SETTINGS: [(&str, f64, f64, bool); 7] = [
  ("blur_size", 1.0, 64.0, true),
  ("blur_passes", 1.0, 8.0, true),
  ("blur_brightness", 0.0, 2.0, false),
  ("blur_noise", 0.0, 1.0, false),
  ("blur_contrast", 0.0, 2.0, false),
  ("blur_vibrancy", 0.0, 1.0, false),
  ("blur_vibrancy_darkness", 0.0, 1.0, false),
];

/// Defaults written into new profiles. They match Hyprland's blur parameters
/// as shown in the Control Center and must stay in sync with `effects.json`.
pub(super) const BLUR_SETTINGS_DEFAULTS: [(&str, f64); 7] = [
  ("blur_size", 6.0),
  ("blur_passes", 2.0),
  ("blur_brightness", 1.0),
  ("blur_noise", 0.0),
  ("blur_contrast", 0.9),
  ("blur_vibrancy", 0.1),
  ("blur_vibrancy_darkness", 0.0),
];

/// Window shadow parameters stored under `effects`, in the same format as
/// [`BLUR_SETTINGS`]. `shadow_enabled`, `shadow_sharp` and the color are checked
/// separately: a boolean needs no bounds and the color is a string.
pub(super) const SHADOW_SETTINGS: [(&str, f64, f64, bool); 5] = [
  ("shadow_range", 0.0, 100.0, true),
  ("shadow_render_power", 1.0, 4.0, true),
  ("shadow_offset_x", -100.0, 100.0, true),
  ("shadow_offset_y", -100.0, 100.0, true),
  ("shadow_scale", 0.0, 1.0, false),
];

/// Defaults written into new profiles for the window shadow. The color is
/// empty, which means "follow the accent of the active theme": argvus-hyprland
/// then appends the `99` alpha to that accent.
pub(super) const SHADOW_SETTINGS_DEFAULTS: [(&str, f64); 5] = [
  ("shadow_range", 6.0),
  ("shadow_render_power", 4.0),
  ("shadow_offset_x", 0.0),
  ("shadow_offset_y", 0.0),
  ("shadow_scale", 1.0),
];

/// Styles that render on the window open/close leaves in Hyprland 0.56.2. The
/// compositor accepts `slidefade`, `slidevert` and `slidefadevert` here too, but
/// it draws them as pop-in, so they are not offered.
pub(super) const WINDOW_ANIMATION_STYLES: [&str; 3] = ["slide", "popin", "gnomed"];

/// Styles that render on the layer leaves in Hyprland 0.56.2. Slide variants
/// other than `slide` are drawn as a plain slide, so they are not offered.
pub(super) const LAYER_ANIMATION_STYLES: [&str; 3] = ["slide", "popin", "fade"];

/// Keys of the `layers` and `switching` animation leaves that were removed. Hyprland
/// reads neither leaf directly (only their `In`/`Out` children), so their values
/// had no effect.
pub(super) const RETIRED_ANIMATION_KEYS: [&str; 6] = [
  "animation_layers_enabled",
  "animation_layers_speed",
  "animation_layers_curve",
  "animation_switching_style",
  "animation_switching_speed",
  "animation_switching_curve",
];

/// Styles Hyprland 0.56.2 accepts for the workspace leaves. `popin` and
/// `gnomed` are refused there by the compositor.
pub(super) const WORKSPACE_ANIMATION_STYLES: [&str; 5] =
  ["slide", "fade", "slidefade", "slidevert", "slidefadevert"];

/// Styles accepted by `effects.animation_<leaf>_style`, which depend on the leaf.
pub(super) fn animation_styles(key: &str) -> &'static [&'static str] {
  match key
    .trim_start_matches("animation_")
    .trim_end_matches("_style")
  {
    "opening" | "closing" => &WINDOW_ANIMATION_STYLES,
    "layers_in" | "layers_out" => &LAYER_ANIMATION_STYLES,
    _ => &WORKSPACE_ANIMATION_STYLES,
  }
}

/// Animation curves accepted by `effects.animation_<leaf>_curve`.
pub(super) const ANIMATION_CURVES: [&str; 5] =
  ["default", "bezier", "spring", "linear", "ease_out"];

pub(super) const WOBBLE_SETTINGS: [(&str, f64, f64, bool); 5] = [
  ("wobble_stiffness", 0.0001, 1000.0, false),
  ("wobble_damping", 0.0, 1000.0, false),
  ("wobble_mass", 0.0001, 1000.0, false),
  ("wobble_intensity", 0.0, 2.0, false),
  ("wobble_mesh", 2.0, 32.0, true),
];

pub(super) fn validate_effects(document: &ConfigDocument) -> ConfigResult<()> {
  let Some(effects) = document.sections.get("effects") else {
    return Ok(());
  };
  for (key, value) in effects.as_object().expect("validated section object") {
    // Checked before the boolean shortcut below, so a switch is accepted only
    // where the animation settings expect one.
    if key.starts_with("animation_") {
      validate_animation_setting(key, value)?;
      continue;
    }
    if key == "shadow_color" {
      validate_shadow_color(value)?;
      continue;
    }
    if matches!(key.as_str(), "wobble_enabled" | "high_contrast") {
      if !value.is_boolean() {
        return Err(ConfigError::Invalid(format!(
          "effects.{key} must be a boolean"
        )));
      }
      continue;
    }
    if let Some((_, minimum, maximum, integer)) =
      WOBBLE_SETTINGS.iter().find(|(name, ..)| name == key)
    {
      validate_blur_setting(key, value, *minimum, *maximum, *integer)?;
      continue;
    }
    if value.is_boolean() {
      continue;
    }
    if let Some((_, minimum, maximum, integer)) =
      BLUR_SETTINGS.iter().find(|(name, ..)| name == key)
    {
      validate_blur_setting(key, value, *minimum, *maximum, *integer)?;
      continue;
    }
    if let Some((_, minimum, maximum, integer)) =
      SHADOW_SETTINGS.iter().find(|(name, ..)| name == key)
    {
      validate_blur_setting(key, value, *minimum, *maximum, *integer)?;
      continue;
    }
    let Some(number) = value.as_i64() else {
      return Err(ConfigError::Invalid(format!(
        "effects.{key} must be a boolean or an integer between 0 and 100"
      )));
    };
    if !(0..=100).contains(&number) {
      return Err(ConfigError::Invalid(format!(
        "effects.{key} must be between 0 and 100"
      )));
    }
  }
  Ok(())
}

/// Checks one `effects.animation_*` entry. The bounds match the table in
/// `argvus effects-toggle`; a value outside them is refused so the compositor never
/// receives a curve or speed it cannot parse.
pub(super) fn validate_animation_setting(key: &str, value: &Value) -> ConfigResult<()> {
  if key.ends_with("_enabled") {
    return if value.is_boolean() {
      Ok(())
    } else {
      Err(ConfigError::Invalid(format!(
        "effects.{key} must be a boolean"
      )))
    };
  }
  let allowed = if key.ends_with("_style") {
    Some(animation_styles(key))
  } else if key.ends_with("_curve") {
    Some(&ANIMATION_CURVES[..])
  } else {
    None
  };
  if let Some(allowed) = allowed {
    return match value.as_str() {
      Some(choice) if allowed.contains(&choice) => Ok(()),
      _ => Err(ConfigError::Invalid(format!(
        "effects.{key} must be one of {}",
        allowed.join(", ")
      ))),
    };
  }
  let (minimum, maximum, integer) = if key.ends_with("_speed") {
    (1.0, 10.0, false)
  } else if key.ends_with("_popin") {
    (1.0, 100.0, true)
  } else {
    match key {
      "animation_bezier_x1" | "animation_bezier_x2" => (0.0, 1.0, false),
      "animation_bezier_y1" | "animation_bezier_y2" => (-1.0, 2.0, false),
      "animation_spring_mass" => (0.5, 10.0, false),
      "animation_spring_stiffness" => (0.5, 2000.0, false),
      "animation_spring_dampening" => (0.5, 200.0, false),
      _ => {
        return Err(ConfigError::Invalid(format!(
          "effects.{key} is not an animation setting"
        )));
      }
    }
  };
  validate_blur_setting(key, value, minimum, maximum, integer)
}

/// `effects.shadow_color` is `""` (follow the theme accent) or an `RRGGBBAA`
/// hex color, as Hyprland's `rgba()` takes it.
pub(super) fn validate_shadow_color(value: &Value) -> ConfigResult<()> {
  let valid = match value.as_str() {
    Some("") => true,
    Some(color) => color.len() == 8 && color.bytes().all(|byte| byte.is_ascii_hexdigit()),
    None => false,
  };
  if valid {
    Ok(())
  } else {
    Err(ConfigError::Invalid(
      "effects.shadow_color must be empty or an RRGGBBAA hex color".into(),
    ))
  }
}

pub(super) fn validate_blur_setting(
  key: &str,
  value: &Value,
  minimum: f64,
  maximum: f64,
  integer: bool,
) -> ConfigResult<()> {
  let number = value.as_f64().filter(|number| number.is_finite());
  let Some(number) = number else {
    return Err(ConfigError::Invalid(format!(
      "effects.{key} must be a number between {minimum} and {maximum}"
    )));
  };
  if integer && number.fract() != 0.0 {
    return Err(ConfigError::Invalid(format!(
      "effects.{key} must be an integer between {minimum} and {maximum}"
    )));
  }
  if !(minimum..=maximum).contains(&number) {
    return Err(ConfigError::Invalid(format!(
      "effects.{key} must be between {minimum} and {maximum}"
    )));
  }
  Ok(())
}

pub(super) fn validate_taskbar(document: &ConfigDocument) -> ConfigResult<()> {
  if let Some(presentation) = document.get("/taskbar/workspaces/presentation")
    && !presentation
      .as_str()
      .is_some_and(|value| matches!(value, "labels" | "app-icons"))
  {
    return Err(ConfigError::Invalid(
      "taskbar.workspaces.presentation must be labels or app-icons".into(),
    ));
  }
  for module in [
    "screen_reader",
    "speech_recognition",
    "audio_player",
    "mode",
    "focus",
    "launcher",
    "network",
    "update_status",
    "clipboard",
    "password_generator",
    "update_aur",
    "power_profile",
    "keyboard_layout",
    "memory",
    "cpu",
    "cpu_temperature",
    "gpu_temperature",
    "date",
    "clock",
    "battery",
    "tray",
    "notifications",
    "removable_devices",
    "recording",
    "bluetooth",
    "audio_input",
    "audio_output",
    "keep_awake",
    "wellness",
  ] {
    if let Some(enabled) = document.get(&format!("/taskbar/icons/{module}_enabled"))
      && !enabled.is_boolean()
    {
      return Err(ConfigError::Invalid(format!(
        "taskbar.icons.{module}_enabled must be a boolean"
      )));
    }
  }
  if let Some(format) = document.get("/taskbar/date/format").and_then(Value::as_str)
    && !matches!(
      format,
      "weekday_day_month"
        | "weekday_day_month_year"
        | "weekday_day_slash_month_year"
        | "numeric_short_locale_aware"
    )
  {
    return Err(ConfigError::Invalid(format!(
      "taskbar.date.format must be one of weekday_day_month, \
             weekday_day_month_year, weekday_day_slash_month_year, \
             numeric_short_locale_aware (got {format})"
    )));
  }
  if let Some(format) = document.get("/taskbar/time/format").and_then(Value::as_str)
    && !matches!(format, "24h" | "12h")
  {
    return Err(ConfigError::Invalid(format!(
      "taskbar.time.format must be 24h or 12h (got {format})"
    )));
  }
  validate_taskbar_shape(
    document.get(json_pointers::TASKBAR_SHAPE_HEIGHT),
    "height",
    &taskbar::TASKBAR_HEIGHTS,
  )?;
  validate_taskbar_shape(
    document.get(json_pointers::TASKBAR_SHAPE_BORDER_WIDTH),
    "border_width",
    &taskbar::TASKBAR_BORDER_WIDTHS,
  )
}

/// A taskbar shape value is `null` (follow the packaged taskbar and the theme)
/// or one of the pixel sizes the Control Center offers.
pub(super) fn validate_taskbar_shape(
  value: Option<&Value>,
  key: &str,
  offered: &[u32],
) -> ConfigResult<()> {
  let Some(value) = value.filter(|value| !value.is_null()) else {
    return Ok(());
  };
  let valid = value
    .as_u64()
    .and_then(|pixels| u32::try_from(pixels).ok())
    .is_some_and(|pixels| offered.contains(&pixels));
  if valid {
    return Ok(());
  }
  let offered = offered
    .iter()
    .map(u32::to_string)
    .collect::<Vec<_>>()
    .join(", ");
  Err(ConfigError::Invalid(format!(
    "taskbar.shape.{key} must be null or one of {offered} (got {value})"
  )))
}

pub(super) fn validate_fonts(document: &ConfigDocument) -> ConfigResult<()> {
  let Some(value) = document.sections.get("fonts") else {
    return Ok(());
  };
  if let Some(targets) = value.get("targets") {
    let targets = targets
      .as_object()
      .ok_or_else(|| ConfigError::Invalid("fonts.targets must be an object".into()))?;
    for (target, selection) in targets {
      let selection = selection
        .as_object()
        .ok_or_else(|| ConfigError::Invalid(format!("fonts.targets.{target} must be an object")))?;
      if selection
        .get("family")
        .is_some_and(|value| !value.is_string())
        || selection
          .get("style")
          .is_some_and(|value| !value.is_string())
      {
        return Err(ConfigError::Invalid(format!(
          "fonts.targets.{target}.family and style must be strings"
        )));
      }
      if let Some(size) = selection.get("size") {
        let size = size.as_u64().ok_or_else(|| {
          ConfigError::Invalid(format!("fonts.targets.{target}.size must be an integer"))
        })?;
        if !(8..=32).contains(&size) {
          return Err(ConfigError::Invalid(format!(
            "fonts.targets.{target}.size must be between 8 and 32"
          )));
        }
      }
    }
  }
  if let Some(rendering) = value.get("rendering") {
    let rendering = rendering
      .as_object()
      .ok_or_else(|| ConfigError::Invalid("fonts.rendering must be an object".into()))?;
    for key in ["antialias", "custom_dpi"] {
      if rendering.get(key).is_some_and(|value| !value.is_boolean()) {
        return Err(ConfigError::Invalid(format!(
          "fonts.rendering.{key} must be a boolean"
        )));
      }
    }
    for key in ["hinting", "subpixel"] {
      if rendering.get(key).is_some_and(|value| !value.is_string()) {
        return Err(ConfigError::Invalid(format!(
          "fonts.rendering.{key} must be a string"
        )));
      }
    }
    if let Some(dpi) = rendering.get("dpi") {
      let dpi = dpi
        .as_u64()
        .ok_or_else(|| ConfigError::Invalid("fonts.rendering.dpi must be an integer".into()))?;
      if !(72..=240).contains(&dpi) {
        return Err(ConfigError::Invalid(
          "fonts.rendering.dpi must be between 72 and 240".into(),
        ));
      }
    }
  }
  Ok(())
}

pub(super) fn validate_hyprland(document: &ConfigDocument) -> ConfigResult<()> {
  let Some(value) = document.sections.get("hyprland") else {
    return Ok(());
  };
  crate::window_mode::from_document(document)?;
  crate::custom_shortcuts::from_document(document)?;
  for key in ["keybindings", "input", "keyboard"] {
    if value.get(key).is_some_and(|value| !value.is_object()) {
      return Err(ConfigError::Invalid(format!(
        "hyprland.{key} must be an object"
      )));
    }
  }
  Ok(())
}

pub(super) fn validate_displays(document: &ConfigDocument) -> ConfigResult<()> {
  if let Some(value) = document.get("/displays/night_light") {
    crate::night_light::Settings::from_value(value)?;
  }
  let Some(value) = document.sections.get("displays") else {
    return Ok(());
  };
  if !value.is_object() {
    return Err(ConfigError::Invalid("displays must be an object".into()));
  }
  if value
    .get("primary_monitor")
    .is_some_and(|value| !value.is_string() && !value.is_null())
  {
    return Err(ConfigError::Invalid(
      "displays.primary_monitor must be a string or null".into(),
    ));
  }
  if value
    .get("monitors")
    .is_some_and(|value| !value.is_object())
    || value
      .get("workspaces")
      .is_some_and(|value| !value.is_object())
  {
    return Err(ConfigError::Invalid(
      "displays.monitors and workspaces must be objects".into(),
    ));
  }
  Ok(())
}

pub(super) fn validate_default_apps(document: &ConfigDocument) -> ConfigResult<()> {
  if let Some(value) = document.sections.get("default_apps") {
    let object = value
      .as_object()
      .ok_or_else(|| ConfigError::Invalid("default_apps must be an object".into()))?;
    const CATEGORIES: [&str; 11] = [
      "terminal",
      "file_manager",
      "text_editor",
      "terminal_editor",
      "browser",
      "image_viewer",
      "pdf_viewer",
      "video_player",
      "audio_player",
      "archive",
      "launcher",
    ];
    for (category, application) in object {
      if !CATEGORIES.contains(&category.as_str()) {
        return Err(ConfigError::Invalid(format!(
          "default_apps contains unknown category: {category}"
        )));
      }
      if !application.is_string() {
        return Err(ConfigError::Invalid(format!(
          "default_apps.{category} must be a string"
        )));
      }
    }
  }
  Ok(())
}

pub(super) fn validate_keyboard_shortcuts(document: &ConfigDocument) -> ConfigResult<()> {
  let Some(value) = document.sections.get("keyboard_shortcuts") else {
    return Ok(());
  };
  let object = value
    .as_object()
    .ok_or_else(|| ConfigError::Invalid("keyboard_shortcuts must be an object".into()))?;
  for (key, shortcut) in object {
    if !key.chars().all(|character| {
      character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
    }) {
      return Err(ConfigError::Invalid(format!(
        "keyboard_shortcuts.{key} is not a stable config key"
      )));
    }
    if !shortcut.is_null() && !shortcut.is_string() {
      return Err(ConfigError::Invalid(format!(
        "keyboard_shortcuts.{key} must be a string or null"
      )));
    }
  }
  Ok(())
}

pub(super) fn validate_power(document: &ConfigDocument) -> ConfigResult<()> {
  let Some(power) = document.sections.get("power") else {
    return Ok(());
  };
  for key in ["screen_off_minutes", "lock_minutes"] {
    if let Some(value) = power.get(key)
      && value.as_u64().is_none()
    {
      return Err(ConfigError::Invalid(format!(
        "power.{key} must be an integer"
      )));
    }
  }
  if power
    .get("keep_awake")
    .is_some_and(|value| !value.is_boolean())
  {
    return Err(ConfigError::Invalid(
      "power.keep_awake must be boolean".to_owned(),
    ));
  }
  for key in ["lid_battery", "lid_ac", "power_button"] {
    if power.get(key).is_some_and(|value| !value.is_string()) {
      return Err(ConfigError::Invalid(format!(
        "power.{key} must be a string"
      )));
    }
  }
  Ok(())
}

pub(super) fn validate_audio(document: &ConfigDocument) -> ConfigResult<()> {
  let Some(audio) = document.sections.get("audio") else {
    return Ok(());
  };
  if let Some(value) = audio.get("output_volume")
    && value.as_u64().is_none_or(|volume| volume > 100)
  {
    return Err(ConfigError::Invalid(
      "audio.output_volume must be an integer between 0 and 100".into(),
    ));
  }
  if audio
    .get("output_muted")
    .is_some_and(|value| !value.is_boolean())
  {
    return Err(ConfigError::Invalid(
      "audio.output_muted must be boolean".into(),
    ));
  }
  Ok(())
}

pub(super) fn validate_session(document: &ConfigDocument) -> ConfigResult<()> {
  if let Some(value) = document.sections.get("session")
    && value
      .get("language")
      .is_some_and(|language| !language.is_string())
  {
    return Err(ConfigError::Invalid(
      "session.language must be a string".into(),
    ));
  }
  Ok(())
}

pub(super) fn validate_numeric_section(
  document: &ConfigDocument,
  section: &str,
  minimum: i64,
  maximum: i64,
) -> ConfigResult<()> {
  let Some(value) = document.sections.get(section) else {
    return Ok(());
  };
  for (key, value) in value.as_object().expect("validated section object") {
    if key.ends_with("_legacy") {
      continue;
    }
    if let Some(number) = value.as_i64()
      && !(minimum..=maximum).contains(&number)
    {
      return Err(ConfigError::Invalid(format!(
        "{section}.{key} must be between {minimum} and {maximum}"
      )));
    }
  }
  Ok(())
}

pub(super) fn validate_control_panel(document: &ConfigDocument) -> ConfigResult<()> {
  let Some(value) = document.sections.get("control_panel") else {
    return Ok(());
  };
  let Some(cards) = value.get("cards") else {
    return Ok(());
  };
  if !cards.is_array() {
    return Err(ConfigError::Invalid(
      "control_panel.cards must be an array".into(),
    ));
  }
  Ok(())
}

/// Rejects malformed search preferences before canonical persistence.
pub(super) fn validate_launcher(document: &ConfigDocument) -> ConfigResult<()> {
  let Some(section) = document.get("/launcher").and_then(Value::as_object) else {
    return Ok(());
  };
  let sources = [
    "applications",
    "windows",
    "settings",
    "actions",
    "projects",
    "ssh",
    "files",
    "help",
  ];
  for (key, value) in section {
    let valid = match key.as_str() {
      "selected_category" => value
        .as_str()
        .is_some_and(|s| s.is_empty() || sources.contains(&s)),
      "application_sort" => value
        .as_str()
        .is_some_and(|sort| matches!(sort, "alphabetical" | "recent")),
      "display_mode" => value
        .as_str()
        .is_some_and(|mode| matches!(mode, "classic" | "windowed_grid" | "fullscreen_grid")),
      "show_icons" | "show_open_now" => value.is_boolean(),
      "recent_files" | "index_enabled" | "index_paused" | "include_hidden" | "reduced_motion" => {
        value.is_boolean()
      }
      "sources" | "favorites" | "roots" | "exclusions" => value.as_array().is_some_and(|values| {
        let mut unique = std::collections::HashSet::new();
        values.iter().all(|value| {
          value.as_str().is_some_and(|value| {
            unique.insert(value)
              && match key.as_str() {
                "sources" => sources.contains(&value),
                "roots" | "exclusions" => std::path::Path::new(value).is_absolute(),
                _ => !value.is_empty(),
              }
          })
        })
      }),
      _ => false,
    };
    if !valid {
      return Err(ConfigError::Invalid(format!("invalid launcher.{key}")));
    }
  }
  Ok(())
}

pub(super) fn validate_dock(document: &ConfigDocument) -> ConfigResult<()> {
  let Some(settings) = document.sections.get("dock").and_then(Value::as_object) else {
    return Ok(());
  };
  const ENUMS: &[(&str, &[&str])] = &[
    ("position", &["top", "bottom", "left", "right"]),
    ("alignment", &["start", "center", "end", "fill"]),
    (
      "visibility",
      &[
        "always_visible",
        "auto_hide",
        "intelligent_hide",
        "dodge_active",
        "dodge_any",
        "dodge_maximized",
      ],
    ),
    ("monitor_policy", &["primary", "active", "all", "specific"]),
  ];
  for (key, value) in settings {
    let valid = if let Some((_, choices)) = ENUMS.iter().find(|(field, _)| *field == key) {
      value.as_str().is_some_and(|text| choices.contains(&text))
    } else {
      match key.as_str() {
        "bounce_animation" => value.is_boolean(),
        "bounce_height" => value.as_u64().is_some_and(|n| (4..=32).contains(&n)),
        "bounce_duration" => value.as_u64().is_some_and(|n| (150..=800).contains(&n)),
        "magnification_radius" => value.as_u64().is_some_and(|n| (1..=5).contains(&n)),
        "animation_duration" => value.as_u64().is_some_and(|n| (0..=1000).contains(&n)),
        "activation_size" => value.as_u64().is_some_and(|n| (1..=16).contains(&n)),
        "picker_delay" => value.as_u64().is_some_and(|n| (0..=2000).contains(&n)),
        "docklets_position" => matches!(value.as_str(), Some("start" | "end")),
        "docklets" => value.as_array().is_some_and(|ids| {
          let mut seen = std::collections::HashSet::new();
          ids.iter().all(|id| {
            matches!(
              id.as_str(),
              Some("desktop" | "trash" | "separator" | "projects" | "clipboard" | "devices")
            ) && seen.insert(id.as_str())
          })
        }),
        "monitor_name" => value
          .as_str()
          .is_some_and(|name| name.len() <= 128 && !name.chars().any(char::is_control)),
        "cross_workspace_activation" => {
          matches!(value.as_str(), Some("switch" | "move" | "new_window"))
        }
        "reveal_delay" => value.as_u64().is_some_and(|n| n <= 3000),
        "current_monitor" | "keyboard_reveal" | "drag_visible" | "menu_visible"
        | "fullscreen_hide" | "window_count" | "all_workspaces" | "group_windows"
        | "picker_hover" | "tile_mode" => value.is_boolean(),
        "indicator_style" => value.as_str().is_some_and(|s| {
          matches!(
            s,
            "none" | "dot" | "multiple_dots" | "line" | "rounded_line" | "glow"
          )
        }),
        "spacing" => value.as_i64().is_some_and(|n| (0..=24).contains(&n)),
        "padding" => value.as_i64().is_some_and(|n| (6..=24).contains(&n)),
        "external_margin" => value.as_i64().is_some_and(|n| (-1..=48).contains(&n)),
        "border_width" => value.as_i64().is_some_and(|n| (-1..=4).contains(&n)),
        "background_opacity" => value
          .as_f64()
          .is_some_and(|n| n == -1.0 || (0.0..=1.0).contains(&n)),
        "icon_size" => value.as_u64().is_some_and(|n| (24..=96).contains(&n)),
        "hide_delay" => value.as_u64().is_some_and(|n| n <= 3000),
        "magnification_strength" => value.as_f64().is_some_and(|n| (1.0..=1.8).contains(&n)),
        "magnification" | "running_indicators" | "lock_items" | "launcher" | "show_running"
        | "show_pinned" => value.is_boolean(),
        "theme" => value.as_str().is_some_and(|id| {
          !id.is_empty()
            && id.len() <= 64
            && !id.starts_with('-')
            && id
              .bytes()
              .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        }),
        "pins" => value.as_array().is_some_and(|pins| {
          let mut seen = std::collections::HashSet::new();
          pins.iter().all(|pin| {
            pin.as_str().is_some_and(|id| {
              !id.is_empty()
                && id
                  .bytes()
                  .all(|c| c.is_ascii_alphanumeric() || b"_.+-".contains(&c))
                && seen.insert(id)
            })
          })
        }),
        _ => true,
      }
    };
    if !valid {
      return Err(ConfigError::Invalid(format!("invalid dock.{key}")));
    }
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn packaged_dock_defaults_pin_bundled_apps_and_enable_docklets() {
    let settings: Value =
      serde_json::from_str(include_str!("usr/share/argvus/config/dock.json")).unwrap();
    let mut document = ConfigDocument::default();
    document.sections.insert("dock".into(), settings.clone());
    validate_dock(&document).unwrap();

    assert_eq!(
      settings["pins"],
      serde_json::json!([
        "argvus-launcher",
        "org.argvus.Files",
        "kitty",
        "firefox",
        "argvus-calculator",
        "sh.argvus.Wallpapers",
        "sh.argvus.Focus",
        "argvus-weather",
        "argvus-theme-selector",
        "argvus-layout-mode",
        "argvus-du",
        "argvus-system-monitor",
        "argvus-control-center",
        "org.argvus.Backup"
      ])
    );
    assert_eq!(
      settings["docklets"],
      serde_json::json!(["devices", "clipboard", "trash"])
    );
    assert_eq!(settings["theme"], serde_json::json!("argvus-dark"));
    assert_eq!(settings["magnification"], serde_json::json!(true));
    assert_eq!(settings["bounce_animation"], serde_json::json!(true));
    assert_eq!(settings["tile_mode"], serde_json::json!(false));
  }

  #[test]
  fn dock_tile_mode_must_be_boolean() {
    let mut document = ConfigDocument::default();
    document
      .sections
      .insert("dock".into(), serde_json::json!({ "tile_mode": "yes" }));

    assert!(validate_dock(&document).is_err());
  }
}
