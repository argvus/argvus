<!-- markdownlint-disable MD033 -->
<!-- markdownlint-disable MD041 -->

<div align="center">
  <img src="https://raw.githubusercontent.com/argvus/argvus-logo/refs/heads/main/svg/ARGVUS-banner.svg" width="540">
</div>

<div align="center">

[![CI](https://github.com/argvus/argvus/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/argvus/argvus/actions/workflows/ci.yml)
[![License: GPL-3.0-only](https://img.shields.io/github/license/argvus/argvus)](./LICENSE)
[![Rust 1.100+](https://img.shields.io/badge/Rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform: Arch Linux | Wayland](https://img.shields.io/badge/platform-Arch%20Linux%20%7C%20Wayland-1793D1?logo=archlinux&logoColor=white)](https://archlinux.org/)
[![Compositor: Hyprland 0.57.0](https://img.shields.io/badge/compositor-Hyprland%200.57.0-58E1FF)](https://hyprland.org/)
[![Pull requests](https://img.shields.io/github/issues-pr/argvus/argvus)](https://github.com/argvus/argvus/pulls)
[![Issues](https://img.shields.io/github/issues/argvus/argvus)](https://github.com/argvus/argvus/issues)
[![Last commit](https://img.shields.io/github/last-commit/argvus/argvus)](https://github.com/argvus/argvus/commits/main)
[![Docs](https://img.shields.io/badge/docs-argvus.orbitbits.com-blue)](https://argvus.orbitbits.com/docs/intro/)

</div>

<div align="center">

**A modular desktop environment for Wayland and Arch Linux, built on Hyprland.**

ARGVUS coordinates a modular Wayland desktop ecosystem: session lifecycle,
Quickshell control panel, taskbar, launcher, lock screen, settings, storage,
power, display, network, notifications and themes — all packaged for Arch Linux.

</div>

---

## Features

- **ARGVUS Ferret** — [Local chat with GGUF and Ollama models](https://github.com/argvus/argvus-ferret). Ferret comes from the `argvus-ferret` package, which the optional `argvus-ai` package installs; `argvus ferret` starts it.

- **ARGVUS Web Apps** — [Manage and launch websites as desktop applications](docs/en/components/argvus-web-apps/index.md) with `argvus web-apps` in GTK or the terminal.

- **Weather** — `argvus weather`: themed GTK and TUI views for current weather, the next 24 hours and a seven-day forecast, with location and units shared with the Control Panel.

- **Calculator** — `argvus calculator`: themed GTK4 and TUI calculator with basic, scientific, programming, financial and offline unit-conversion profiles following the ARGVUS theme.

- **Session** — Login through `greetd` with the ARGVUS greeter, session startup and systemd user services
- **Hyprland** — Wayland compositor configured in Lua, with tiling, workspaces, monitors and keybindings
- **Taskbar** — Quickshell taskbar sharing its process with the telemetry and Floating bars
- **Control panel** — Quickshell panel for quick system controls and widgets
- **Control Center** — Terminal settings application for appearance, apps, displays, locale, users and more
- **ARGVUS Welcome** — Resumable setup flow integrated into the Control Center, with a checklist and sequential settings pages
- **Launcher** — Universal Quickshell search with a local Rust engine, configurable sources, optional file-name indexing and ARGVUS themes
- **Lock screen** — Hyprlock-based lock screen synchronized with the active theme
- **Notifications, power, display, network** — Desktop providers with their own packaged configuration
- **Removable devices** — UDisks2-backed storage actions in the taskbar, graphical menus and `argvus removable-devices --tui`
- **ARGVUS Focus** — Pomodoro and focus sessions with breaks, notifications and a local history
- **ARGVUS Clock** — Clock, world clocks, stopwatch, timer and alarms with sound, snooze and missed-alarm reports
- **ARGVUS Capture** — `argvus capture`: screenshots of a region, window, monitor or all monitors, screen recording, text and QR code reading, pinned pictures and a history, all from the keyboard or the mouse
- **Terminal and TUI apps** — Terminal profiles, system monitor and app profiles for bundled TUI tools
- **Themes** — 23 official theme families, each in the Sticky and Spaced layouts
- **Games** — Optional. Snake for the terminal (`argvus-game-snake`, an independent project), with a local high score list
- **Languages** — English (en-US, canonical), Brazilian Portuguese, Spanish, French, Italian, German, Russian, Simplified Chinese, Japanese and Korean, managed by `argvus i18n`

Focus, Clock and Taskbar Calendar use embedded panels in a matching Taskbar package by default. Hover over the time to open Clock. The GTK presentations remain the fallback.

## Modular Ecosystem

`argvus` is the master package and the only package built from this repository. It installs the
command, its in-process subcommands and the shared runtime, the Control Center with integrated ARGVUS Welcome (terminal
applications), the GTK 4 interfaces for project selection, the taskbar calendar, removable devices and visual theme selection, the loading
overlay, the ARGVUS Focus and ARGVUS Clock applications, the Disk Usage Analyzer helper, and
the login greeter (built from `crates/argvus-greeter`). Every component package
depends on it, so no install order is required.

| Area | Packages and commands |
|------|-----------------------|
| Session lifecycle, login and startup | `argvus-session`, `argvus greeter` (in `argvus`), `argvus-boot-splash` |
| Hyprland configuration and scripts | `argvus-hyprland` |
| Quickshell panels (Taskbar, Telemetry, Control Panel and Floating Window Bar) | `argvus-shell`, `argvus widget-telemetry` |
| Settings application | `argvus control-center` (in `argvus`) |
| First-setup guide | `argvus welcome` (in `argvus`; first automatic opening is tracked in per-user progress) |
| Launcher and lock screen | `argvus-launcher`, `argvus-lock` |
| Appearance, wallpapers, fonts and icons | `argvus-appearance`, `argvus-wallpapers`, `argvus-fonts`, `argvus-icons`, `argvus-branding` |
| Themes | `argvus theme-selector`, `argvus-theme-*` (one package per official theme) |
| Terminal, TUI apps and system monitor | `argvus terminal`, `argvus tui-terminal`, `argvus system-monitor`, `argvus du`, `argvus-app-profiles` (data) |
| Display, power, network and notifications | `argvus-display`, `argvus-power`, `argvus network`, `argvus-notifications` |
| Desktop portals and Wayland/DBus defaults | `argvus-portal` |
| Removable storage | `argvus removable-devices` (in `argvus`) |
| Focus sessions, clock, timers and alarms | `argvus focus`, `argvus clock` (in `argvus`) |
| Screenshots, screen recording, text and QR codes | `argvus capture` (in `argvus`); `argvus ocr` needs `argvus-assistive-tools` |
| Accounts | `argvus accounts` (runs as root through `pkexec`) |
| Firewall | `argvus-firewall` |
| Games | `argvus-games`; `argvus-game-snake` is independent and optional |
| Configuration, translations and keys | `argvus config`, `argvus i18n` (with the language catalogs), `argvus keys` |

The `argvus` command routes to these subcommands. For example, `argvus control-center
about` opens the About page of the Control Center.

Source-tree `tools/sh/install.sh` only installs the `argvus` command for local
testing. Runtime files are installed by the packages above.

## Command

```sh
argvus --help                 # full list of routes
argvus --control-center       # settings application
argvus welcome                # first-setup guide; can be reopened at any time
argvus --system-monitor       # btop-based system monitor
argvus du                     # interactive disk usage analyzer (ncdu)
argvus --spf                  # superfile, with ARGVUS config
argvus --yazi                 # yazi, with ARGVUS config
argvus --setup --copy <app>   # copy packaged defaults for explicit customization
```

## Themes

`argvus wallpapers` opens ARGVUS Wallpapers, in the interface chosen under Control Center → Appearance → Application Style → Application Interfaces (the terminal gallery by default). `--tui` and `--gui` pick one interface for a single run. The terminal gallery shows the installed theme wallpapers as thumbnails in three columns; press Enter on a theme with one wallpaper to apply it at once, or open a theme with several to browse its collection. The first card, **Choose file**, selects a local image. Applying a wallpaper keeps the active theme.

`argvus theme-selector` (also `SUPER + Shift + T` or `argvus theme-switch` without an ID) opens **ARGVUS Theme Selector** with the search field focused. Press `/` to focus or unfocus search; typing filters themes while the search field is focused. The search field supports accents from the active keyboard layout. Left and Right browse the filtered results while search has focus. Filters include all themes, system Dark/Light themes and user-installed Custom themes. Sticky uses square corners and Spaced uses rounded corners. Browsing does not apply a theme; Enter or **Apply theme** confirms.

Twenty-three theme families, each available in the Sticky and Spaced layouts,
with a shared accent-color system that unifies GTK, terminals, rofi, Quickshell and
Hyprland. Change the accent color from the Highlight color control in the Control Panel or Control Center.

| Dark                  | Light              |
|-----------------------|--------------------|
| ARGVUS Dark           | ARGVUS Light       |
| Dracula               | Catppuccin Latte   |
| Gruvbox Dark          | Everforest Light   |
| Gruvbox High Dark     |                    |
| Matrix             | GitHub Light       |
| Monokai Dark          | Gruvbox Light      |
| One Dark              | One Light          |
| Rosé Pine             | Solarized Light    |
| Silver Dark           | Watercolor         |
|                       | Nord Light         |
| Slate Dark            |                    |
| Solitude              |                    |
| Sunset                |                    |
| Tokyo Night           |                    |
| Universe              |                    |

Spaced is a layout applied to any family, not a separate copy of the theme.
ARGVUS Dark and ARGVUS Light ship in `argvus-appearance`; every other family comes from its
own `argvus-theme-*` package. These packages are optional and can be installed individually,
for example `pacman -S argvus-theme-sunset` or `pacman -S argvus-theme-watercolor`.

The master package depends on `argvus-desktop` for desktop applications such as Kitty and on
`argvus-devtools` for bundled TUI tools such as ncdu. `argvus-pentest` remains an opt-in profile.

## Install

```sh
# Import the OrbitBits signing key and check its fingerprint
curl -fsSLo /tmp/orbitbits.gpg https://packages.orbitbits.com/keys/orbitbits.gpg
sudo pacman-key --add /tmp/orbitbits.gpg
pacman-key --finger DE28149E82A46E5182C42E716FC4906130203368
sudo pacman-key --lsign-key DE28149E82A46E5182C42E716FC4906130203368

# Add the OrbitBits repository
curl -fsSL https://packages.orbitbits.com/arch/orbitbits.conf \
  | sudo tee /etc/pacman.d/orbitbits.conf
echo "Include = /etc/pacman.d/orbitbits.conf" \
  | sudo tee -a /etc/pacman.conf

# Install
sudo pacman -Syu argvus
```

Optional packages:

```sh
# All official themes
pacman -Ssq '^argvus-theme-' | sudo xargs pacman -S --needed

# Optional applications and utilities
sudo pacman -S blueman starship kooha nwg-look
```

## Links

- Organization: [@argvus](https://github.com/argvus/)
- Official page: [argvus.orbitbits.com](https://argvus.orbitbits.com/)
- Documentation: [argvus.orbitbits.com/docs/](https://argvus.orbitbits.com/docs/intro/)
- Repository documentation: [docs/](./docs/)
- Development workflow: [DEVELOPMENT.md](./docs/DEVELOPMENT.md)
- Contributing: [CONTRIBUTING.md](https://github.com/argvus/.github/blob/main/CONTRIBUTING.md)
- Security policy: [SECURITY.md](https://github.com/argvus/.github/blob/main/SECURITY.md)
- Code of Conduct: [CODE_OF_CONDUCT.md](https://github.com/argvus/.github/blob/main/policies/CODE_OF_CONDUCT.md)
- AI usage policy: [IA_USAGE.md](https://github.com/argvus/.github/blob/main/policies/IA_USAGE.md)

## Related repositories

| Package | Repository |
|---------|------------|
| argvus-app-profiles | [argvus/argvus-app-profiles](https://github.com/argvus/argvus-app-profiles) |
| argvus-ferret | [argvus/argvus-ferret](https://github.com/argvus/argvus-ferret) |
| argvus-appearance | [argvus/argvus-appearance](https://github.com/argvus/argvus-appearance) |
| argvus-boot-splash | [argvus/argvus-boot-splash](https://github.com/argvus/argvus-boot-splash) |
| argvus-branding | [argvus/argvus-branding](https://github.com/argvus/argvus-branding) |
| argvus-shell | [argvus/argvus-shell](https://github.com/argvus/argvus-shell) |
| argvus-display | [argvus/argvus-display](https://github.com/argvus/argvus-display) |
| argvus-files | [argvus/argvus-files](https://github.com/argvus/argvus-files) |
| argvus-firewall | [argvus/argvus-firewall](https://github.com/argvus/argvus-firewall) |
| argvus-fonts | [argvus/argvus-fonts](https://github.com/argvus/argvus-fonts) |
| argvus-game-snake | [argvus/argvus-game-snake](https://github.com/argvus/argvus-game-snake) |
| argvus-games | [argvus/argvus-games](https://github.com/argvus/argvus-games) |
| argvus-hyprland | [argvus/argvus-hyprland](https://github.com/argvus/argvus-hyprland) |
| argvus-icons | [argvus/argvus-icons](https://github.com/argvus/argvus-icons) |
| argvus-launcher | [argvus/argvus-launcher](https://github.com/argvus/argvus-launcher) |
| argvus-lock | [argvus/argvus-lock](https://github.com/argvus/argvus-lock) |
| argvus-notifications | [argvus/argvus-notifications](https://github.com/argvus/argvus-notifications) |
| argvus-portal | [argvus/argvus-portal](https://github.com/argvus/argvus-portal) |
| argvus-power | [argvus/argvus-power](https://github.com/argvus/argvus-power) |
| argvus-session | [argvus/argvus-session](https://github.com/argvus/argvus-session) |
| argvus-viewer | [argvus/argvus-viewer](https://github.com/argvus/argvus-viewer) |
| argvus-wallpapers | [argvus/argvus-wallpapers](https://github.com/argvus/argvus-wallpapers) |
| argvus-theme-*, for example | [argvus/argvus-theme-dracula](https://github.com/argvus/argvus-theme-dracula) |

The Rust workspace, with the `argvus` command, the Control Center, the greeter source,
the configuration model and translations, lives in this repository (`crates/`).

## Donate to the development of ARGVUS

If [ARGVUS](https://argvus.orbitbits.com) is useful to you, please consider supporting the project's development. Your contribution helps maintain the infrastructure, including the ARGVUS domain, and supports the project's ongoing maintenance and evolution.

[CLICK HERE TO DONATE](https://argvus.orbitbits.com/#support)

<!-- | Contribution | Support |
|:---:|:---:|
| **US$ 1** | [Contribute](#) |
| **US$ 5** | [Contribute](#) |
| **US$ 10** | [Contribute](#) |
| **US$ 20** | [Contribute](#) |
| **US$ 50** | [Contribute](#) | -->

> The links above will be replaced by the respective [PayPal](https://paypal.com) payment links.

---

<div align="center">

Licensed under [GPL-3.0](./LICENSE)

</div>

`argvus layout-mode-menu` (SUPER + Shift + M) opens the layout selector over the active wallpaper. Choose Sticky or Spaced, then select one of four window and taskbar arrangements. Tab switches between the mode control and the cards. The selector’s corners follow the active window rounding setting. Arrows select within the focused group, Enter applies and Escape closes. Progress, pending state and retry messages appear in the selector. Applying a layout keeps the current wallpaper.
