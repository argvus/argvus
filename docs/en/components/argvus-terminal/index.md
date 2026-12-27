---
title: Terminal
description: Open the ARGVUS terminal and terminal application profiles.
---

Open the configured terminal with:

```sh
argvus --terminal
```

`argvus terminal` (a subcommand of `argvus`) provides the terminal integration and Kitty configuration. `argvus-app-profiles` supplies profiles for terminal applications such as Superfile and Yazi; it does not provide the `argvus` dispatcher.

`argvus-config` projects the theme into `data/generated/terminal/`, and `argvus --yazi` and `argvus --spf` read their configuration from the projected `data/generated/yazi/` and `data/generated/superfile/` trees rather than from copies materialized into your home directory. A complete native override in the application's own config directory still wins, so you can replace the projected tree with your own configuration.

Theme changes regenerate Kitty's derived files under `$XDG_CACHE_HOME/argvus/argvus-terminal`. The generator serializes updates and replaces each file atomically. If the terminal still does not open, inspect the active theme and regenerate the cache with:

```sh
argvus config get /appearance/theme --raw
argvus terminal --apply
argvus terminal --print-config
```

The terminal reads the managed theme and accent from
`$XDG_CONFIG_HOME/argvus/config.json` first. The legacy `.active-theme` and
`.accent-color` files remain fallbacks for older installations.

## Transparency and blur

Under **Control Center → Appearance → Terminal**, configure **Transparency**
and **Blur** independently from `0%` to `100%`. Changes are committed with the
**Apply** button and regenerate the Kitty profile under
`$XDG_CACHE_HOME/argvus/argvus-terminal`; existing Kitty windows receive the
updated configuration through a reload.

`0%` transparency keeps the background opaque and `100%` makes it fully
transparent. Blur uses Kitty's supported background-blur radius and only has a
visible effect when the window is transparent.

## Long-running command notification

Commands that run for 30 seconds or more send a notification when they finish,
as long as the terminal window is unfocused. The notification uses Kitty's
`notify_on_cmd_finish` with the shell integration that is already enabled, so
`~/.zshrc` and `~/.bashrc` do not need changes. The 30-second threshold is fixed
in the Kitty configuration.

## TUI App Mode

ARGVUS Control Center and taskbar TUI popups use `argvus tui-terminal` with a
dedicated Kitty app profile. It inherits the active ARGVUS theme and font,
assigns a stable window class, and exits with its child instead of opening a
shell. Control Center hides tabs and has independent Transparency and Blur
values; taskbar monitor and temperature popups use a bottom tab bar for their
localized `Press q to close` title. The launcher accepts `--title TITLE` to set
a fixed Kitty window and tab title. The normal terminal keeps its tabs and
settings.

When `LANG` is absent from the launcher environment, `argvus terminal` supplies the regional locale from `$XDG_CONFIG_HOME/locale.conf` (English by default) before Kitty initializes keyboard composition. The ARGVUS interface language remains separate, so third-party programs launched in Kitty use the regional locale. Existing locale environment overrides are preserved. Restart Kitty after updating: exporting `LANG` inside an existing shell does not reinitialize Kitty’s compose table.

Empty LC_ALL and LC_CTYPE inherited from session initialization are removed from the Kitty child environment. Otherwise Kitty treats an empty locale as explicit and cannot load its compose table, even with a valid LANG. Nonempty overrides are preserved. This also applies to new profiles and requires reopening Kitty after updating the launcher. The same rule applies to windows opened by `argvus tui-terminal` (TUI applications and the AI Agents frame) and to the Disk Usage Analyzer.

`SUPER + Q` and the title-bar × follow the same rule. ARGVUS TUI applications, such as Control Center, Password Generator, System Monitor, the taskbar monitor popups, Snake, Disk Usage Analyzer and every window opened with the `tui-app` profile, close immediately without Kitty's confirmation. Regular terminals, SSH, `argvus keys`, the Git TUI, AI agents and the terminal file managers (Yazi and Superfile) still ask for confirmation while something is running, so a copy in progress is not interrupted. The launcher passes the per-launch override `confirm_os_window_close=0` only to these dedicated windows; it is not written into the shared terminal profile. `Esc` is unchanged: it goes back or cancels one level, and closes the window from the first screen.

Kitty app windows opened by ARGVUS with the default, taskbar monitor or Password Generator profile use at most 10% background transparency to keep text readable over bright or dark content. This includes System Monitor, Password Generator and standalone Superfile and Yazi windows. Blur follows the existing settings. Reopen the window to apply the limit.

In Floating Windows, the ARGVUS title-bar × closes managed Kitty windows immediately when they contain only idle shells or recognized ARGVUS apps. Kitty asks for confirmation when an AI agent, package manager or other unrecognized job is active, including in another tab, split or the background. Reopen Kitty after updating. If the integration cannot identify the window, Kitty uses its usual close policy.
