//! The Kitty configuration the launcher writes: the source configuration with
//! its font lines replaced, and the runtime policy of the greeter and of the
//! Control Center appended to it.

/// Replaces the `font_family` and `font_size` lines of a Kitty configuration.
/// Every other line is kept as it is, and a line keeps the keyword followed by
/// blanks only.
pub fn rewrite_fonts(source: &str, family: &str, size: &str) -> String {
  let mut output = String::new();
  for line in source.lines() {
    let trimmed = line.trim_start();
    if let Some(rest) = keyword(trimmed, "font_family") {
      let _ = rest;
      output.push_str(&format!("font_family      {family}\n"));
    } else if keyword(trimmed, "font_size").is_some() {
      output.push_str(&format!("font_size        {size}\n"));
    } else {
      output.push_str(line);
      output.push('\n');
    }
  }
  output
}

/// The text after a keyword that is followed by at least one blank, or `None`.
fn keyword<'a>(line: &'a str, name: &str) -> Option<&'a str> {
  let rest = line.strip_prefix(name)?;
  rest.starts_with([' ', '\t']).then_some(rest)
}

/// The policy appended for the greeter: tabs hidden and tab keys disabled.
pub fn greeter_policy() -> &'static str {
  "\n# ARGVUS Greeter policy: this is a runtime-only override. The regular Kitty\n# configuration and all user terminal sessions keep their tab behavior.\ntab_bar_style hidden\nmap ctrl+alt+n no_op\nmap ctrl+shift+t no_op\nmap ctrl+q no_op\nmap alt+1 no_op\nmap alt+2 no_op\nmap alt+3 no_op\nmap alt+4 no_op\nmap alt+5 no_op\nmap ctrl+tab no_op\nmap ctrl+shift+tab no_op\n"
}

/// The policy appended for the Control Center: tab-less window with the given
/// background opacity, which wins because it comes last.
pub fn control_center_policy(opacity: &str) -> String {
  format!(
    "\n# ARGVUS Control Center policy: this is a runtime-only override. The\n# regular Kitty configuration and all user terminal sessions keep their tab\n# behavior and transparency.\nbackground_opacity {opacity}\ntab_bar_style hidden\nmap ctrl+alt+n no_op\nmap ctrl+shift+t no_op\nmap ctrl+q no_op\nmap alt+1 no_op\nmap alt+2 no_op\nmap alt+3 no_op\nmap alt+4 no_op\nmap alt+5 no_op\nmap ctrl+tab no_op\nmap ctrl+shift+tab no_op\n"
  )
}

/// ARGVUS applications whose windows close without Kitty's running-process
/// confirmation, as closing them loses no work. The class decides, not the
/// profile: a Git TUI shares the Control Center profile and must still ask.
/// `tui-app` windows need no entry because their policy already disables it.
pub fn close_override(class: &str) -> Option<&'static str> {
  matches!(
    class,
    "argvus-control-center"
      | "argvus-password-generator"
      | "argvus-system-monitor"
      | "argvus-taskbar-mem"
      | "argvus-taskbar-cpu"
      | "cpu-temp-popup"
      | "gpu-temp-popup"
      | "argvus-game-snake"
  )
  .then_some("confirm_os_window_close=0")
}

/// Initial Kitty grid for app windows whose size is specified in cells.
pub fn initial_grid_overrides(class: &str) -> &'static [&'static str] {
  match class {
    "argvus-emoji-picker-tui" => &[
      "remember_window_size=no",
      "initial_window_width=110c",
      "initial_window_height=28c",
    ],
    // The Launcher surface covers the monitor and the TUI draws its own panel,
    // so Kitty adds no margin or padding around the grid.
    "argvus-launcher-tui" => &["window_margin_width=0", "window_padding_width=0"],
    _ => &[],
  }
}

/// Keep generated secrets out of terminal history and Kitty clipboard shortcuts.
pub fn password_generator_policy() -> &'static str {
  "\n# ARGVUS Password Generator\nscrollback_lines 0\nscrollback_pager_history_size 0\nallow_remote_control no\nlisten_on none\nstartup_session none\ntab_bar_style hidden\nclear_all_shortcuts yes\nclear_all_mouse_actions yes\n"
}

/// A single agent window: discard inherited shortcuts that could create tabs
/// or split the terminal, and retain clipboard operations for agent prompts.
pub fn ai_agents_policy() -> &'static str {
  "\n# ARGVUS AI Agents: one terminal window with the frame providing its chrome.\ntab_bar_style hidden\nallow_remote_control no\nlisten_on none\nstartup_session none\nclear_all_shortcuts yes\nmap ctrl+shift+c copy_to_clipboard\nmap ctrl+shift+v paste_from_clipboard\nmap shift+insert paste_from_clipboard\n"
}

/// Single-window policy for ARGVUS app pickers and their form views.
pub fn application_policy(opacity: &str) -> String {
  format!(
    "\n# ARGVUS application window\nhide_window_decorations yes\nbackground_opacity {opacity}\nconfirm_os_window_close 0\n{}",
    ai_agents_policy()
  )
}

/// `kitty` arguments that run the Launcher as a layer-shell panel covering the
/// monitor on the overlay layer, over the taskbar (exclusive zone -1, like the
/// GTK Launcher), with exclusive keyboard focus. `--class` then
/// sets the layer namespace.
pub const LAUNCHER_PANEL_ARGUMENTS: &[&str] = &[
  "+kitten",
  "panel",
  "--edge=center",
  "--layer=overlay",
  "--focus-policy=exclusive",
  "--exclusive-zone=-1",
];

