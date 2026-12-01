//! The Kitty background opacity of the Control Center. Transparency takes
//! effect only when both transparency and blur are enabled.

/// The opacity for the given effect settings, printed with two decimals.
/// `transparency_value` is a percentage; a missing or out-of-range value is 50.
pub fn background_opacity(
  transparency_enabled: &str,
  transparency_value: &str,
  blur_enabled: &str,
) -> String {
  if transparency_enabled != "true" || blur_enabled != "true" {
    return "1.00".to_string();
  }
  let value = if transparency_value.is_empty()
    || !transparency_value.bytes().all(|byte| byte.is_ascii_digit())
  {
    50
  } else {
    transparency_value.parse::<u32>().unwrap_or(50)
  };
  let value = if value <= 100 { value } else { 50 };
  format!("{:.2}", 1.0 - f64::from(value) / 100.0)
}

/// Limits managed app backgrounds to ten percent transparency.
pub fn managed_app_background_opacity(enabled: &str, value: &str) -> String {
  const MAX_TRANSPARENCY: u32 = 10;

  if enabled == "false" {
    return "1.00".to_owned();
  }
  let transparency = value
    .parse::<u32>()
    .ok()
    .filter(|value| *value <= 100)
    .unwrap_or(MAX_TRANSPARENCY)
    .min(MAX_TRANSPARENCY);
  format!("{:.2}", 1.0 - f64::from(transparency) / 100.0)
}

#[cfg(test)]
mod tests {
  use super::{background_opacity, managed_app_background_opacity};

  #[test]
  fn managed_apps_limit_transparency_and_respect_opaque_settings() {
    assert_eq!(managed_app_background_opacity("false", "50"), "1.00");
    for (value, expected) in [
      ("0", "1.00"),
      ("5", "0.95"),
      ("10", "0.90"),
      ("50", "0.90"),
      ("100", "0.90"),
      ("", "0.90"),
      ("invalid", "0.90"),
      ("101", "0.90"),
    ] {
      assert_eq!(managed_app_background_opacity("true", value), expected);
    }
    assert_eq!(managed_app_background_opacity("", ""), "0.90");
  }

  #[test]
  fn transparency_needs_both_effects() {
    assert_eq!(background_opacity("true", "50", "true"), "0.50");
    assert_eq!(background_opacity("true", "50", "false"), "1.00");
    assert_eq!(background_opacity("false", "50", "true"), "1.00");
  }

  #[test]
  fn a_bad_value_is_fifty_percent() {
    assert_eq!(background_opacity("true", "", "true"), "0.50");
    assert_eq!(background_opacity("true", "abc", "true"), "0.50");
    assert_eq!(background_opacity("true", "150", "true"), "0.50");
    assert_eq!(background_opacity("true", "20", "true"), "0.80");
  }
}
