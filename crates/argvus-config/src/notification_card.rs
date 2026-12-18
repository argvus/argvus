//! The notification card in the user's `dunstrc`: the migration from the earlier
//! packaged layouts and the translucency of the card backgrounds.
//!
//! The user's `dunstrc` is a copy made on first use, so a new packaged layout
//! reaches an existing installation only through this migration.

use regex::{Captures, Regex};
use std::sync::LazyLock;

/// A `[global]` key whose packaged value changed with the card layout.
struct LayoutChange {
  key: &'static str,
  /// Every value ARGVUS shipped before. Any other value is the user's choice.
  packaged_before: &'static [&'static str],
  current: &'static str,
}

const fn change(
  key: &'static str,
  packaged_before: &'static [&'static str],
  current: &'static str,
) -> LayoutChange {
  LayoutChange {
    key,
    packaged_before,
    current,
  }
}

const FORMAT_KEY: &str = "format";
const FORMAT_WITHOUT_APP_NAME: &str = r#""<b>%s</b>\n%b""#;
/// The theme switch replaces the color with the accent of the active theme.
const FORMAT_WITH_APP_NAME: &str =
  r#""<span size='small' foreground='#3590bd'>%a</span>\n<b>%s</b>\n%b""#;
const CRITICAL_FORMAT: &str = r#""<span size='small'>%a</span>\n<b>%s</b>\n%b""#;

/// The corner radius keys are absent: `argvus notifications` derives them from
/// the window corners.
const LAYOUT_CHANGES: &[LayoutChange] = &[
  change("width", &["(200, 380)", "(200, 340)"], "(280, 380)"),
  change("height", &["160", "(0, 100)"], "(0, 160)"),
  change("notification_limit", &["5"], "3"),
  change("progress_bar_height", &["3"], "6"),
  change("progress_bar_min_width", &["340", "260"], "240"),
  change("progress_bar_max_width", &["340", "280"], "348"),
  change("padding", &["10"], "14"),
  change("horizontal_padding", &["14"], "16"),
  change("text_icon_padding", &["10"], "14"),
  change("gap_size", &["6"], "8"),
  change("ellipsize", &["middle"], "end"),
  change("min_icon_size", &["24"], "48"),
  change("max_icon_size", &["32"], "48"),
  change(FORMAT_KEY, &[FORMAT_WITHOUT_APP_NAME], FORMAT_WITH_APP_NAME),
];