/// Policy of the Launcher surface. Default-background cells (the backdrop around
/// the panel) are fully transparent. The panel, painted with a color one step
/// away from the default background (`argvus_tui::picker::floating_panel_fill`),
/// stays opaque like the GTK Launcher panel.
pub fn launcher_policy() -> String {
  format!(
    "\n# ARGVUS Launcher surface\nhide_window_decorations yes\nbackground_opacity 0.00\nconfirm_os_window_close 0\n{}",
    ai_agents_policy()
  )
}

/// The Kitty policy for the taskbar system-monitor popup: keep one bottom tab
/// visible so its fixed window title can show the available close key.
pub fn taskbar_monitor_policy(title: &str) -> String {
  let title = escape_config_value(title);
  format!(
    "\n# ARGVUS taskbar monitor policy: show its close hint in a bottom tab bar.\ntab_bar_edge bottom\ntab_bar_min_tabs 1\ntab_bar_style separator\ntab_title_template \"{title}\"\n"
  )
}

/// Escapes a value for a quoted Kitty configuration setting.
fn escape_config_value(value: &str) -> String {
  let mut escaped = String::with_capacity(value.len());
  for character in value.chars() {
    match character {
      '\\' | '"' => {
        escaped.push('\\');
        escaped.push(character);
      }
      character if character.is_control() => escaped.push(' '),
      character => escaped.push(character),
    }
  }
  escaped
}

#[cfg(test)]
mod tests {
  use super::{
    application_policy, close_override, control_center_policy, greeter_policy, rewrite_fonts,
    taskbar_monitor_policy,
  };

  #[test]
  fn emoji_starts_at_one_hundred_ten_columns_and_twenty_eight_rows() {
    assert_eq!(
      super::initial_grid_overrides("argvus-emoji-picker-tui"),
      [
        "remember_window_size=no",
        "initial_window_width=110c",
        "initial_window_height=28c",
      ]
    );
    assert!(super::initial_grid_overrides("argvus-clipboard-tui").is_empty());
  }

  #[test]
  fn launcher_window_has_no_margin_or_padding() {
    assert_eq!(
      super::initial_grid_overrides("argvus-launcher-tui"),
      ["window_margin_width=0", "window_padding_width=0",]
    );
  }

  #[test]
  fn launcher_runs_as_an_overlay_panel_over_the_whole_monitor() {
    for argument in [
      "panel",
      "--edge=center",
      "--layer=overlay",
      "--focus-policy=exclusive",
    ] {
      assert!(
        super::LAUNCHER_PANEL_ARGUMENTS.contains(&argument),
        "{argument}"
      );
    }
  }

  #[test]
  fn launcher_policy_has_a_transparent_backdrop_and_the_shared_app_policy() {
    let policy = super::launcher_policy();
    assert!(policy.ends_with(super::ai_agents_policy()));
    for setting in [
      "background_opacity 0.00",
      "hide_window_decorations yes",
      "tab_bar_style hidden",
    ] {
      assert!(policy.lines().any(|line| line == setting), "{setting}");
    }
    assert!(!policy.contains("transparent_background_colors"));
  }

  #[test]
  fn app_policy_has_no_kitty_tabs_or_window_chrome() {
    let policy = application_policy("0.85");
    for setting in [
      "hide_window_decorations yes",
      "background_opacity 0.85",
      "tab_bar_style hidden",
      "startup_session none",
      "clear_all_shortcuts yes",
      "allow_remote_control no",
      "map ctrl+shift+v paste_from_clipboard",
    ] {
      assert!(policy.lines().any(|line| line == setting), "{setting}");
    }
    assert!(!policy.contains("new_tab"));
  }

  #[test]
  fn only_the_font_lines_are_replaced() {
    let source = "font_family  Old\n  font_size 9\nfont_familyX keep\nbackground black\n";
    assert_eq!(
      rewrite_fonts(source, "New", "12"),
      "font_family      New\nfont_size        12\nfont_familyX keep\nbackground black\n"
    );
  }

  #[test]
  fn policies_end_with_the_tab_key_bindings() {
    assert!(greeter_policy().contains("tab_bar_style hidden\n"));
    assert!(control_center_policy("0.50").contains("background_opacity 0.50\n"));
  }

  #[test]
  fn argvus_applications_close_without_confirmation() {
    for class in [
      "argvus-control-center",
      "argvus-password-generator",
      "argvus-system-monitor",
      "argvus-taskbar-mem",
      "argvus-taskbar-cpu",
      "cpu-temp-popup",
      "gpu-temp-popup",
      "argvus-game-snake",
    ] {
      assert_eq!(
        close_override(class),
        Some("confirm_os_window_close=0"),
        "{class}"
      );
    }
  }

  #[test]
  fn windows_that_may_hold_running_work_keep_the_close_confirmation() {
    for class in [
      "kitty",
      "argvus-ai",
      "argvus-git",
      "argvus-ssh",
      "argvus-keys",
      "argvus-file-manager",
      "argvus-du-picker",
      "argvus-wallpaper-picker",
      "argvus-control-center-extra",
    ] {
      assert_eq!(close_override(class), None, "{class}");
    }
  }

  #[test]
  fn taskbar_monitor_policy_shows_the_fixed_title_in_a_bottom_tab() {
    let policy = taskbar_monitor_policy("Press q to close");
    assert!(policy.contains("tab_bar_edge bottom\n"));
    assert!(policy.contains("tab_bar_min_tabs 1\n"));
    assert!(policy.contains("tab_title_template \"Press q to close\"\n"));
  }

  #[test]
  fn taskbar_monitor_policy_escapes_title_values() {
    let policy = taskbar_monitor_policy("Say \"q\"\\now\nclose");
    assert!(policy.contains("tab_title_template \"Say \\\"q\\\"\\\\now close\"\n"));
  }
}
