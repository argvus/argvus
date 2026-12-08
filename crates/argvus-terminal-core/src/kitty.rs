//! The kitty configurations the launcher generates. The base configuration gets
//! the theme, the font, the opacity and the accent of the session; the TUI
//! configuration includes the base one and takes the same font.

use crate::{is_blank, tabs};

/// The settings that rewrite the base configuration.
pub struct BaseSettings<'a> {
  /// The theme file the configuration includes.
  pub theme_file: &'a str,
  /// The contents of that file, read for the colours of the tabs.
  pub theme_colors: &'a str,
  pub family: &'a str,
  /// The size, with its `.0` suffix as kitty reads it.
  pub size: &'a str,
  /// `None` keeps the theme's own `background_opacity` lines.
  pub opacity: Option<&'a str>,
  pub accent: &'a str,
}

/// The base kitty configuration for a theme, a font and an accent.
pub fn base_config(source: &str, settings: &BaseSettings) -> String {
  let mut output = String::with_capacity(source.len() + 128);
  for line in source.lines() {
    if is_theme_include(line) {
      push(&mut output, &format!("include {}", settings.theme_file));
    } else if has_key(line, "font_family") {
      push(
        &mut output,
        &format!("font_family      {}", settings.family),
      );
    } else if has_key(line, "font_size") {
      push(&mut output, &format!("font_size        {}", settings.size));
    } else if has_key(line, "background_opacity") {
      match settings.opacity {
        Some(opacity) => push(&mut output, &format!("background_opacity {opacity}")),
        None => push(&mut output, line),
      }
    } else {
      push(&mut output, line);
    }
  }
  // The theme's include is read before the base lines, so the opacity and the
  // accent are written last to win over the theme.
  if let Some(opacity) = settings.opacity {
    push(&mut output, &format!("background_opacity {opacity}"));
  }
  push(&mut output, "");
  push(&mut output, "# Runtime ARGVUS accent override");
  let active = tabs::active_foreground(settings.theme_colors, settings.accent);
  push(&mut output, &format!("active_tab_foreground   {active}"));
  if let Some(inactive) = tabs::inactive_foreground(settings.theme_colors) {
    push(&mut output, &format!("inactive_tab_foreground {inactive}"));
  }
  output
}

/// The TUI kitty configuration: it includes the base configuration and takes the
/// font of the profile.
pub fn tui_config(source: &str, base: &str, family: &str, size: &str) -> String {
  let mut output = String::with_capacity(source.len() + base.len());
  for line in source.lines() {
    if is_include(line) {
      push(&mut output, &format!("include {base}"));
    } else if has_key(line, "font_family") {
      push(&mut output, &format!("font_family      {family}"));
    } else if has_key(line, "font_size") {
      push(&mut output, &format!("font_size        {size}"));
    } else {
      push(&mut output, line);
    }
  }
  output
}

fn push(output: &mut String, line: &str) {
  output.push_str(line);
  output.push('\n');
}

/// `^[[:space:]]*KEY[[:space:]]+`: the key, followed by blanks.
fn has_key(line: &str, key: &str) -> bool {
  let trimmed = line.trim_start_matches(is_blank);
  trimmed
    .strip_prefix(key)
    .is_some_and(|rest| rest.starts_with(is_blank))
}

/// `^[[:space:]]*include[[:space:]]+`.
fn is_include(line: &str) -> bool {
  has_key(line, "include")
}

/// An include of a theme file: `include .../theme.conf`, the theme build's or
/// an older per-theme copy, with no blanks in the path.
fn is_theme_include(line: &str) -> bool {
  let trimmed = line.trim_start_matches(is_blank);
  let Some(rest) = trimmed.strip_prefix("include") else {
    return false;
  };
  if !rest.starts_with(is_blank) {
    return false;
  }
  let path = rest.trim_matches(is_blank);
  path.ends_with("/theme.conf") && !path.chars().any(is_blank)
}

#[cfg(test)]
mod tests {
  use super::{BaseSettings, base_config, tui_config};

  fn settings(opacity: Option<&str>) -> BaseSettings<'_> {
    BaseSettings {
      theme_file: "/usr/share/argvus/terminal/config/themes/argvus-dark/theme.conf",
      theme_colors: "",
      family: "IBM Plex Mono",
      size: "13.0",
      opacity,
      accent: "#3590bd",
    }
  }

  #[test]
  fn base_config_rewrites_theme_font_and_accent() {
    let source = "include /x/themes/old/theme.conf\nfont_family      Old\nfont_size 9\nbackground_opacity 0.9\nshell zsh\n";
    assert_eq!(
      base_config(source, &settings(None)),
      "include /usr/share/argvus/terminal/config/themes/argvus-dark/theme.conf\n\
             font_family      IBM Plex Mono\n\
             font_size        13.0\n\
             background_opacity 0.9\n\
             shell zsh\n\
             \n\
             # Runtime ARGVUS accent override\n\
             active_tab_foreground   #3590bd\n"
    );
  }

  #[test]
  fn the_build_include_is_a_theme_include() {
    let source = "include ${HOME}/.config/argvus/data/generated/theme/current/terminal/theme.conf\n\
                  include other.conf\n";
    assert!(
      base_config(source, &settings(None)).starts_with(
        "include /usr/share/argvus/terminal/config/themes/argvus-dark/theme.conf\ninclude other.conf\n"
      )
    );
  }

  #[test]
  fn opacity_overrides_the_theme_at_the_end() {
    let output = base_config("font_size 9\n", &settings(Some("0.75")));
    assert!(output.ends_with("background_opacity 0.75\n\n# Runtime ARGVUS accent override\nactive_tab_foreground   #3590bd\n"));
  }

  #[test]
  fn tui_config_includes_the_base() {
    let source =
      "include /usr/share/argvus/terminal/config/kitty.conf\nfont_family x\nfont_size 1\n";
    assert_eq!(
      tui_config(source, "/cache/kitty.conf", "JetBrains Mono", "14.0"),
      "include /cache/kitty.conf\nfont_family      JetBrains Mono\nfont_size        14.0\n"
    );
  }
}