const GLOBAL_SECTION: &str = "[global]";
const CRITICAL_SECTION: &str = "[urgency_critical]";
/// The icon lookup changed after the card layout, so it has its own marker.
const ICON_THEME_CHANGE: LayoutChange = change(
  "icon_theme",
  &[r#""Papirus-Dark, hicolor""#],
  r#""Papirus-Dark, argvus-notifications, hicolor""#,
);

/// The packaged rules of ARGVUS itself: the cards of senders without a name and
/// the icons of applications that send none.
const ARGVUS_RULE_PREFIX: &str = "[argvus-";

/// Application rules that named their icon with `icon`, which Dunst reads as a
/// condition: they never matched. Section, packaged icon and current icon.
const RULE_ICONS: &[(&str, &str, &str)] = &[
  ("[hyprshot]", "camera-photo", "camera-photo"),
  ("[volume]", "audio-volume-high", "multimedia-volume-control"),
  ("[gpu-screen-recorder]", "media-record", "media-record"),
  ("[network]", "network-wireless", "network-wireless"),
];

/// Moves the packaged values of an earlier layout to the current card, and the
/// earlier icon lookup to the current one.
///
/// The packaged format marks a layout that was not migrated yet, and the
/// packaged icon theme marks the icons. The other keys
/// change only together with it: values such as `padding = 14` mean different
/// things in the two layouts, and a user may later choose an old value again.
///
/// The ARGVUS rules come from `packaged`, the installed `dunstrc`. While
/// that file has the earlier icon theme, the notifications package is older than
/// this migration, and nothing changes.
pub(crate) fn migrate_card_layout(dunstrc: &str, packaged: &str) -> String {
  let is_previous_layout = has_global_setting(dunstrc, FORMAT_KEY, FORMAT_WITHOUT_APP_NAME);
  let has_previous_icons = ICON_THEME_CHANGE
    .packaged_before
    .iter()
    .any(|value| has_global_setting(dunstrc, ICON_THEME_CHANGE.key, value));
  let is_package_current =
    has_global_setting(packaged, ICON_THEME_CHANGE.key, ICON_THEME_CHANGE.current);
  if !is_package_current || !(is_previous_layout || has_previous_icons) {
    return dunstrc.to_owned();
  }

  let mut migrated = String::with_capacity(dunstrc.len() + 512);
  let mut section = "";
  for line in dunstrc.split_inclusive('\n') {
    if let Some(header) = section_header(line) {
      section = header;
      migrated.push_str(line);
      if is_previous_layout && header == CRITICAL_SECTION {
        end_line(&mut migrated);
        // The accent may not be readable on the critical background.
        migrated.push_str(&format!("    {FORMAT_KEY} = {CRITICAL_FORMAT}\n"));
      }
      continue;
    }
    match setting(line) {
      Some((key, value)) if section == GLOBAL_SECTION => {
        let changes = if key == ICON_THEME_CHANGE.key {
          std::slice::from_ref(&ICON_THEME_CHANGE)
        } else if is_previous_layout {
          LAYOUT_CHANGES
        } else {
          &[]
        };
        migrated.push_str(&migrate_setting(line, key, value, changes));
      }
      Some(("icon", value)) => match rule_icon(section, value) {
        Some(icon) => migrated.push_str(&format!("    default_icon = {icon}\n")),
        None => migrated.push_str(line),
      },
      _ => migrated.push_str(line),
    }
  }
  // Dunst applies rules in file order: these must follow the urgencies.
  for (header, rule) in argvus_rules(packaged) {
    if !dunstrc
      .lines()
      .any(|line| section_header(line) == Some(header))
    {
      end_line(&mut migrated);
      migrated.push_str(&format!("\n{rule}"));
    }
  }
  migrated
}

/// Whether the `[global]` section sets `key` to exactly `value`.
fn has_global_setting(dunstrc: &str, key: &str, value: &str) -> bool {
  let mut section = "";
  dunstrc.lines().any(|line| {
    section = section_header(line).unwrap_or(section);
    section == GLOBAL_SECTION && setting(line) == Some((key, value))
  })
}

/// The header and the text of every ARGVUS rule, without comments.
fn argvus_rules(packaged: &str) -> Vec<(&str, String)> {
  let mut rules: Vec<(&str, String)> = Vec::new();
  let mut in_argvus_rule = false;
  for line in packaged.lines() {
    if let Some(header) = section_header(line) {
      in_argvus_rule = header.starts_with(ARGVUS_RULE_PREFIX);
      if in_argvus_rule {
        rules.push((header, format!("{header}\n")));
      }
    } else if in_argvus_rule
      && setting(line).is_some()
      && !line.trim_start().starts_with('#')
      && let Some((_, rule)) = rules.last_mut()
    {
      rule.push_str(line);
      rule.push('\n');
    }
  }
  rules
}

/// The current icon of a packaged application rule, when `icon` is unchanged.
fn rule_icon(section: &str, icon: &str) -> Option<&'static str> {
  RULE_ICONS
    .iter()
    .find(|(header, packaged, _)| *header == section && *packaged == icon)
    .map(|(_, _, current)| *current)
}

