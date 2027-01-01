---
title: Command line
description: The argvus command, its subcommands, the flags kept for keybindings, and where each one runs.
---

`/usr/bin/argvus` is the public entry point of ARGVUS. It is one Rust program built from the `argvus-cli` crate. Each subcommand either runs inside that program, runs a helper executable from the commands directory, or runs a packaged script.

Run `argvus --help` for the list installed with your version. The subcommands are written without the leading `--`. The `--` forms are kept only where a keybinding or a desktop entry uses them.

## Where each command runs

- **In-process:** the command is a library of the workspace and runs inside `argvus`. No separate executable exists. These are `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` and `setup`.
- **Helper:** a separate executable in `/usr/lib/argvus/commands/`, installed by the `argvus` package. These are `control-center` (terminal application), `argvus-du` (launched with `argvus du`) and the GTK 4 applications `taskbar-calendar`, `removable-devices`, `focus` and `clock`.
- **Private executable:** an executable that another package installs in `/usr/lib/argvus/commands/`. `argvus` only starts it. These include `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` and the `greeter-*` entry points.
- **Script:** a packaged shell script run with `/bin/sh`. These are the Hyprland script commands listed below.

`ARGVUS_COMMANDS_DIR` changes the commands directory, for tests and `DESTDIR` checks. A private executable that is not found there is looked up on `PATH`.

## One window per application

Most ARGVUS applications keep one window. Starting one again does not open a second window. When the window is already open, Hyprland focuses it (switching to its workspace if it is on another one) and the new command ends without opening anything. This applies to:

- the terminal pickers started by `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` and `weather --tui`;
- the GTK overlays `argvus clipboard --gui` and `argvus weather --gui`. They are layer-shell overlays with no workspace of their own, so a second call does nothing: it does not open a copy and does not close the first one. `argvus weather-location` has its own lock;
- `argvus control-center` and `argvus game-snake`;
- the independent `argvus-connect`, `argvus-todo`, `argvus-backup` and `argvus-wellness` packages, which use the same rule in their own repositories.

Outside Hyprland no window can be found, so the lock file `argvus-<name>.lock` in `$XDG_RUNTIME_DIR` (or `/tmp` when it is not set) decides instead.

Exceptions: `argvus ferret` may open several windows. `argvus viewer` opens a new window each time it starts. `argvus files` also opens a new window each time it starts. `argvus terminal`, `argvus spf` and `argvus yazi` are not limited to one window.

## Subcommands

