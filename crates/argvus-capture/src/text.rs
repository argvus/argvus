//! The translated texts of the application.

use argvus_i18n::Lang;

pub const DOMAIN: &str = "capture";

/// A text of ARGVUS Capture.
pub fn tr(key: &str) -> &'static str {
  argvus_i18n::tr(Lang::for_domain(&argvus_i18n::user_locale(), DOMAIN), key)
}

/// A text with values in place of its placeholders.
pub fn tr_with(key: &str, values: &[(&str, &str)]) -> String {
  Lang::for_domain(&argvus_i18n::user_locale(), DOMAIN).tr_args(key, values.iter().copied())
}

/// The recording states, shared with the taskbar.
pub fn recording(state: &str) -> &'static str {
  let lang = Lang::for_domain(&argvus_i18n::user_locale(), "hyprland");
  argvus_i18n::tr(lang, &format!("screenshot.recording.{state}"))
}

/// Makes GTK follow the writing direction of the language.
pub fn apply_direction() {
  let lang = Lang::for_domain(&argvus_i18n::user_locale(), DOMAIN);
  gtk::Widget::set_default_direction(match lang.direction() {
    argvus_i18n::TextDirection::LeftToRight => gtk::TextDirection::Ltr,
    argvus_i18n::TextDirection::RightToLeft => gtk::TextDirection::Rtl,
  });
}