/// The line with the current value when `value` is an earlier packaged one.
/// Indentation, a trailing comment and the line ending are kept.
fn migrate_setting(line: &str, key: &str, value: &str, changes: &[LayoutChange]) -> String {
  changes
    .iter()
    .find(|change| change.key == key && change.packaged_before.contains(&value))
    .map_or_else(
      || line.to_owned(),
      |change| {
        let (before_value, after_equals) = line.split_at(line.find('=').map_or(0, |at| at + 1));
        format!(
          "{before_value}{}",
          after_equals.replacen(value, change.current, 1)
        )
      },
    )
}

fn section_header(line: &str) -> Option<&str> {
  let header = line.trim_end();
  (header.starts_with('[') && header.ends_with(']')).then_some(header)
}

/// The key and value of a `key = value` line, without a trailing comment.
fn setting(line: &str) -> Option<(&str, &str)> {
  let (key, value) = line.split_once('=')?;
  let value = value.trim();
  // A `#` inside quotes belongs to the value, as in a color.
  let value = if value.starts_with('"') {
    value
  } else {
    value.split('#').next().unwrap_or(value).trim_end()
  };
  Some((key.trim(), value))
}

fn end_line(text: &mut String) {
  if !text.is_empty() && !text.ends_with('\n') {
    text.push('\n');
  }
}

static BACKGROUND: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r##"(?m)^([ \t]*background[ \t]*=[ \t]*"#[0-9A-Fa-f]{6})(?:[0-9A-Fa-f]{2})?""##)
    .expect("background pattern is valid")
});

/// Gives every `#RRGGBB` background the alpha of a transparency percentage.
/// Dunst honors its own `transparency` key only on X11; on Wayland the alpha of
/// the colors is what shows. `notifications/sh/theme.sh` uses the same formula
/// when a theme writes the colors.
pub(crate) fn set_background_transparency(dunstrc: &str, transparency: u32) -> String {
  let alpha = match transparency {
    0 => String::new(),
    percentage => format!("{:02X}", (100 - percentage.min(100)) * 255 / 100),
  };
  BACKGROUND
    .replace_all(dunstrc, |captures: &Captures<'_>| {
      format!("{}{alpha}\"", &captures[1])
    })
    .into_owned()
}

#[cfg(test)]
mod tests {
  use super::*;

  const FIRST_LAYOUT: &str = r##"[global]
    width = (200, 380)
    height = 160
    offset = 16x46          # below the bar
    notification_limit = 5
    padding = 10
    horizontal_padding = 14
    format = "<b>%s</b>\n%b"
    ellipsize = middle
    min_icon_size = 24

[urgency_critical]
    background = "#1a0a0a"

[volume]
    icon = audio-volume-high

[mine]
    icon = audio-volume-high
"##;

  const PACKAGED: &str = r##"[global]
    icon_theme = "Papirus-Dark, argvus-notifications, hicolor"

# Senders without an application name report "notify-send": hide that line.
[argvus-unnamed-sender]
    appname = "notify-send"
    format = "<b>%s</b>\n%b"

# Icons = fallback
[argvus-app-firefox]
    appname = "[Ff]irefox*"
    default_icon = firefox

[hyprshot]
    timeout = 4
"##;

  #[test]
  fn migrates_the_first_packaged_layout() {
    let expected = r##"[global]
    width = (280, 380)
    height = (0, 160)
    offset = 16x46          # below the bar
    notification_limit = 3
    padding = 14
    horizontal_padding = 16
    format = "<span size='small' foreground='#3590bd'>%a</span>\n<b>%s</b>\n%b"
    ellipsize = end
    min_icon_size = 48

[urgency_critical]
    format = "<span size='small'>%a</span>\n<b>%s</b>\n%b"
    background = "#1a0a0a"

[volume]
    default_icon = multimedia-volume-control

[mine]
    icon = audio-volume-high

[argvus-unnamed-sender]
    appname = "notify-send"
    format = "<b>%s</b>\n%b"

[argvus-app-firefox]
    appname = "[Ff]irefox*"
    default_icon = firefox
"##;
    assert_eq!(migrate_card_layout(FIRST_LAYOUT, PACKAGED), expected);
  }

