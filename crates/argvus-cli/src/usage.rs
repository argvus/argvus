//! The help text of `argvus`. It lists the public subcommands and their aliases,
//! and it is printed by `--help` and by `--setup --help`.

/// Printed for `help`, `--help`, `-h` and when no subcommand is given.
pub const TEXT: &str = r#"Usage:
  argvus --start-desktop
  argvus --setup [setup options]
  argvus --system-monitor [btop options]
  argvus sensors
  argvus --control-center [page]
  argvus update <check|apply|resume|verify>
  argvus welcome [--if-needed]
  argvus --terminal [terminal options]
  argvus --spf [superfile options]
  argvus --yazi [yazi options]
  argvus --about [about tab]
  argvus --calendar [argvus taskbar-calendar options]
  argvus --game-snake
  argvus --focus [argvus focus options]
  argvus focus status --taskbar [--follow]
  argvus notifications taskbar --follow
  argvus capture [image|video|text] [SCOPE] [options] | capture history [--gui|--tui] (see 'argvus capture --help')
  argvus capture video status --taskbar --follow
  argvus screen-reader start|stop|toggle|status|settings|language
  argvus dictation start|stop|toggle|cancel|status|language|model
  argvus ocr [--region GEOMETRY | --active-window] [--lang LANGUAGE] [--stdout] | ocr languages [--json] | ocr language LANGUAGE
  argvus accessibility [motion [on|off] | contrast [on|off] | scale [MONITOR VALUE] | reader [start]]
  argvus --clock [argvus clock options]
  argvus --default-apps [control center Apps options]
  argvus --removable-devices [argvus removable-devices options]
  argvus --displays [control center Displays page]
  argvus --printers
  argvus --network-interfaces
  argvus --version
  argvus help | --help | -h
  argvus <command> [arguments...]

Commands:
  argvus sessionctl | session | start | tty
  argvus greeter | greeter-session | greeter-tui | greeter-setup
  argvus config | theme | i18n | accounts
  argvus firewall [--gui|--tui|on|off|status|rules|apply FILE|export]
  argvus ferret [--workspace DIRECTORY]
  argvus connect [--gui|--tui|status|login|logout|mount|unmount|sync]
  argvus todo [--gui|--tui|quick-add|backup|backups|verify|restore|export-json|import-json]
  argvus backup [--gui|--tui|quick|presets|run|snapshots|restore|status]
  argvus wellness [--gui|--tui|status|hydration|break|done|snooze|skip|pause|resume|stats]
  argvus files [--select] [--split] [PATH...]
  argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]
  argvus taskbar-calendar | removable-devices | notifications | focus | clock | calculator | du | window-mode-menu
  argvus networkctl | bluetoothctl | displayctl | widget-telemetry-toggle
  argvus launcher | snippets | clipboard | keys | gpg | git
  argvus projects [--gui|--tui|open|add|remove|list|pick]
  argvus ssh [--gui|--tui|open HOST|list]
  argvus virtualization [environment]
  argvus tui-terminal | sensors | app-profiles-yazi-keymap | game-snake | terminal

  argvus idle-timeout [status|60|300|600|900|1800|0|--apply-static]

  argvus weather [--gui|--tui]
  argvus weather-location [status|--auto|LOCATION]

Hyprland script commands (used by the Hyprland configuration):
  argvus scratchpad
  argvus hypr-screenshot (previous name of 'argvus capture')
  argvus windows service | bar | list --json | position top|bottom
  argvus windows minimize | restore | activate | maximize | close ADDRESS
  argvus spaces-switch | emoji-picker | toggle-sidebar
  argvus web-apps [--gtk|--tui] | list | create | edit | launch | remove
  argvus wallpapers [--gui|--tui]
  argvus notification-action-picker < OPTIONS
  argvus keybindings | password-generator | theme-selector | theme-switch | layout-mode-menu | brightness-switch | toggle-mode
  argvus keep-awake | lock | effects-toggle

Aliases:
  argvus setup | system-monitor | control-center | terminal | spf | yazi | about | calendar | game-snake | focus | clock | calculator | default-apps | removable-devices | displays | version

Setup options:
  --copy <app>   Copy /usr/share/argvus/<app> to ~/.config/argvus/data/<app>.
  --copy-all     Copy all packaged defaults for explicit customization.
  --force        Replace an existing destination after backing it up.
  --repair       Backward-compatible alias for --copy argvus.
  --dry-run      Print actions without changing files.
"#;