| Command | Runs | Notes |
| --- | --- | --- |
| `argvus config ...` | In-process | Configuration model and tools. Also reached by `theme-switch` and `effects-toggle`. |
| `argvus theme ...` | In-process | `apply ID` is the theme switch (the same as `theme-switch`). Theme builds: `list` the installed themes, `check DIRECTORY` a theme against the installed templates, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. See [Appearance and themes](/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | In-process | Translations: `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | In-process | SSH key manager. `gpg` is an alias for the GPG subcommands. |
| `argvus gpg ...` | In-process | GPG keys: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | In-process | Project picker, in the interface chosen for ARGVUS Projects (`--gui` or `--tui` for one run). |
| `argvus ssh ...` | In-process | SSH host picker, in the interface chosen for ARGVUS SSH: `[--gui\|--tui]`, `open HOST`, `list`. Except for `list`, it needs the SSH service (`sshd.service` or `sshd.socket`) running. |
| `argvus terminal ...` | In-process | The ARGVUS terminal profile. |
| `argvus system-monitor ...` | In-process | The btop system monitor; `--gpu` selects GPU-only boxes, and `--panel [--cpu|--mem|--gpu]` embeds it in the ARGVUS TUI shell. |
| `argvus du` | Helper (terminal application) | Opens the ARGVUS Disk Usage Analyzer in a dedicated Kitty window and runs ncdu. |
| `argvus network ...` | In-process | NetworkManager status and controls (`networkctl` is kept as an alias). |
| `argvus bluetooth ...` | In-process | Bluetooth status and controls (`bluetoothctl` is kept as an alias). |
| `argvus widget-telemetry block ...` | In-process | The Taskbar telemetry block. This is the hot path of the bar. |
| `argvus widget-telemetry toggle ...` | In-process | Switches the telemetry blocks on and off, and their order. |
| `argvus game-snake` | Private executable | The terminal Snake game, from the independent `argvus-game-snake` project, an optional package. Outside a terminal it opens one. |
| `argvus connect` | Private executable | ARGVUS Connect, Google Drive as a folder with read and write access, from the independent `argvus-connect` package, an optional package. When it is not installed, the command stops and shows how to install it (`sudo pacman -S argvus-connect`). Forms: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Private executable | ARGVUS TODO, a local-first task manager (projects, sections and tasks) with a GTK window and a TUI, from the independent `argvus-todo` package. When it is not installed, the command stops and shows how to install it (`sudo pacman -S argvus-todo`). Forms: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. All arguments are forwarded unchanged. |
| `argvus backup` | Private executable | ARGVUS Backup, a restic-based backup tool with a GTK window and a TUI, from the independent `argvus-backup` package, an optional package. When it is not installed, the command stops and shows how to install it (`sudo pacman -S argvus-backup`). Forms: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. All arguments are forwarded unchanged. |
| `argvus wellness` | Private executable | ARGVUS Wellness, reminders for eye breaks, water and movement, with a GTK window and a TUI, from the independent `argvus-wellness` package, an optional package. When it is not installed, the command stops and shows how to install it (`sudo pacman -S argvus-wellness`). Forms: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. All arguments are forwarded unchanged. |
| `argvus viewer` | Private executable | ARGVUS Viewer, an image and PDF viewer with a GTK window, from the independent `argvus-viewer` package, which `argvus` installs as a dependency. When it is not installed, the command stops and shows how to install it (`sudo pacman -S argvus-viewer`). Forms: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. All arguments are forwarded unchanged. |
| `argvus files` | Private executable | ARGVUS Files, a file manager with a GTK 4 window, from the independent `argvus-files` package, which `argvus` installs as a dependency. When it is not installed, the command stops and shows how to install it (`sudo pacman -S argvus-files`). Forms: `argvus files [--select] [--split] [PATH...]`. All arguments are forwarded unchanged. |
| `argvus wallpapers [--gui\|--tui]` | Dispatcher → GTK window or terminal gallery | ARGVUS Wallpapers, the wallpaper gallery. Without a flag it opens the interface chosen for ARGVUS Wallpapers in Application Interfaces (the terminal gallery by default). `--tui` opens the terminal gallery and `--gui` the GTK window, for one run. |
| `argvus firewall` | Private executable | ARGVUS Firewall, the firewall of this computer, with a GTK window and a TUI, from the `argvus-firewall` package. With no command it opens the interface chosen for ARGVUS Firewall in Application Interfaces. Forms: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [page]` | Helper (terminal application) | Opens the Control Center, or focuses the window that is already open. |
| `argvus welcome [--if-needed]` | Dispatcher → Control Center | Opens the integrated Welcome page in the Control Center. `--if-needed` opens once unless per-user progress records that Welcome was already displayed, completed or dismissed. |
| `argvus taskbar-calendar [args]` | GTK 4 application | Defaults to `toggle`. |
| `argvus removable-devices [args]` | GTK 4 application | Defaults to `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 application | ARGVUS Focus popup. One instance per session. |
| `argvus focus status --taskbar [--follow]` | In-process | Emits the Focus taskbar indicator as Taskbar JSON; `--follow` streams changes without loading GTK. |
| `argvus capture ...` | Private executable | Screenshots, screen recording, text reading and the capture history. See [ARGVUS Capture](#argvus-capture). |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 application | ARGVUS Clock popup. One instance per session; `--background` keeps alarms active without a popup. |
| `argvus loading-theme ...` | Packaged `splash` at `/usr/lib/argvus/loading-theme/splash` | The overlay of direct session reloads; a theme switch does not use it. |
| `argvus session`, `start`, `tty`, `sessionctl` | Private executables | Session entry points and the session controller. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Private executables | Greeter entry points. |
| `argvus accounts` | Private executables | Accounts tools. |
| `argvus launcher`, `snippets`, `git` | Private executables | Launcher and picker tools. |
| `argvus tui-terminal` | In-process | Terminal wrapper for TUI applications. |
| `argvus sensors` | In-process | Live temperature overview from `sensors -j`. |
| `argvus virtualization [environment]` | In-process | Prints the hypervisor of this machine, or `none` on physical hardware. `environment` prints the session variables for virtual machines (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS`, and with software rendering `LIBGL_ALWAYS_SOFTWARE` and `ARGVUS_LOW_POWER`). See [Virtual machines](/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Private executable | Keymap helper. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Private executables | Notifications, display and taskbar actions. |
| `argvus setup [options]` | In-process | Copies packaged defaults into the user configuration. See below. |

The notification indicator reads Do Not Disturb from Dunst using `argvus notifications taskbar --follow`. When event monitoring is unavailable, the taskbar uses the existing status command every two seconds.

The recording indicator receives status from `argvus capture video status --taskbar --follow`, one JSON line for each change. When event monitoring is unavailable, the taskbar runs `argvus capture video status` once per second.

Arguments are forwarded unchanged, including spaces and empty values. Standard input, output, error, signals and the exit status belong to the command that runs. An unknown name fails with a hint to run `argvus --help`. A command that runs in-process refuses an argument that is not valid UTF-8 (exit status 2) instead of passing an altered value on; commands that run a separate program receive the bytes unchanged.

## Flags and aliases

These names exist so that keybindings, desktop entries and older scripts keep working. Prefer the subcommand form in new code.

| Flag or alias | Equivalent |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (with `about` and `apps` pages) |
| `--displays`, `--monitors` page | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--printers` (`argvus printers`) | `control-center printers` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | the file manager (`spf`) |
| `--yazi`, `--yazy` | the file browser (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | starts `tty` (no arguments are forwarded) |
| `--version`, `-V`, `version` | prints `ARGVUS <version>` |
| `help`, `--help`, `-h` | prints the usage |
| `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

The Control Center accepts legacy page flags as its first argument and maps them to page names. Examples: `--apps` becomes `apps`, `--keyboard-layout` becomes `locale`, and `--hostname` becomes `system`.

## Hyprland script commands

These run packaged scripts and are used by the Hyprland configuration:

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`.

`argvus hypr-screenshot` is the previous name of `argvus capture`, and its options are translated to `argvus capture`. A user copy of `hypr-screenshot.sh` still replaces this route only. See [ARGVUS Capture](#argvus-capture).

A script in the user's configuration overrides the packaged one. Lookup order: the user's config copy, then the ARGVUS data copy, then the state copy, then the generated copy, and only then the packaged file under `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Search by name or keyword   Enter Insert   Ctrl+C Copy   Ctrl+D Favorites   Esc.

All is selected on open. The left and right arrows change the category. In the terminal version (`--tui`), Tab moves the focus around the list, Insert, Copy and Favorite; Shift+Tab goes backwards. Enter runs the focused button; from the list, it inserts the emoji. With a button focused, the left and right arrows choose the skin tone. The up and down arrows move through the emoji list.

## Examples

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```

## Setup

`argvus setup` copies packaged defaults from `/usr/share/argvus/<app>` into `~/.config/argvus/data/<app>`, so that you can customize them. It never edits the packaged files.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```

A destination that already exists is reported and left alone, unless `--force` is given. With `--force`, the existing directory is renamed to `<name>.bak-<timestamp>` before the copy.

The `argvus` app is special: it copies the contents of its packaged directory into the configuration root. Because the configuration root already exists when setup runs, `--copy argvus` needs `--force` in the current code.

Setup validates every option before it changes anything. Invalid app names (empty, starting with `.`, or containing `/`) are rejected.

## Session and reload

`SUPER + SHIFT + R` runs `argvus sessionctl reload`. The session controller applies the generated configuration and restarts only the components it owns. It does not copy `/usr/share/argvus` into the home directory, and it does not replace a malformed JSON file.

## Night Light

Open **Desktop & Input > Displays > Night Light** or run `argvus control-center displays night-light`. Configure temperature, manual activation and fixed local schedules through `argvus config display night-light`. See [Night Light](/docs/user-guide/night-light/) for commands, state and runtime requirements.

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` runs an interactive command inside the shared ARGVUS terminal frame. Ctrl+E closes the frame; its caller supplies the localized footer. Use this inside a terminal, or as the command passed to `argvus tui-terminal --term kitty -- ...`. The frame always captures the mouse and keeps 10,000 lines of history. When the command requests mouse reporting, the frame forwards clicks, drags and wheel events to it. Otherwise the wheel scrolls the frame history of a command on the main screen (the header shows ↑ N, the number of lines scrolled back), and sends arrow keys to a full-screen command. A left-button drag selects text in the content area and copies it to the clipboard when the button is released. Typing a key or pasting returns to the live screen.

`argvus tui-terminal --term kitty --profile ai-agents` uses a dedicated Kitty configuration with hidden tabs and only clipboard shortcuts. The caller supplies the command and title; window placement is handled by the Hyprland rule for class `argvus-ai`.

## Launcher and Search

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Configure search: Favorites, Show recent files, Index file names, Indexed folder, Excluded folder, Pause indexing, Include hidden files, Reduce animations.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Open from the application launcher: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Choose a layout mode and its window and taskbar arrangement. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Select. **Enter**: Apply. **Esc**: Close. Applying a layout keeps the current wallpaper.

Applications started by the theme and mode selectors keep progress inside the selector, without a session splash. Mode changes prepare the final taskbar position before reloading; required surface restarts are grouped in one systemd transaction.

Open **ARGVUS Lifecycle** with `SUPER + Esc`, the taskbar Power button, or `argvus-lifecycle`. Use the arrow keys or mouse to select an action. Click or press Enter to activate it, or press Esc to cancel. Log Out, Reboot, and Shutdown require confirmation. Suspend waits for Hyprland to confirm the lock. Use `argvus-lifecycle --preview` to test the interface without executing any action.

`argvus lock` · Hyprlock

ARGVUS Lifecycle follows the effective window corner radius and Hyprland’s global blur settings. It uses a fade regardless of the selected animation style and respects the global animation switch.

While Lifecycle is open, it blocks desktop clicks and scrolling on all monitors and inhibits ordinary Hyprland shortcuts.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Navigate · `Tab` Switch panel · `/` Search · `Esc` Close

The panel corners follow the border rounding set in Control Center or the mode selector.

## ARGVUS Clipboard

In the graphical window (`--gui`), use **Clear history** or press **Delete** in the list, then confirm. In the terminal window (`--tui`), press **Ctrl+D** or select **Clear history** in the preview, then confirm. Clicking a row selects it, the mouse wheel moves the selection and clicking a button runs it. Clearing the history preserves the current clipboard selection.

**ARGVUS Clipboard** · `argvus clipboard` · `Super + H` · `↑` `↓` (Navigate) · `/` (Search) · `Enter` (Copy) · `Delete` (Clear history) · `Esc` (Close)

**ARGVUS Clipboard (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Navigate) · typing (Search) · `Enter` (Copy) · `Ctrl+D` (Clear history) · `Esc` (Close)

**ARGVUS Lock Timeout** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Navigate) · `Enter` (Select) · `Esc` (Close)

**ARGVUS Weather** · `argvus weather` · `Super + Shift + W` · Now · Next 24 hours · 7 days

- `argvus weather --gui` · Hourly / Daily · Tab Tabs · ←/→ Navigate · R Refresh · L Location · U Temperature unit · Esc Close
- `argvus weather --tui` · Now / Next 24 hours / 7 days · `Tab` / `← →` Tabs · `↑ ↓` Scroll · `R` Refresh · `L` Location · `Esc` Close

Location · `argvus weather-location`

**Actions** → **Temperature unit** · `Enter` · °C ↔ °F

## ARGVUS Password Generator

**ARGVUS Password Generator** · `argvus password-generator` · `Super + Shift + P` · Launcher → **ARGVUS Password Generator**

Control Center → Appearance → Application Style → Application Interfaces → ARGVUS Password Generator · TUI (Default) / GTK

- **Random** · 8–100 characters · Numbers · Symbols
- **Words** · 3–20 parts · Start with a capital letter · Use full words
- **PIN** · 3–12

`↑` `↓` / `Tab` Navigate · `←` `→` Choose the password type / Characters / Parts · `Enter` / `Space` Toggle

`C` **Copy password** · `R` **Refresh password** · `Esc` Close

Copy marks the current clipboard selection as sensitive so ARGVUS Clipboard history skips it. The selection remains available to paste until it is replaced.

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

Enter opens the agent in a separate window and closes the picker.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · History

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

Arrows move the selection; `/` or typing searches; Enter selects; Tab switches between search and grid; Esc clears the search, goes back, then closes.

### ARGVUS TUI

ARGVUS TUI applications open in centered floating windows without tabs. The Launcher blurs its background when transparency and blur are enabled.

**ARGVUS Emoji (TUI)** · 110 × 28 cells

`Enter` Insert · `Ctrl+C` Copy

Click a category, an emoji, its star or a button; the mouse wheel scrolls the list.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` opens the overlay. A `region` opens the overlay in the matching mode. `window`, `monitor` and `all` act at once: `image` takes the picture, `video toggle` starts or pauses the recording, and `text` reads the text. `video stop` saves the recording. `video status` prints one status line, and `video status --taskbar --follow` streams the taskbar status. `history` opens the capture history in the interface chosen in Appearance, unless `--gui` or `--tui` is given.

`--delay` accepts `0`, `3`, `5` or `10` seconds. `argvus capture --help` prints the usage. The keys, preferences and files are described in [ARGVUS Capture](/docs/components/argvus-capture/).

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

For one capture, pass a model code with `--lang`; this leaves the saved language unchanged.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` without `--active-window` or `--region` asks ARGVUS Capture for the area. The area is selected in ARGVUS Capture in Text mode. `slurp` is not used.

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## Dictation · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**Speech Recognition** · GTK / TUI. Choose the transcript viewer in Application Interfaces. The recording indicator always uses GTK.

- GTK · `Enter` Stop · `Esc` Cancel
- GTK / TUI · `Enter` Copy · `Esc` Close
  > You haven't copied the transcript. Do you really want to close the window?

The microphone is muted. Unmute it to use dictation.

### Assistive Tools · `argvus-assistive-tools`

- Screen reader (by Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Speech recognition (by Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

If Orca is running, it restarts automatically when the ARGVUS interface language changes.
