//! Keeps the tab titles readable. The session accent colours the title of the
//! active tab, but neither the accent nor a theme's own colours are guaranteed
//! to stand out from the tab background.

use argvus_theme_core::color::Color;

use crate::is_blank;

/// The lowest contrast ratio a tab title may have against its tab.
const MIN_CONTRAST: f64 = 3.0;

/// The title colour of the active tab: the accent when it reads on the tab,
/// else the theme's own colour, else the accent shaded until it reads. Without
/// a known tab background the accent is kept.
pub(crate) fn active_foreground(theme: &str, accent: &str) -> String {
  let (Some(background), Some(preferred)) = (
    theme_color(theme, "active_tab_background"),
    Color::parse(accent),
  ) else {
    return accent.to_owned();
  };
  if reads_on(preferred, background) {
    return accent.to_owned();
  }
  theme_color(theme, "active_tab_foreground")
    .filter(|color| reads_on(*color, background))
    .unwrap_or_else(|| shaded(preferred, background))
    .hex()
}

/// A replacement for the title colour of the inactive tabs, only when the
/// theme's own one does not read on them.
pub(crate) fn inactive_foreground(theme: &str) -> Option<String> {
  let background = theme_color(theme, "inactive_tab_background")?;
  let foreground = theme_color(theme, "inactive_tab_foreground")?;
  (!reads_on(foreground, background)).then(|| shaded(foreground, background).hex())
}

fn reads_on(foreground: Color, background: Color) -> bool {
  foreground.contrast_ratio(background) >= MIN_CONTRAST
}

/// `color` blended towards black or white, whichever stands out more from the
/// background, just enough to read on it.
fn shaded(color: Color, background: Color) -> Color {
  let black = Color::opaque(0, 0, 0);
  let white = Color::opaque(255, 255, 255);
  let target = if black.contrast_ratio(background) > white.contrast_ratio(background) {
    black
  } else {
    white
  };
  (1..=20)
    .map(|step| color.mix(target, f64::from(step) / 20.0))
    .find(|candidate| reads_on(*candidate, background))
    .unwrap_or(target)
}

/// The last value of `key` in a kitty theme file, as kitty reads it.
fn theme_color(theme: &str, key: &str) -> Option<Color> {
  theme.lines().rev().find_map(|line| {
    let mut words = line.split(is_blank).filter(|word| !word.is_empty());
    (words.next() == Some(key))
      .then(|| words.next().and_then(Color::parse))
      .flatten()
  })
}

#[cfg(test)]
mod tests {
  use super::{active_foreground, inactive_foreground, reads_on, theme_color};
  use argvus_theme_core::color::Color;

  fn theme(background: &str, foreground: &str) -> String {
    format!("active_tab_background {background}\nactive_tab_foreground {foreground}\n")
  }

  #[test]
  fn a_readable_accent_is_kept() {
    assert_eq!(
      active_foreground(&theme("#262933", "#FFFFFF"), "#3590bd"),
      "#3590bd"
    );
  }

  #[test]
  fn an_accent_equal_to_the_tab_uses_the_theme_colour() {
    assert_eq!(
      active_foreground(&theme("#000080", "#FFFFFF"), "#000080"),
      "#FFFFFF"
    );
  }

  #[test]
  fn an_unreadable_accent_and_theme_colour_are_shaded() {
    for (background, accent) in [("#EFEBD7", "#FAA2CA"), ("#232323", "#354B78")] {
      let result = active_foreground(&theme(background, accent), accent);
      assert!(reads_on(
        Color::parse(&result).unwrap(),
        Color::parse(background).unwrap()
      ));
    }
  }

  #[test]
  fn the_accent_is_kept_without_a_tab_background() {
    assert_eq!(active_foreground("", "#3590bd"), "#3590bd");
  }

  #[test]
  fn only_unreadable_inactive_titles_are_replaced() {
    let readable = "inactive_tab_background #C0C0C0\ninactive_tab_foreground #000000\n";
    assert_eq!(inactive_foreground(readable), None);
    let faint = "inactive_tab_background #20242E\ninactive_tab_foreground #3A4250\n";
    let replaced = inactive_foreground(faint).unwrap();
    assert!(reads_on(
      Color::parse(&replaced).unwrap(),
      Color::parse("#20242E").unwrap()
    ));
  }

  #[test]
  fn the_last_value_of_a_key_wins() {
    let text = "active_tab_background #000000\nactive_tab_background   #FFFFFF\n";
    assert_eq!(
      theme_color(text, "active_tab_background"),
      Color::parse("#FFFFFF")
    );
  }
}