  #[test]
  fn migrates_the_compact_packaged_layout() {
    let compact = "[global]\n    width = (200, 340)\n    height = (0, 100)\n    \
                   progress_bar_min_width = 260\n    progress_bar_max_width = 280\n    \
                   format = \"<b>%s</b>\\n%b\"\n";
    let migrated = migrate_card_layout(compact, PACKAGED);
    for line in [
      "    width = (280, 380)\n",
      "    height = (0, 160)\n",
      "    progress_bar_min_width = 240\n",
      "    progress_bar_max_width = 348\n",
    ] {
      assert!(migrated.contains(line), "missing {line:?} in {migrated}");
    }
  }

  #[test]
  fn migration_runs_once() {
    let migrated = migrate_card_layout(FIRST_LAYOUT, PACKAGED);
    assert_eq!(migrate_card_layout(&migrated, PACKAGED), migrated);
    // An old value chosen after the migration is the user's.
    let customized = migrated.replace("horizontal_padding = 16", "horizontal_padding = 14");
    assert_eq!(migrate_card_layout(&customized, PACKAGED), customized);
  }

  #[test]
  fn migration_keeps_custom_values_and_other_sections() {
    let dunstrc = "[global]\n    width = 500 # mine\n    padding = 10 # old\n    \
                   format = \"<b>%s</b>\\n%b\"\n[mine]\n    padding = 10\n";
    let migrated = migrate_card_layout(dunstrc, PACKAGED);
    assert!(migrated.contains("    width = 500 # mine\n"));
    assert!(migrated.contains("    padding = 14 # old\n"));
    assert!(migrated.contains("[mine]\n    padding = 10\n"));
  }

  #[test]
  fn icons_reach_a_card_that_was_already_migrated() {
    let dunstrc = "[global]\n    padding = 10\n    format = \"custom\"\n    \
                   icon_theme = \"Papirus-Dark, hicolor\"\n[urgency_critical]\n    \
                   format = \"mine\"\n[network]\n    icon = network-wireless\n\
                   [argvus-unnamed-sender]\n    format = \"mine\"\n";
    let expected = "[global]\n    padding = 10\n    format = \"custom\"\n    \
                    icon_theme = \"Papirus-Dark, argvus-notifications, hicolor\"\n\
                    [urgency_critical]\n    format = \"mine\"\n[network]\n    \
                    default_icon = network-wireless\n[argvus-unnamed-sender]\n    \
                    format = \"mine\"\n\n[argvus-app-firefox]\n    \
                    appname = \"[Ff]irefox*\"\n    default_icon = firefox\n";
    let migrated = migrate_card_layout(dunstrc, PACKAGED);
    assert_eq!(migrated, expected);
    assert_eq!(migrate_card_layout(&migrated, PACKAGED), migrated);
  }

  #[test]
  fn an_older_notifications_package_keeps_the_layout() {
    assert_eq!(
      migrate_card_layout(FIRST_LAYOUT, "[global]\n    padding = 10\n"),
      FIRST_LAYOUT
    );
  }

  #[test]
  fn a_custom_format_keeps_the_whole_layout() {
    let dunstrc = "[global]\n    padding = 10\n    format = \"%s\"\n[rule]\n    \
                   format = \"<b>%s</b>\\n%b\"\n";
    assert_eq!(migrate_card_layout(dunstrc, PACKAGED), dunstrc);
  }

  #[test]
  fn background_alpha_follows_the_transparency() {
    let opaque = "    background = \"#101010\"\n    foreground = \"#aaaaaa\"\n";
    let translucent = "    background = \"#101010E5\"\n    foreground = \"#aaaaaa\"\n";
    assert_eq!(set_background_transparency(opaque, 10), translucent);
    assert_eq!(set_background_transparency(translucent, 10), translucent);
    assert_eq!(set_background_transparency(translucent, 0), opaque);
  }
}
