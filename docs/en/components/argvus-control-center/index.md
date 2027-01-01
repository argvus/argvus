---
title: Control Center
description: Configure the persistent parts of your ARGVUS desktop.
---

## Current navigation and actions

The Home screen presents destinations grouped without bordered cards and without a separate heading. Use `/` for global search; the search field appears in the screen bar and results replace the current page. On Home, results appear after the first character. Use `↑`/`↓` to move through results and `Enter` to open one. About does not participate in global search.

Each page uses a shared layout: breadcrumb at the top, page content in the body, page actions and status in the strip above the footer, and contextual shortcuts in the footer. Page-level actions such as **Apply**, **Save**, **Update**, and **Update all** appear in the action strip when available. From the list, `Tab` moves focus through enabled page action buttons in their displayed order, then returns to the list; `Shift+Tab` moves in reverse and wraps back to the list. Arrow keys can also move between the list and action buttons, and `Enter` runs the focused action. Actions that apply to one item remain on that item's row or open after selecting it. In **Packages → Updates**, `Enter` on a package updates that package; **Update all** is a page action.

About uses the same screen frame, with its breadcrumb and shortcuts, tabs above a divider, and the document below.


Theme switching uses the wallpaper declared in the theme manifest.

The Control Center is ARGVUS's keyboard-first settings application. Use it when you want to configure the desktop rather than perform a one-time action.

Press `/` to search throughout Control Center except About and ARGVUS Welcome. Use ↑ and ↓ to select a destination and Enter to open it. The footer shows `/ Search`. On pages with a local filter, Ctrl+F opens that filter and `/` opens global search.

- `style` → `Appearance > Application Style`, `Appearance > Desktop Style`
- `shell` / `Shell` / `SHELL` → `System Administration > Users & Groups > Users > ana`


In **Session**, Components, Autostart and Logs place page actions in the shared action strip above the footer. From the list, `Tab` cycles through enabled action buttons in displayed order and returns to the list; `Shift+Tab` cycles in reverse. Arrow keys can also move between the list and actions; `Enter` runs the focused button. Status messages share this strip in Session, Storage and Audio.

## Control Center and Control Panel

| Use… | For… |
| --- | --- |
| **Control Center** | Themes, wallpapers, effects, layout, taskbar behavior, fonts, default applications, keyboard and input settings, language, region and system configuration. |
| **Control Panel** | Current status and frequent actions such as volume, brightness, network, notifications, power and session controls. |

The Control Panel can expose quick controls for a setting that is configured permanently in Control Center. For example, use the panel for a quick appearance or display action, and Control Center when you want to change the desktop configuration behind it. See Control Panel and [Where to configure things](/docs/user-guide/where-to-configure/).

## Main areas

The current Control Center home provides these areas:

The home is a catalog of destinations grouped in six cards. Each destination opens its page directly, and the search finds it under any card.

- **Appearance** — customize the desktop: Desktop Style (theme, appearance mode, accent color, wallpapers, icons and fonts), Application Style (terminal and launcher transparency), Taskbar, Control Panel and Widget Telemetry.
- **Desktop & Input** — configure the workspace: Hyprland (Windows: Rules, Spaces and Mode, animations, blur, borders, shadow and the installed version), Displays, Keyboard & Shortcuts and Mouse & Touchpad.
- **Preferences** — personal and regional settings: Language & Region (the language, time zone, formats and keyboard layout hub), Date & Time, Default Applications, Power and Session.
- **Hardware & Connectivity** — devices and connections: Hardware Overview, Network & Wi-Fi, Bluetooth, Audio, Storage and Printers.
- **System Administration** — manage the operating system: Packages, Services, Boot, Hostname, Users & Groups, Firewall and Notifications (Do Not Disturb).
- **Settings** — the Control Center itself, listed after the cards: Language (the user language) and Style (decorative icons and transparency). Press `s` to open it.
- **Tools & Diagnostics** — developer and maintenance tools: ARGVUS Welcome, Projects, Snippets (text saved for `argvus snippets`, typed with `SUPER + ALT + N`), SSH keys (key pairs in `~/.ssh` managed by `argvus keys`), GPG keys (the keyring managed by `argvus gpg`; gpg-agent uses pinentry-gtk), Capture, Dev Services, System Doctor and About ARGVUS.

When Do Not Disturb is enabled, notification pop-ups are closed and new notifications are kept for later. The Control Panel hides its notification history until Do Not Disturb is disabled.

## ARGVUS Welcome

Choose **Open ARGVUS Welcome** under **Tools & Diagnostics**, search for `welcome`, or run `argvus welcome`. Welcome is integrated into the Control Center and uses its single window. Enter opens the selected settings page; when finished, return to the guide with Esc. F6 Next checks off the current step and opens the next one in the same window. Esc only goes back, and Enter on the checklist always opens the selected page. O reviews the step again, S skips without checking it off, and F finishes the guide even with optional steps pending. Cancelling or returning does not complete a step. Existing progress is preserved.

The guide covers language and region, displays, hardware and drivers, network, audio, Bluetooth, appearance, power, default applications, and session startup. It never installs drivers or packages and does not apply system changes by itself. Progress is stored in `$XDG_STATE_HOME/argvus/welcome/progress.json` (or `~/.local/state/argvus/welcome/progress.json`).

After the desktop is ready, the session runs `argvus welcome --if-needed` for TTY, ARGVUS Greeter and other login managers. It opens Welcome unless per-user progress records `opened`, completion or dismissal. The first successful render saves `opened` in `${XDG_STATE_HOME:-$HOME/.local/state}/argvus/welcome/progress.json`, preventing reopening on later logins. It does not depend on `/etc/skel`. Existing accounts without that record also receive one automatic opening. Failures before rendering allow another attempt at the next login. Manual `argvus welcome` remains available.

The exact provider pages can depend on installed packages and permissions. Do not assume that a missing optional domain is a broken Control Center.

When the grid has more entries than fit on screen, a scrollbar appears along the right edge to show there is more below.

## Finding a setting

Search matches page titles, navigation paths, field labels, options and keywords. Search is accent-insensitive and accepts practical terms such as `theme`, `wallpaper`, `shortcut`, `mouse`, `monitor`, `network`, `user` and `DPI`. Exact title matches are ranked first, followed by a title prefix, any word of the title or category that contains the typed text, and finally keyword matches — so typing any part of a word (not only its start) can still find the destination.

The visible menu is capability-aware. A route can be absent when its provider is not installed, when the hardware is not available, or when the current session cannot provide the required capability. Search is therefore also a useful way to discover what this installation can configure.

The main settings tree currently includes:

| Area | Current destinations |
| --- | --- |
| Appearance | Desktop Style: theme, appearance mode, accent color, wallpapers, icons and fonts; Application Style: terminal and launcher transparency; Taskbar; Control Panel; Widget Telemetry |
| Desktop & Input | Hyprland (Windows: Rules, Spaces and Mode, animations, blur, borders and shadow), Displays, Keyboard & Shortcuts, Mouse & Touchpad |
| Preferences | Language & Region (language, time zone, formats, system locales and keyboard layout), Date & Time, Default Applications, Power, Session |
| Hardware & Connectivity | Hardware Overview (summary, CPU, GPU, memory, devices), Network & Wi-Fi, Bluetooth, Audio, Storage, Printers |
| System Administration | Packages, Services, Boot, Hostname, Users & Groups, Firewall, Notifications |
| Settings | Language (user language), Style (icons and transparency) |
| Tools & Diagnostics | Projects, Snippets, SSH keys, GPG keys, Capture, Dev Services, System Doctor, About ARGVUS |

Some of these are full pages and some are subpages reached through search or a domain summary. The exact list is determined by the installed ARGVUS providers.

**ARGVUS Control Center** stays at the top. The navigation path appears on its own line below it and starts with the Home card. `Hardware & Connectivity > Audio`

## What each area is for

### Appearance

Appearance is the main customization area. Its Desktop group holds the theme (with its Sticky or Spaced mode), the appearance mode, the accent color, the wallpapers, the icon theme and the Fonts page, and its Application Style group holds the terminal and launcher transparency. Taskbar, Control Panel and Widget Telemetry are listed directly under Appearance on the home and reuse Appearance's shared transparency page for their own surfaces. Blur is one global setting, under Hyprland > Blur, and it applies to every ARGVUS surface that has blur enabled. That page edits its Enable switch and the Hyprland blur values (Size, Passes, Brightness, Noise, Contrast, Vibrancy and Vibrancy darkness) as a draft, and nothing changes until **Apply** is selected. Animations works the same way under Hyprland > Animations: its Enable switch, the Custom curves (Bézier, Spring, Linear and Ease-out) and the five animation categories form one draft that is applied together with **Apply**. Bézier and Spring have editable parameters (the Bézier points and the spring mass, stiffness and dampening); Linear and Ease-out are fixed curves, so their page only lists their control points and cannot be edited. The style choices follow what Hyprland 0.56.2 draws: Opening and Closing offer slide, popin and gnomed, layer entrance and exit offer slide, popin and fade, and the workspace leaves offer slide, fade, slidefade, slidevert and slidefadevert. These controls coordinate with the appearance and session components instead of changing only the Control Center window.

### Taskbar

Taskbar configures the panel's position, the spacing around it and its windows, its height and border, the utility icon group, and the date/time blocks, plus its own transparency. It is listed under **Appearance** on the home. In Sticky mode, **Spaces > Bottom** defaults to `2`; Spaced keeps its `18`-pixel baseline.

**Height** chooses 24 (the default), 28, 32 or 36 pixels. **Border** has an **Enable** switch and a **Thickness** of 1 to 3 pixels, with 1 as the default. With the border off, the taskbar window, the right group and the MPRIS player have no border. These changes are a draft until **Apply** is selected. The applied height and border are kept when the theme changes; until they are applied, the theme decides them.

The **Icons** page opens **Optional modules**, **Workspace presentation**, **Launcher** and **Utilities**. Optional modules can be shown or hidden individually: audio player, Focus, launcher, network, power profile, keyboard layout, memory, CPU and temperature readings, date, clock, battery, system tray, notifications, removable devices, recording, Bluetooth, audio input/output, keep-awake and ARGVUS Wellness (only when the optional `argvus-wellness` package is installed). Workspaces remain available and can show their names (the default) or application icons. The focused-window title, Settings and Power actions are always available. Launcher visibility is controlled in Optional modules; its submenu changes the custom icon. Changes take effect after **Apply**, which restarts the taskbar.

### Control Panel

Control Panel configures the visibility and order of its quick-action cards, plus its own sessions and transparency.

The page opens and accepts input as soon as the card settings are read. The cards that depend on hardware (Bluetooth and Brightness) are checked in the background: until that check finishes they keep the availability last seen in this window, and the list updates on its own when the result arrives.

### Widget Telemetry

Widget Telemetry configures the system-information widget's sessions and transparency.

### Fonts

Fonts is reached from **Appearance > Desktop Style > Fonts**. It lets you select a family and size for the taskbar, telemetry/system information, Control Panel, ARGVUS system interface, applications, terminal and browser. It also exposes font rendering settings such as antialiasing, hinting, subpixel mode and DPI. The default primary family is IBM Plex Mono; individual targets can be changed independently and restored from the Fonts page.

Taskbar font size applies immediately. Size 13 preserves the individual icon sizes.

**Size** (8–32): `←` / `→`, `−` / `+` → **Apply** · `Enter` → `8–32` → `Enter`.

### Default applications

Default applications selects installed programs for roles such as terminal, file manager, text editor, terminal editor, browser, image viewer, PDF viewer, video player, audio player, archive tool and launcher. The selection is saved by ARGVUS and may update standard XDG associations. TUI file managers use the selected terminal editor when opening text files; graphical text editors remain the default for desktop file associations.

**ARGVUS Files** is one of the file manager choices. It is installed with `argvus`. Superfile (`spf`) stays the default until you choose another file manager; after you choose ARGVUS Files, SUPER + Space opens it.

**ARGVUS Viewer** is the default image viewer and PDF viewer. It is installed with `argvus`. Defaults you saved before are kept; **Reset Defaults** selects it.

### Snippets

Snippets is the page for the text that `argvus snippets` types with `SUPER + ALT + N`. It is in **Tools & Diagnostics → Snippets** (search `snippets` or run `argvus control-center snippets`).

- **New snippet** — type a **Name** and a **Content**, then **Save snippet**. A name that already exists replaces that snippet's content.
- **Saved snippets** — listed with their position (`1  email`) and the content on one line. Enter on the content edits it. **Type** types the snippet, and **Remove** asks for confirmation.
- **Open picker** — opens the same picker as `SUPER + ALT + N`.

Typing starts 3 seconds after you press Enter, because the Control Center itself has the focus at that moment. Click the field that should receive the text within that time. The page only edits one-line content; a multi-line snippet can be created in a terminal with `argvus snippets add`.

The page reads the entries from `argvus-config` and writes them through `argvus snippets`, so the launcher keeps the validation. When `argvus snippets` is not installed, the page says so.

### SSH keys

SSH keys is the page for the key pairs that `argvus keys` manages. It is in **Tools & Diagnostics → SSH keys** (search `ssh keys` or run `argvus control-center ssh-keys`).

The page has four parts, from top to bottom:

```
Search        filters the key pairs by name or comment
Generate      name, type and the Generate key pair action
Keys          one block per key pair; a scrollbar appears when they do not fit
Actions       Refresh and Unload all keys from agent
```

#### How to use it

1. Open **Control Center → Tools & Diagnostics → SSH keys**. From the Home, you can also search for `ssh keys`.
2. **Find a key:** press `Ctrl+F`, then type to show only the pairs whose name or comment matches. `Enter` ends the search and runs the highlighted row, as in the other lists, so check the row before pressing it; `Esc` clears the search.
3. **Create a pair:** in **Generate**, select **Name**, press `Enter`, type the name and press `Enter` again. Select **Type** and press `Enter` to switch between `ed25519` and `rsa`. Select **Generate key pair** and press `Enter`. The new pair appears under **Keys** at once, without a passphrase.
4. **Copy the public key:** in the pair's block, select **Copy public key** and press `Enter`. The contents of the `.pub` file go to the Wayland clipboard, ready to paste into a server's `authorized_keys` or a Git host. The private key is never copied. This needs `wl-clipboard` (`wl-copy`); without it, the page says the key was not copied.
5. **Load a pair into the agent:** in the pair's block, select **Load into agent** and press `Enter`. A key without a passphrase is loaded at once, with no window. A key with a passphrase opens an ARGVUS terminal, where OpenSSH asks for it; close the terminal with `Enter` when it says the key is loaded. The page checks the agent every few seconds while it is open, so the row changes to **Unload from agent** by itself. To update at once, use **Refresh** in **Actions**.
6. **Remove a key from the agent:** in the pair's block, select **Unload from agent**. To remove every key, use **Unload all keys from agent** in **Actions**. The key files stay on disk.
7. **Delete a pair:** in the pair's block, select **Delete** and press `Enter`. The confirmation focuses **Cancel**, so a stray `Enter` does nothing. Press `y` to confirm, or `n`/`Esc` to cancel. A key that is loaded in the agent cannot be deleted; unload it first.

Moving around: `↑`/`↓` or `j`/`k` move through the list, `Enter` activates a row, `Esc` goes back and `?` shows help. `Tab` moves focus from the list through enabled action buttons in displayed order and returns to the list; `Shift+Tab` cycles in reverse. Arrow keys can also move between the list and actions, and `Enter` runs the focused button.

Passphrases are never typed into the Control Center and never passed as command arguments. The page reads the list with `argvus keys list` and writes only through `argvus keys`. When `argvus-keys` is not installed, the page says so.

#### Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| `Could not open a connection to your authentication agent` after **Load into agent** | The terminal did not receive the agent socket. Hyprland keeps the environment it started with, and the agent may have started later. Update `argvus-launcher`, which falls back to `$XDG_RUNTIME_DIR/ssh-agent.socket`, and check `systemctl --user status argvus-ssh-agent.service`. |
| **Agent** shows `Agent unavailable` | The launcher cannot reach the agent. Check the service as above. |
| The page says `argvus-keys is not installed` | Update the `argvus` package: `argvus keys` is a subcommand of it. |
| **Delete** shows an error | The key is loaded in the agent, and it is kept. Unload it first, then delete it again. |

### GPG keys

GPG keys is the page for the keyring that `argvus gpg` manages. It is in **Tools & Diagnostics → GPG keys** (search `gpg keys` or run `argvus control-center gpg-keys`).

The page has these sections, from top to bottom:

```
Pinentry         the pinentry gpg-agent uses, for information only: pinentry-gtk
Generate key ▾   full name, e-mail, comment, algorithm, key strength, expiration date,
                 passphrase, and the Generate key and Cancel actions (expanded at first)
Import ▾         Import public key… and Import private key… (expanded at first)
Keys ›           the keyring, on its own page, with the search at the top
```

`▾` marks an expanded section and `▸` a collapsed one. `Enter` or `Space` expands or collapses it.

#### How to use it

1. Open **Control Center → Tools & Diagnostics → GPG keys**. From the Home, you can also search for `gpg keys`.
2. **Pinentry** is fixed to `pinentry-gtk`. The page only shows it. The first time a key is generated, ARGVUS writes that pinentry into `gpg-agent.conf`, between its own marker lines, and keeps your other lines. If you already wrote a `pinentry-program` line outside those markers, generation stops with an error so that you can remove that line.
3. **Create a key:** in **Generate key ▾**, type **Full name** and **E-mail**. Both are required, and **Generate key** stays disabled until both have text. **Comment** is optional. The user ID becomes `Name (comment) <e-mail>`.
   - **Algorithm** switches between **RSA** and **DSA ElGamal**. A DSA key gets an ElGamal encryption subkey; an RSA key gets an RSA one.
   - **Key strength** cycles through the sizes of the algorithm: RSA 1024, 2048 and 4096; DSA 1024, 2048 and 3072. gpg does not create DSA keys above 3072 bits, so 4096 is not offered for DSA.
   - **Expiration date** opens its own page. Type the date in the layout of your language: `DD/MM/YYYY` in Portuguese, Spanish, French, Italian, German and Russian; `YYYY/MM/DD` in English, Chinese, Japanese and Korean. The date must be after today. Turn on **Never expires** to make the key permanent; the date field is then disabled and not used.
   - **Passphrase** opens its own page. **Protect with a passphrase** is on by default; type the **Passphrase** and then **Confirm passphrase**. The two must match. Turning protection off clears both fields, and the page asks for confirmation before it generates an unprotected key.
4. Select **Generate key** and press `Enter`. The key gets a signing key and an encryption subkey. The passphrase is sent to the launcher on its standard input, never as a command argument. If generation fails, the other fields stay, but the passphrases are cleared and must be typed again.
5. **Cancel** clears every field of the form and returns the dates and sizes to their defaults.
6. **Import:** in **Import ▾**, choose **Import public key…** or **Import private key…**. The file manager opens so that you can choose the file. A private key asks for confirmation first, and its passphrase is asked by gpg when the key is used. If the file manager is a graphical one, it cannot report the file to the page; the page then opens a field where you type the path.
7. **Keys ›** opens the keyring. Each key shows its identity, fingerprint, type, expiry and whether its private key is in the keyring. Each key has these actions:
   - **Edit key ›** opens the key's own page (described below).
   - **Export public key…** asks for a file path, proposed as `~/<fingerprint>.asc`. The file is created with mode `600`. An existing file is never replaced.
   - **Export private key…** appears only for keys with a private part. It asks for confirmation, then for a file path, proposed as `~/<fingerprint>-private.asc`. The file is created with mode `600`.
   - **Copy public key** and **Copy fingerprint** copy to the Wayland clipboard with `wl-copy`.
   - **Delete key…** asks for confirmation, with the focus on Cancel. It removes the key and its private part.
8. **Find a key:** on the **Keys** page, the search bar at the top filters the keys. Type to narrow the list; the search matches the identity (which includes the comment) and the fingerprint. `Esc` clears the search.
9. **Edit key ›** shows the key's details, then these actions:
   - **Expiration date ›** changes the expiry of the key and of each of its subkeys. Use **Never expires** to remove the expiry. **Apply** saves the change.
   - **Change passphrase** asks the old and the new passphrase in the pinentry window.
   - **Sign key with ›** certifies this key with one of your other keys that has a private part. The signer's passphrase is asked. The page asks for confirmation first.
   - **Revoke key ›** lists the reasons: no reason, key compromised, key superseded, key no longer used. Each one asks for confirmation. A revoked key cannot be used any more.
   - **Trust** sets how far you trust the key: not set, marginal, full or ultimate.
   - **Publish to keyserver…** sends the public key to the keyserver set in `gpg.conf`, after confirmation. **Fetch from keyserver** downloads the key from that keyserver.

Moving around: `↑`/`↓` or `j`/`k` move through the list, `Enter` activates a row, `Esc` goes back and `?` shows help.

Passphrases are typed only into the masked fields of the passphrase page, or into the pinentry window. The page sends the generation passphrase to `argvus gpg` on standard input, and the launcher hands it to gpg on a file descriptor, so it never appears in the process list, in a command argument or in the logs. Key changes run in the background; while one runs, the others wait. The page reads the keyring with `argvus gpg list` and writes only through `argvus gpg`. When `argvus gpg` is not installed, the page says so.

Not in the page yet: searching the keyserver for a key by name or e-mail. Use **Fetch from keyserver** with a known fingerprint.

#### Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| The page says `argvus gpg is not available` | The installed `argvus-launcher` predates the GPG command. Run `argvus gpg list` in a terminal: `unknown command` means the package must be rebuilt and installed. Keys also need `gnupg`. |
| **Generate key** stays disabled | Type both **Full name** and **E-mail**. |
| A status line says `argvus-gpg: pinentry-gtk is not installed` | Install the `pinentry` package, which provides `pinentry-gtk`. |
| Generation stops with a `pinentry-program` error | `gpg-agent.conf` sets a pinentry outside the ARGVUS block. Remove that line; ARGVUS then writes its own. |
| **Pinentry** shows `Not set` | gpg-agent uses its built-in default until the first key is generated from the page. |
| The page says the installed `argvus-launcher` is older than the Control Center | Reinstall `argvus-launcher`: run `make build` and then `make install` in its repository, and reopen the page. The key actions stay off until the versions match. |
| The file manager opens, but the page asks for a path | The file manager is a graphical one and cannot report the chosen file. Type the path in the field. |
| **Copy public key** says it could not copy | `wl-copy` is not installed or the Wayland session is not available. Install `wl-clipboard`. |
| **Edit key ›** says the key is no longer in the keyring | The keyring changed since the page opened. Go back to **Keys ›** and refresh. |
| A status line shows `argvus-gpg: ...` | The launcher refused the action, and the text gives the reason, such as an invalid expiry, a file that already exists, or a missing `--yes`. |
| An action waits and nothing happens | The pinentry window is hidden or was not opened. Check the session exposes `WAYLAND_DISPLAY` or `DISPLAY`. |
| The import is refused | The file contains no key of the kind chosen. Public keys go through **Import public key…**; private keys through **Import private key…**. |

### Capture

Capture is the settings page for [ARGVUS Capture](/docs/components/argvus-capture/). It is in **Tools & Diagnostics → Capture** (search `capture`, or run `argvus control-center capture`). The header shows `Tools & Diagnostics > Capture`.

The page has two groups. **Images** sets **After selecting a region** (Annotate, Save and copy, Copy or Wait for an action key), **Include the pointer in images**, **Delay** and **Images folder**. **Recordings** sets **Frame rate**, **File format**, **Record the system sound**, **Record the microphone** (When it is not muted, Always or Never) and **Recordings folder**. Each change is saved at once and the next capture uses it. **OCR** opens the OCR page of Assistive Tools for the text languages. The row appears only when `argvus-assistive-tools` is installed. See the [ARGVUS Capture](/docs/components/argvus-capture/) page for the defaults and the files.

### Language & Region

This card lists Language (the ARGVUS interface language), Regional Locale, Time Zone, Date & Time, System Locales and Keyboard Layout. Language opens the 18-language selector; Regional Locale sets the locale used for regional formats and third-party applications. The keyboard pages also hold the variant and console keymap. The home search also exposes keyboard shortcuts and mouse/touchpad settings as direct settings routes.

The language list discovers installed catalogs and shows native names for all 18 supported ARGVUS interface languages. Interface language does not depend on generated system locales.

**Preferences > Language & Region > Language** saves `ARGVUS_LANGUAGE` in `$XDG_CONFIG_HOME/locale.conf` (default `~/.config/locale.conf`), for example `ARGVUS_LANGUAGE=pt-PT`. It changes ARGVUS applications and surfaces while preserving `LANG` for regional formatting and third-party applications. The Control Panel, Taskbar, Widget Telemetry and Dock reload the language in place at once; start a new session to apply the language throughout session components. Selecting an interface language does not require administrator authorization or `locale-gen`.

The separate **Regional Locale** preference saves `LANG` and requires a generated system locale. It controls regional formats and the language used by third-party applications. An unconfigured ARGVUS interface uses English.

**System Locales** changes `/etc/locale.gen` and runs `locale-gen`, so applying it requires administrator authorization. A persistent **[WARN]** notice at the top of the page identifies pages with administrative settings. The same notice covers time zone, date/time, hostname, console keymap, account and group editing, firewall, system services, CPU governor, power profiles and policies, boot configuration, package operations, snapshots and protected network changes. Personal preferences, user services and read-only pages do not receive this notice. The notice is informational; authorization is requested only when an action needs it.

### Hardware and displays

When the corresponding capabilities are installed, the Control Center can show hardware information such as CPU, GPU, memory, power and devices. The input page configures mouse and touchpad behavior; the display area handles monitor resolution, refresh rate, scale, position, orientation, primary display, VRR and HDR where supported by the running session. Display changes apply immediately. After a change that can leave the screen unusable (resolution or refresh rate, position, mirroring, disabling a monitor, color depth) or after **Apply**, Control Center asks whether to keep it, with the focus on **Revert**: press `y` to keep it; `n`, `Esc` or `Enter` revert it, and without an answer within 15 seconds the previous configuration comes back automatically. Removing the saved configuration of a disconnected monitor and deleting a profile ask for confirmation; profiles open their own page with **Apply profile**, **Rename** and **Delete profile**. The layout is saved through `argvus config monitor-set`, `monitor-primary`, `monitor-workspaces` and `monitor-remove`, so the canonical `/displays` section of `config.json` is the only source of the monitor layout. Only the profile catalog stays in `display/config.toml`.

### Connectivity and audio

The network area exposes the installed network provider's status and connection pages, including Wi-Fi, Ethernet, VPN, DNS and proxy routes when available. The firewall is listed under **System Administration**. Bluetooth is conditional on Bluetooth support. The audio area is provided when its optional capability is enabled and integrates with the installed audio service.

The **Network & Wi-Fi** home and its **Status** page fill in as each NetworkManager query answers, instead of after the slowest one: the device list first, then the radio, the connected interfaces' addresses and DNS, the saved connections and the Wi-Fi networks NetworkManager already knows (a new scan only runs from the Wi-Fi page with `r`). Until the device list arrives the rows say *Loading...*, and the Wi-Fi switch is only offered when the computer has a Wi-Fi card. Starting an action (the Wi-Fi switch, connecting, DNS) while a page is refreshing replaces the refresh, and the page refreshes again when the action ends.

#### Connections, inspired by nmtui

**Network & Wi-Fi > Connections** lists every NetworkManager connection profile, grouped by type, with the device it is active on (`★ Active · eno1`), whether it is a port of a bridge, bond or team, and whether it is read-only. `Enter` opens the profile in the editor, `a` connects or disconnects it, `Ctrl+F` filters by name and `r` refreshes. **Activate a connection** is the same list where `Enter` brings a profile up or down, as in `nmtui`. The detail pages of an interface, a saved Wi-Fi network and a VPN have an **Edit connection** row that opens their profile.

**Add connection** creates Ethernet, Wi-Fi, Hotspot, DSL (PPPoE), Bridge, Bond, Team, VLAN, IP tunnel, Loopback and WireGuard profiles, and one VPN profile per installed NetworkManager VPN plugin (OpenVPN has its own form; other plugins edit their settings as `key=value` entries). It also imports a WireGuard `.conf` or a plugin file such as an `.ovpn` (`nmcli connection import`). Team needs the `libteam` package, DSL needs `ppp` and a VPN needs its plugin (for example `networkmanager-openvpn`); without them the row is disabled and says what to install. WEP, InfiniBand, MACsec and Open vSwitch are not offered.

The editor is one list of foldable sections: **General** (name, interface, connect automatically, priority, available to all users, metered), the type's own settings, **IPv4** and **IPv6** (method, addresses, gateway, DNS servers, search domains, routes, ignore automatic DNS or routes, never use as the default route, route metric, privacy extensions, address generation). Choices and numbers change with `←/→`; `Enter` types a value; lists (addresses, DNS, routes, allowed IPs) open their own page, where `Enter` edits an entry, clearing it removes it and **Add entry** appends one. Fields that do not apply to the chosen method are shown disabled. A bridge, bond or team picks its Ethernet **Ports** on a sub-page; WireGuard edits its **Peers** on a sub-page and can **Generate key pair** (with `wg`, from `wireguard-tools`, a dependency of the `argvus` package); the public key of the private key is shown below it.

Nothing reaches NetworkManager until **Save**, which stays disabled while nothing changed or while a field is invalid, and then says which field and why. Only the settings that changed are written. Saving a connection that is active asks first and then reconnects it, so the new settings apply at once (this can briefly interrupt the network). `Esc` with unsaved changes asks before discarding them. **Delete connection**, in the Danger zone, asks for confirmation with the focus on Cancel; deleting a bridge, bond or team also deletes its ports.

Passwords, private keys and preshared keys are never read back: their rows say *Unchanged* until a new value is typed, and the new value is shown masked. They are written through the standard input of `nmcli connection edit`, never as command arguments. Changes run as the session user: local members of `wheel` are allowed by NetworkManager's polkit rule, and other users are asked for the administrator password by the session's polkit agent.

### Power and session

Power provides the system power controls and policy pages available to the installation, including the Keep Awake toggle. When enabled, Keep Awake prevents the ARGVUS idle policy from starting automatic screen-lock and display-power timers. Session exposes ARGVUS session status, components, autostart, diagnostics and logs. On **Power**, the shared action strip above the footer holds **Suspend**, **Hibernate** and **Refresh** (`r` refreshes too): `Tab` or `←/→` move to it, `Enter` runs the focused button, `↑`/`↓` bring the focus back to the list, and `Esc` goes back. Suspend and Hibernate ask for confirmation first. These pages may require system permissions and should be distinguished from the quick actions in the Control Panel.

### System tools

The system section can expose boot information, packages, services, storage, diagnostics, user/group administration and system information. These are administrative or diagnostic tools; a page may be read-only or require authorization depending on the operation.

**Services** has four pages: system units, user units, failed units and the journal (Logs). Each unit list shows a `Filter:` line, which `f` cycles, and a `Search:` field in the shared screen bar, focused with `Ctrl+F` (the slash key is not used for this local search). Each unit shows its Active and Enabled state as filled or empty dots. The system and user lists also include installed services that are not running or loaded, such as disabled ones, so you can find and enable them. Templates (`name@.service`), aliases and static units that are not loaded are left out. In Logs, `b` switches between the current and the previous boot, `u` cycles the unit and `p` cycles the priority; the `Filter:` line shows the values in use. `Enter` opens a unit or a log entry.

**Dev Services** reports three development-facing sources in one read-only page: the current user's systemd services, the TCP ports currently listening (`ss`), and the running containers from any installed container runtime (Podman, Docker). It only appears on the Home grid when at least one of these is available on the system — a machine with no systemd user session, no Podman and no Docker does not show the entry. `r` refreshes the three sources independently, so a slow or failing one (for example a container runtime that stopped responding) does not block the others from showing their data.

**Packages** is grouped by source. **Official Repositories** and, when an AUR helper (`paru` or `yay`) is installed, **AUR (Arch User Repository)** each open **Install**, **Remove** and **Update**; **Cache**, **History**, **Downgrade** and **Mirrors** follow. The three tasks share one screen: the **Search** box fixed at the top takes the letters you type, and the packages are listed under it in the **Results** block (**Updates** on Update), where an empty list says why (for example **No results**, **No matching items** or **No pending updates**). **Install** searches the repositories (`pacman -Ss`) or the AUR when you submit the search from the shared screen bar with `Enter`; **Remove** lists the installed packages (the AUR list shows the packages built outside the repositories, `pacman -Qm`, and while the AUR menu is shown they leave the Official list); **Update** lists the pending updates (`checkupdates`, or `paru -Qua`/`yay -Qua` for the AUR). On a package, `Enter` runs the task of the screen (on an Official Update row it plans the full system upgrade, with the same confirmation as **Upgrade all**, because Arch does not support partial upgrades; AUR rows update that package with the helper) and `→` opens the package page, with **Install** (or **Reinstall**) and, in its **Danger zone**, **Remove**; `←` or `Esc` go back. **Official Repositories → Remove** starts with **Orphans**, where `Space` marks packages, `Enter` opens one and **Remove marked** removes them together. From the Update results list, `Tab` moves to the shared page action strip above the footer (**Upgrade all** and **Refresh** on Official Repositories, or **Upgrade all (AUR)** on the AUR), `←`/`→` move between its buttons, `Enter` runs the focused one and `↑`/`↓` (or typing) bring the focus back to the list; **Upgrade all** is dimmed and skipped while no update is listed. **Refresh** only checks the pending updates again (`checkupdates`, with its own database); it needs no administrator password or confirmation and does not change the system databases. The breadcrumb and the global search follow the same path, for example **Packages > Official Repositories > Remove > Orphans**. The cache cleanups are in the Danger zone of the Cache page, and **Mirrors → Configure mirrors** sets the reflector options before **Generate preview**. Every package operation shows its plan, or for the AUR the PKGBUILD warning, and asks for confirmation (`y` confirms, `n` or `Esc` cancels) before it runs, and its output is shown while it runs. AUR operations run the helper as your user (`-S <package>` to install or update one, `-Sua` to update all); AUR removals use the same `pacman -Rns` as the official packages. When other installed packages depend on the package you remove (official or AUR), the confirmation names them and offers two ways: **Remove only** the selected package (`pacman -Rdd`, which skips the dependency checks, so the packages that need it may stop working) or **Remove with dependents** (`pacman -Rcns`, with the number of packages it removes). The focus starts on **Cancel**, which keeps every package; `Enter` runs the focused row and there is no `y` shortcut in this choice.

The top **Search** bar owns the package query. `Ctrl+F` focuses it without clearing its text; typing also moves focus there. Edit with the arrow keys, `Home`, `End`, `Backspace`, `Delete` or paste. In **Install**, `Enter` submits a repository/AUR query even when previous results exist, then moves focus to the results; official searches require a non-empty query and AUR searches require at least two characters. Editing an Install query cancels its pending request and clears its old results; a new request waits for `Enter`. In **Remove**, **Update** and **Orphans**, editing filters the loaded list immediately without another repository query. `↓` moves from Search to results, `↑` on the first result returns to Search, and `Esc` in Search returns to the list while preserving the query. `Enter` on a result performs that package's action. The Update action bar remains reachable by `Tab`, and `Ctrl+F` returns from it to Search.

All operations in **Packages** open an integrated interactive terminal: official packages, AUR, cache cleanup, mirrors and repository/key changes. Answer the program's prompts by typing and pressing `Enter`; pacman runs without `--noconfirm` in this terminal. `Esc` hides the view and keeps the process running. `F8` reopens the same session from any Packages page; **Show terminal** is also available in its menus. The footer shows whether the transaction is running, completed or failed. After a successful command, `Done!` appears inside the terminal after its final output, including when the terminal was hidden. `Shift+PageUp` / `Shift+PageDown` scroll the history, `Shift+End` returns to live output, and `Ctrl+C` sends an interrupt to the child process. While the terminal is focused, `q` and `?` are input rather than global shortcuts. Output, ANSI colours and the cursor are preserved, and resizing updates the child terminal. The history retains up to 10,000 lines until the next operation or the application exits. Only one transaction runs at a time; hiding its terminal does not allow the application to quit while it is running. No free shell is opened.

The upgrade preview reads the existing sync databases (`pacman -Su --print`) without changing them or requiring root. After confirmation, the full upgrade runs `argvus update apply`, which runs `pacman -Syu` through the privileged helper (`pkexec`); the databases are synchronized only as part of that upgrade, and synchronization can reveal additional updates. Package installation, removal, cache cleanup, downgrade, repository/key changes and mirror writes also use that privileged helper. AUR helpers continue to build as your user.

**Official Repositories → Repositories** adds and manages unofficial pacman repositories. **Add** is a draft: choose the **Source** of the configuration (**URL** of a `.conf` file, **Text** typed or pasted in a multi-line editor, or **Form** with **Name**, **Server** and **SigLevel**, written in the Arch Wiki layout) and, under **Signing key**, a **Key** from a **URL** or **Text** (or **None**). Choices move with `←`/`→` or `Enter`; text fields open an editor where `Enter` saves a single line, `Ctrl+S` saves several lines, pasting works and `Esc` cancels. Downloads accept only `https://` addresses. **Review and add** downloads and checks everything as your user and then asks for confirmation, listing the repositories, servers and SigLevel and the key's user ID and fingerprint in groups of four, to compare with the one the repository publishes. Confirming imports the key and signs it locally (`pacman-key --add`, `--lsign-key`), writes `/etc/pacman.d/<name>.conf` (named after its first section) and adds `Include = /etc/pacman.d/<name>.conf` to `/etc/pacman.conf` (an existing commented line for the same file is enabled instead). Afterwards the Control Center offers the full upgrade (`argvus update apply`, which runs `pacman -Syu`), so the new databases are synchronized without a partial upgrade. Leaving **Add** with a draft asks before discarding it. **List** shows every unofficial repository, written in `pacman.conf` itself or included from `/etc/pacman.d/`, enabled or disabled; official sections are never listed. A repository page shows its file, SigLevel, servers and recorded key, an **Enabled** toggle and, in the **Danger zone**, **Remove**. Disabling comments the `Include` line, or prefixes each line of an inline section with `#argvus-off `; removing deletes the line or the section and the included file. Repositories of the same included file are enabled, disabled and removed together. When the Control Center imported the key, **Remove** also offers removing it from pacman's keyring (`pacman-key --delete`). Every change to `/etc/pacman.conf` keeps a backup next to it (`pacman.conf.argvus-backup-…`), and installed packages are never removed. Before the Control Center changes a bootloader file (`/etc/default/grub` or `loader.conf`), the mirror list or the logind drop-in, it writes the same kind of copy next to that file. Only the five most recent copies of each file are kept; older ones are deleted when a new copy is written, and a copy keeps the permissions of the original.

### Users and groups

When the account provider is available, open **Control Center → System Administration → Users & Groups → Users** or search for **users**. The interface can list normal and system accounts, create a user, edit account metadata, manage supplementary and primary groups, change or lock a password, unlock it, require a password change at the next login, set or remove an avatar, and enable automatic login.

User creation asks for a username, full name, shell, supplementary groups and an optional password confirmation. A blank password creates the account with its password locked; it does not silently create a usable password. A user page groups the account fields (full name, shell, primary and supplementary groups, followed by **Save changes**), the **Automatic login** toggle, the **Password** actions (change, lock, unlock, require a change at the next login) and the **Avatar** actions. Username, UID / GID and home directory are shown for information only. The **Danger zone** at the end holds the separate destructive actions to delete the account while keeping its home directory or to delete the home directory as well. Read the confirmation text carefully before choosing the latter. Account operations are privileged and may open the system authorization prompt. Avatars can be consumed by the greeter through the account's standard face image integration.

**Automatic login** starts the selected account's session at the next boot without showing the login screen, the same convention GNOME, LightDM and SDDM use for this feature: no password is stored anywhere. Enabling it for one account disables it for any previously configured one (only one account can auto-login at a time). It applies once, at the next boot; after a manual logout the normal login screen returns for the rest of that session. The toggle is applied immediately, with a confirmation prompt, and is only available to administrators.

Groups have their own list and edit pages, including member management and group deletion. The Control Center does not replace the system's account policy: protected system accounts and operations requiring authorization remain subject to the operating system's restrictions.

### Control Center settings

**Settings** is the last entry of the home. Its **Language** page sets the user language through locale.conf, and its **Style** page controls the decorative icons and the Control Center transparency. Style does not hold blur: blur is a global Hyprland setting, under Hyprland > Blur. The Style page changes the settings application's presentation; it is not a switch that disables ARGVUS services or removes settings providers. Saving the icons can require authorization, while the visual change is applied to the current application. Esc on Style returns to the Settings page, and Esc there returns to the home.

### About ARGVUS

**About ARGVUS** is in **Tools & Diagnostics → About ARGVUS** (search `about`, `hardware` or `firmware`, or run `argvus control-center about`). It has five tabs, switched with `Tab`/`Shift+Tab`, `←`/`→` or `h`/`l`: **System & Hardware**, **About**, **Donate**, **Credits** and **Copyright**. The header shows the full path, for example `Tools & Diagnostics > About ARGVUS > System & Hardware`.

The **About** tab lists only the **ARGVUS applications**, by their full names (among them **ARGVUS Greeter**, the graphical login screen, and the optional **ARGVUS Snake**), each with a short description, followed by the project and support links. In every About tab, `↑` and `↓` (or `k` and `j`) scroll the text one line at a time; the selection moves to a link on screen only when the page cannot scroll further in that direction. `Enter` opens the selected link only when it is visible on screen, and `Home` and `End` go to the real top and bottom of the page.

**System & Hardware** is read-only and groups the facts of this machine in three sections, with the values aligned in one column:

| Section | Fields |
| --- | --- |
| Boot | Firmware (vendor, version and date), Type (UEFI or Legacy (BIOS)), Secure Boot (UEFI only), Virtualization, Bootloader |
| System | ARGVUS, Hostname, Operating system, Distributor, Kernel, Architecture, Window manager (Hyprland), Compositor (Wayland), GPU driver, GTK, Theme (with Dark or Light), Displays (one line per monitor), Audio (PipeWire), Shell (Quickshell), Login (greetd), Init (systemd), Packages, Uptime, Locale |
| Hardware | Battery (one line per battery), CPU (with its maximum frequency), Threads, Cores, GPU, Memory (used / total), Swap, Storage, Model (only when it differs from the motherboard), Motherboard |

Every value is read from the running system, without privileges, and the page works the same on any machine. A value that cannot be read is shown as `N/A`, and a line that does not apply is left out:

- **Firmware**, **Model** and **Motherboard** come from DMI (`/sys/class/dmi/id`); placeholder values such as `To be filled by O.E.M.` are ignored. **Type** and **Secure Boot** come from `/sys/firmware/efi`, and **Virtualization** from `systemd-detect-virt`.
- **Bootloader** is read from the `LoaderInfo` EFI variable, which systemd-boot, Limine and other bootloaders that follow the Boot Loader Interface publish. GRUB does not publish it, so it is recognized by `/boot/grub` (or `/efi/grub`) and shown with the version of the `grub` package.
- The versions of ARGVUS, Wayland, Mesa, PipeWire, Quickshell, greetd, systemd and GRUB come from one `pacman -Q` query and are shown without the epoch and package release (`1:25.2.3-1` becomes `25.2.3`). The Hyprland version comes from `hyprctl version`, or from the package when no session answers.
- **GPU driver** names the driver bound to each DRM card in `/sys/class/drm`. A proprietary driver shows its module version (for example `nvidia 580.82.07`); an in-kernel driver shows the Mesa version (for example `amdgpu (Mesa 25.2.3)`).
- **Displays** lists the active monitors from `hyprctl monitors -j`: connector, resolution, refresh rate and scale (the scale is left out at 1).
- **Packages** counts all installed packages, the explicitly installed ones and the foreign ones (AUR or built locally), from `pacman -Qq`, `-Qqe` and `-Qqm`.
- **Uptime** comes from `/proc/uptime` and is the value when the page was opened. **Locale** comes from `LANG` in `/etc/locale.conf`.
- **Battery** lists the batteries of the computer from `/sys/class/power_supply`, selected by type, so peripherals such as wireless mice are not counted. Each line shows the charge, the state, the health (full capacity compared with the design capacity) and the charge cycles when the firmware reports them. A machine without a battery shows **Not detected**.
- **CPU** adds the highest maximum frequency among all cores (cpufreq), which is the rated maximum on hybrid processors; it is left out where cpufreq is not available, as in most virtual machines. **Threads** and **Cores** come from `/proc/cpuinfo`.
- **Memory** and **Swap** come from `/proc/meminfo` (zram included); a system without swap shows **Disabled**.
- **Storage** describes the disk under `/`: its model, its kind (NVMe, SSD, HDD or eMMC/SD; virtual disks show no kind), the file system and the used and total space. The disk is found through partitions, LUKS and LVM down to the physical device.

The values are read in the background the first time the page is drawn, so neither the Control Center start nor the page opening waits for them; the tab shows **Loading system information...** meanwhile. Press `c` on this tab to copy the whole report as plain text to the clipboard (with `wl-copy`), for example to paste it in a bug report.

## Search and optional capabilities

The home screen has a searchable registry of routes. Search terms include user-facing concepts such as appearance, themes, wallpapers, fonts, keyboard shortcuts, mouse, touchpad, displays, network and session. Optional providers are included only when their feature is compiled and their runtime capability is detected, so the visible menu is intentionally capability-aware.

While the Home search is active, printable keys are entered into the query, including `j` and `k`; use the `↑` and `↓` arrow keys to move through matching routes. Press `Enter` to open the selected route, `Backspace` to edit the query, and `Esc` to clear the query or leave search mode.

## Appearance workflow

Open **Appearance** to see the integrated visual controls. Its groups are:

- **Desktop** — **Theme** (choose a bundled family and its Sticky or Spaced mode, or export, import, apply and delete themes of your own, see [Importing and exporting themes](/docs/components/argvus-themes/import-and-export/)), **Appearance Mode** (Sticky or Spaced, independent of the theme), **Accent Color** (a bundled accent or a valid six-digit RGB color), **Wallpaper** (a bundled wallpaper or a custom file) **Icons** (an installed icon theme: search the list with `Ctrl+F`, choose one with Space or Enter, then select **Apply**; nothing changes before Apply) and **Fonts** (the font targets and font rendering settings, opened on the Fonts page).
- **Application Style** — the **Terminal** and **Launcher** transparency.

The Appearance card holds the surfaces that use these settings: **Widget Telemetry** (enable the telemetry surface, select its available blocks and reorder them with `Shift+Up`/`Shift+Down` on a focused block) and **Control Panel** (enable, disable and reorder panel cards with `Shift+Up`/`Shift+Down` on a focused card, applied immediately through the same primitive the real panel's drag-and-drop uses).

These actions update the logical ARGVUS state and apply the affected runtime configuration. See [Appearance](/docs/user-guide/appearance/), [Themes](/docs/user-guide/appearance/) and [Windows and layout](/docs/argvus-hyprland/windows-and-layout/).

## Keyboard use

The settings application supports keyboard navigation. Every page is a single list: use the arrow keys or `j`/`k` to move, `Enter` to open or run the selected row, `Space` to toggle, `Esc` to go back, `Ctrl+F` to search lists and `?` for help; the footer shows the keys that apply to the selected row. Actions are rows of the list, not buttons, and `Tab` does not move to them, except on the pages with an **Actions** bar under the list (Default Apps, Time Zone, Keyboard Layout, System Locales and SSH Keys, and Create/Edit Shortcut). Rows that only show information are skipped. While a text field, a search or a list filter is active, `q` and `?` are typed as text instead of quitting or opening the help. On **Default Apps**, **Restore Defaults** is the button in the shared action strip above the footer: `Tab` or `←/→` focus it and `Enter` asks for the reset. **Reset defaults** on the other pages and **Restore all shortcuts** are rows in a **Danger zone** at the end of their pages; `r` asks for the same reset, and on the shortcuts list `r` restores the selected shortcut after a confirmation. On **Language & Region → Keyboard Layout**, `Ctrl+F` focuses the **Search** box at the top of the page, and `Esc` clears it; The `●` marks the layout in use. It follows the taskbar and the keyboard shortcut that cycle layouts, and the page updates within about a second without writing anything to the configuration. `Enter` sets the default layout, the first one Hyprland starts with and the one labelled `Default` in its detail; `Space` adds or removes a layout. These keys only change a draft, and the **Apply** button in the shared action strip above the footer writes the layouts and the default to Hyprland in one step. From the list, `Tab` or `←/→` moves the focus to that bar while **Apply** is enabled (the footer shows `←/→ Actions` then); `←/→` steps through its buttons and `↑/↓` return to the list. Leaving the page with unapplied changes asks for confirmation first. On **Language & Region → Time Zone** the layout is the same: `Ctrl+F` focuses the **Search** box at the top, `Enter` picks a zone in a draft (marked with `●`), and the **Apply** button in the shared action strip above the footer saves it in the user’s `environment.d/20-timezone.conf`; `Tab`, `←/→` and `↑/↓` work as on Keyboard Layout. Leaving with a zone that was not applied asks for confirmation first. On **System Locales** the layout is the same as Time Zone: `Ctrl+F` focuses the **Search** box at the top, `Enter` or `Space` marks or unmarks a locale in a draft, and the **Apply** button in the shared action strip above the footer writes the selection to `/etc/locale.gen` and runs `locale-gen`. Because that regenerates the system locales, **Apply** asks for confirmation first; `Tab`, `←/→` and `↑/↓` work as on the other two. On **Desktop & Input → Keyboard Shortcuts → All Shortcuts** the search box also sits at the top, with `Ctrl+F` focusing it, but the page has no **Actions** bar: its list keeps the shortcut sections and the **Danger zone**, and the footer lists `r Restore default` only on the list itself, not on **Edit shortcut**. While a settings page is still reading its data, it shows **Loading...** and offers no actions until the data arrives.

Pages that collect changes before saving them (a user, a group, account creation, password change) end that block with a **Save** or **Apply** row that stays dimmed until something changed. If going back would discard unsaved changes, Control Center asks first. Every confirmation shows **Confirm** and **Cancel** as two rows with the focus on **Cancel**: `Enter` runs the focused row, `y` confirms and `n` or `Esc` cancel.

In **Appearance**, every page is a single list: the footer shows only the keys that apply to the selected row, and `Space` also opens or selects the row. Pages that collect changes before applying them (Taskbar, Widget Telemetry, Control Panel and the effect sliders) end with an **Apply** row, which stays dimmed until something changed. Selecting **Apply** shows the loading screen only when the change recreates a surface: a taskbar height, utility group, icon or date and time format change restarts the taskbar; turning Widget Telemetry on or off or changing its blocks or order restarts the widget; turning the Control Panel on or off, or changing its cards while it is on, restarts the panel. The screen then stays until the last change of the page is applied, so no change appears before it, and the surface is restarted once. Borders, transparency, blur, animations, gaps, fonts, wallpaper and the other settings apply in place, without the loading screen. On percentage rows, `←`/`→` (or `+`/`-`) change the value in steps of 5 and `Enter` lets you type it; use `Esc` to go back. If going back would discard changes that were not applied, Control Center asks first. Deleting a custom theme (`d`) or replacing an imported one asks for confirmation; the focus starts on **Cancel**, `y` confirms and `n` or `Esc` cancel.

## Persistence and reset

Settings pages apply changes through their owning provider and save the supported user state. Appearance changes are stored in the canonical configuration, and `argvus-config` is the only component that writes the derived consumer files under `~/.config/argvus/data/generated/`; those generated files are not the place to make a permanent edit. Input and keybinding pages have their own persisted state and reset actions. Other system changes may require permissions or a service reload.

There is no global reset for every ARGVUS setting. Restore a change from the page that owns it, or use the relevant feature's documented recovery procedure.

Reset support is deliberately per domain:

- **Appearance** provides a reset for the highlight color to the active theme default. It does not provide a single global appearance reset; restore other appearance values from their own controls.
- **Fonts** can restore all font settings, a target, or an individual setting.
- **Default applications** can restore all defaults, a category, or an individual selector.
- **Keyboard shortcuts** can restore one binding or all bindings and then reload the generated session bindings.
- **Window rules** is in **Desktop & Input → Hyprland → Windows → Rules** (search `window rules` or run `argvus control-center window-rules`). Each rule has a **Workspace** row (`Enter` or `←/→` steps through 1 to 10) and a **Window classes** row that opens a text field with comma-separated regular expressions. **Add rule** creates `rule-N` with workspace 1 and no classes. Each rule's **Remove rule** sits in the **Danger zone** and asks for confirmation. Every change is written to `hyprland.window_rules` in `argvus config` and reloads the configuration immediately; invalid class patterns are rejected and shown as an error.

- **Projects** is in **Tools & Diagnostics → Projects** (search `projects` or run `argvus control-center projects`). **Add project folder** and **Add root folder** sit at the top of the page and open a text field with the path; the launcher checks that it is a directory and shows the error otherwise, including when the folder would push the effective project count past 9 (`SUPER + CTRL + 1..9` cannot address more). Each configured folder, marked as a root (its subfolders are projects) or a single project, gets its own block below the form with a **Remove** row that asks for confirmation. The page calls `argvus-projects`, so changes are written by the launcher and apply the next time `SUPER + O` or `SUPER + CTRL + 1..9` runs. If `argvus-projects` is not installed, the page says so.
- **Other system pages** expose reset, apply, delete or restore actions only when the underlying provider supports them.

Removing a user preference can make a provider fall back to its packaged/default state, but deleting files by hand is not a general recovery procedure. Prefer the page's reset action or the documented feature-specific command.

## CLI entry points

The helper is `argvus-control-center`, run through `argvus control-center`. It can open focused areas directly, for example:

```sh
argvus control-center appearance themes
argvus control-center appearance wallpapers
argvus control-center input
argvus control-center keybindings
```

Run `argvus control-center --help` for the routes available in the installed version. The command-line route is a shortcut into the same settings application, not a separate configuration system.

Useful direct routes include `apps`, `window-rules`, `projects`, `snippets`, `ssh-keys`, `gpg-keys`, `firewall`, `fonts`, `locale`, `input`, `keybindings`, `language`, `config`, `system`, `hardware`, `services`, `dev-services`, `network` (with the pages `status`, `connections`, `activate`, `add`, `interfaces`, `wifi`, `ethernet`, `vpn`, `dns` and `proxy`), `audio`, `bluetooth`, `boot`, `packages` (with the pages `official`, `search`, `installed`, `updates`, `orphans`, `aur`, `aur-remove`, `aur-updates`, `repositories`, `repositories-add`, `repositories-list`, `cache`, `history`, `downgrade` and `mirrors`), `storage`, `system-doctor` (`diagnostics` and `diagnostic` remain aliases), `about` (with the tabs `system`, `about`, `donate`, `credits` and `copyright`), `power`, `session`, `displays` and `appearance`. Appearance also accepts focused routes such as `themes`, `wallpapers`, `icons`, `accents`, `effects`, `spaces`, `taskbar` and `widget-telemetry`; display accepts `resolution`, `refresh`, `scale`, `position`, `orientation`, `primary`, `vrr` and `hdr`. Use the installed `--help` output when scripting because availability still depends on the installed build.

## Related

- [First configuration](/docs/getting-started/)
- Control Panel
- [Appearance](/docs/user-guide/appearance/)
- [Keyboard shortcuts](/docs/argvus-hyprland/keyboard-shortcuts/)
- [Mouse and touchpad](/docs/argvus-hyprland/input/)

### System Doctor

Open **Tools & Diagnostics → System Doctor**, search for it, or run `argvus control-center system-doctor`. The previous `diagnostics` and `diagnostic` routes and category selectors remain available. Press `r` to refresh, Enter to inspect a check, `o` in a detail to open its related page, and Esc to go back. Collection runs in the background and is read-only.

Checks use systemd failed-unit counts, graphics tools and the Storage snapshot for filesystem usage and SMART health. A problem requires evidence; unavailable tools or inaccessible SMART data are shown as unavailable, and a failed or timed-out probe is an error. Categories without collected evidence do not imply a successful check. Package updates use the local pacman database and do not synchronize repositories; a lock file can be stale and does not prove an operation is running. SMART can require permissions and no elevated access is requested. The summary records the last completed collection as Unix time. Opening Storage or System Doctor does not wake a disk in standby: its SMART health is not read and the disk is left out of the SMART list. Pressing `r` (refresh) on the page reads every disk, including sleeping ones, which wakes them.

Storage and System Doctor share an in-memory snapshot for up to 10 seconds. Pressing `r` explicitly collects fresh data; concurrent requests reuse a collection that has just completed. Diagnostic and Storage subprocess output is limited to 1 MiB per stream, and oversized output is treated as a failed collection.

## Night Light

Open **Desktop & Input > Displays > Night Light** or run `argvus control-center displays night-light`. Configure temperature, manual activation and fixed local schedules through `argvus config display night-light`. See [Night Light](/docs/user-guide/night-light/) for commands, state and runtime requirements.

## Printers

Open **Control Center > Hardware & Connectivity > Printers**, search `printer`, or run `argvus printers` (also `argvus control-center printers`).

The page uses CUPS, which is optional: install it with `sudo pacman -S cups cups-filters`. For USB printers without a driver, install the `ipp-usb` package. Without CUPS, the page says that printing needs CUPS, which is not installed, and shows the install command. When the printing service is stopped, its row starts it: the page runs `systemctl enable --now cups.socket`, which starts the CUPS socket now and at every boot, after administrator authorization.

The home lists the installed printers with their state and the number of jobs waiting in each queue. Two rows add printers:

- **Find printers** searches for USB and network printers that are not installed yet. The search takes a few seconds. Enter adds the selected printer.
- **Add by network address** asks for a name, an IP address or an address that starts with `ipp://` or `ipps://`. A plain name or IP address is used as `ipp://<name>/ipp/print`.

Network printers use driverless printing (IPP Everywhere, also known as AirPrint). A printer that does not answer is not added, and the queue that was created for it is removed. USB printers use the driver that CUPS recommends for the device. When no driver is found, the page suggests the `ipp-usb` package or the driver of the manufacturer.

The page of a printer shows its status, its connection address and a message when it is paused. Its actions are:

- **Set as default** changes the default printer of your user. It needs no administrator authorization and is unavailable when the printer is already the default.
- **Print a test page** sends a test page to the printer.
- **Resume printing** appears only when the queue is paused.
- **Remove printer** asks for confirmation, with Cancel focused, and removes the printer with the prints in its queue.

The print queue lists each job. Enter on a job asks for confirmation and cancels that print.

Keys: arrows or `j` and `k` move, Enter activates the focused row, `r` reloads the status (on the search page, it searches again), and Esc goes back. While jobs are waiting, the page reloads its status every 5 seconds. A left click on a row selects and activates it; confirmations are answered with the keyboard.

Administrator authorization is requested to add a printer, remove it, resume a paused queue and start the printing service. Searching, printing a test page, setting the default printer and canceling a print do not need it.

## Snapshot

Open **Control Center > System Administration > Snapshot**, search for
`Snapper`, or run `argvus control-center snapshot`. The `snapshot` Cargo feature
is included in `full` (the default), and is independent of `storage`.
The page is marked **Experimental** because the feature is still under development
and may be incomplete.

This page manages only an existing Snapper configuration whose `SUBVOLUME` is
`/` and whose `FSTYPE` is `btrfs`. It checks the mount containing `/` with
`findmnt`; a configuration named `root` pointing elsewhere is not accepted.
Multiple matching configurations require a selection. The `snapper` Arch package
is optional and must be installed manually. Snapper must support `--jsonout` and
explicit active/default columns. No configuration is created automatically.

On a non-Btrfs root the page displays **This filesystem is not Btrfs** and offers
no snapshot operations. Detection failure, missing Snapper, missing root
configuration, permission denial and backend errors are separate states.
If normal-user queries are denied, press **a — Authorize** to request Polkit
access. Administrative actions run in the restricted `system-settings` helper,
not in an elevated TUI; authentication may be requested again on later queries.
An existing graphical Polkit agent is required for authentication.

Keys: **↑/↓** select, **Enter** details/configuration, **c** create, **d** delete,
**p** retention policies, **r** refresh, **Esc** back, **?** help. On the retention
view, **↑/↓** select a policy, **e** edit, **c** cycle cleanup algorithms and
**Enter** open confirmation. Creation opens an optional description
(up to 256 printable characters); an empty description uses “ARGVUS manual
snapshot”. Both creation and deletion require confirmation, initially focused on
Cancel. Deletion applies to one selected snapshot and rejects snapshot 0, the
currently active snapshot and the default snapshot. The helper rechecks these
conditions before invoking Snapper. Lists refresh after operations; an interrupted
operation is never retried automatically. Inspect the refreshed list first.

To compare snapshots, select the base and press **b**, then select a different
destination and press **v**. The page shows the ordered IDs, counts of created,
removed and modified paths, and Snapper's six status indicators. Select a path
and press **Enter** to request its content diff; **Esc** returns to changed paths
and then the snapshot list. The indicators encode creation/removal or content/type
in position 1, permissions in 2, owner in 3, group in 4, extended attributes in
5, and ACL in 6. A dot means no change in that position. Status lists paths;
diff shows textual content. Binary/non-UTF-8 diff output is not rendered. Diff
output above 256 KiB is reported as truncated and not displayed. Ambiguous or
malformed status lines are rejected. Snapper's line format cannot represent paths
with line breaks unambiguously; such names are unsupported. Permission
errors can be retried through **a — Authorize**; a removed snapshot or changed
root configuration requires refreshing the list. Backend tests use a fake
`ProcessRunner` and do not require Snapper, Btrfs or root.

From the comparison, select a path and press **r** to review restoring the file
from the destination snapshot. The helper verifies that both snapshots still
belong to the root configuration, the path is still in the comparison, and the
source is a regular file in Snapper's standard `/.snapshots/<id>/snapshot` view.
The bounded Snapper diff is shown when textual; binary or oversized diffs are
identified without loading their full contents into the UI. **Enter** opens a
separate confirmation naming the source and destination; **Esc** cancels without
changing the file. Confirmation creates a `single` safety snapshot first, then
uses Snapper `undochange` for only that path and checks that it matches the
selected snapshot. The safety snapshot ID is reported and the snapshot is kept.
Restoration shares the lock used by ARGVUS package upgrades, so it cannot overlap
an official Control Center pacman transaction.

The first version accepts only root-owned regular files under root-owned parent
directories that are not writable by group or others. It refuses directories,
symlinks, hard links, special files, mountpoints/subvolumes, Snapper's internal
directory and user-writable locations. Files missing from the selected snapshot
are never deleted. Snapper's root `undochange` does not guarantee application or
database consistency and is not atomic; the safety snapshot is a recovery point,
not a guarantee. Snapper preserves only metadata supported by its build. Separate
subvolumes and files outside the configured root remain outside the operation.

Manual snapshots are `single`, read-only by Snapper's default, with no cleanup
algorithm assigned by this page. Existing Snapper timers and external operations
continue to apply. Snapshots are not full-system images: separate subvolumes,
including a separate `/home`, are not included. This version provides **no
full-system rollback, installation or creation of a Snapper configuration**. Press
**p** on a supported root configuration to inspect the known retention settings.
Missing values are labeled as ARGVUS fallbacks, not values read from the installed
Snapper creation template; unknown keys are diagnostic only. Press **e** to edit a supported value. The confirmation shows the old and
new values; after saving, the page reads the config again and verifies it.
Press **c** to cycle cleanup algorithms and **Enter** to review and confirm one.
Cleanup uses Snapper's official algorithm; there is no exact preview, and the
reported removed count is measured by comparing lists after execution. Arch Snapper 0.13.2 provides
`snapper-timeline.timer` and `snapper-cleanup.timer`; timeline creation requires
the timeline timer, and configured cleanup policies do not run without cleanup
scheduling. The page reads unit state only and does not enable timers. Space limits require configured Btrfs
qgroups and are not exposed here.

### Package operations and snapshots

Package installation, updates and removal do not require Snapper, Btrfs or a
snapshot configuration. **Upgrade** runs `argvus update apply`, which runs `pacman -Syu`
through the privileged helper; official updates are never applied one package at a time.
ARGVUS does not create automatic snapshots for these operations. The Snapshots
page remains independent and retains its own Btrfs/Snapper requirements.
Hooks configured separately in pacman remain controlled by the system.

### Manual validation

- On an ext4/xfs root, open the page in English and Portuguese. In Portuguese,
  verify the exact message **Este sistema de arquivos não é Btrfs** and verify
  that c/d do not open an operation.
- In a disposable Btrfs VM, test Snapper absent, Snapper without a root
  configuration, and a configuration named `root` pointing to another subvolume.
- With an existing root configuration, list snapshots, open details, create a
  snapshot with spaces/special characters, cancel a deletion, then delete only
  the newly created snapshot after confirming its number and description.
- Check denied/cancelled authentication, protected active/default snapshots,
  refresh, keyboard navigation, resize and both languages. Do not test deletion
  against snapshots needed for recovery.

Only the `argvus` package changes. Rebuild from `de/argvus` with `make build` to
produce the `.pkg.tar.zst` package; installing it is a separate operator action.

Language under Language & Region saves the locale in the user profile (`~/.config/locale.conf`) without changing `/etc/locale.conf`. The session uses this preference after login again. During Welcome, F6 Next or the footer Next button records review and advances; Shift+Tab focuses the button and Enter activates it, including on information pages.

Bluetooth appears in Welcome only when Control Center detects an adapter. Existing progress for a hidden Bluetooth step is preserved.

Language and the session keyboard layout are personal preferences and do not require administrator privileges. New profiles default to English and the US keyboard layout; existing personal preferences are preserved. Date/time, NTP, system locale generation and the console (TTY) keymap retain their system-wide administrative behavior.

For a Brazilian session keyboard, select `br`, apply the layout, then select `abnt2` under Variant. This writes the personal Hyprland configuration without administrative authorization; the console keymap is separate. ABNT2 uses dead keys: `~` followed by `a` produces `ã`, and `~` followed by Space produces `~`. Applying the variant activates its configured default layout; activation failures are reported.

Time Zone saves TZ under `$XDG_CONFIG_HOME/environment.d/20-timezone.conf` without authorization. Log out and back in for applications to inherit it. Date & Time continues to show and edit the system clock in the system timezone, with administrative authorization; NTP is unchanged.

Display profiles and workspace assignments are applied through the generated Lua configuration and a Hyprland reload. Monitor power uses the Lua DPMS dispatcher supported by Hyprland 0.56.2.

If `display/config.toml` exists but cannot be read, for example because of a syntax error, the Displays page shows a warning and lists no profiles. The file is `$XDG_CONFIG_HOME/argvus/data/display/config.toml`. The next time the page saves its state, the damaged file is renamed in the same folder to `config.toml.invalid` (or `config.toml.invalid-2`, `-3` and so on, so an earlier copy is never replaced), and a new `config.toml` is written. To recover the profiles, close the Control Center, fix the syntax of the renamed copy and rename it back to `config.toml`. If `hyprctl` fails, the page keeps the last list of monitors and does not report monitors as disconnected; a failed refresh shows an error, and `r` tries again.

Shadow render power is limited to 1–4 (default 4) for Hyprland 0.57 compatibility. Older stored values above 4 are clamped when loading the configuration.

## Window wobble

Open **Desktop & Input → Hyprland → Animations → Windows** and use the
**Wobble** controls. Search for `wobble`, or open the page directly:

```sh
argvus control-center hyprland animations windows
```

Wobble is disabled by default. Its ARGVUS defaults are stiffness `100`, damping
`10`, mass `1`, intensity `1` and mesh resolution `8`. Stiffness and mass accept
`0.0001–1000`, damping `0–1000`, intensity `0–2`, and mesh an integer `2–32`.
Higher mesh resolution increases rendering cost. Use the arrow keys to adjust
values or Enter to type them. **Restore Wobble defaults** changes the draft;
**Apply** saves all pending animation edits and reloads Hyprland once, without
restarting the session. Going back within Animations keeps the shared draft.

The global Animations switch suppresses Wobble while retaining its individual
settings. The canonical values live under `effects.wobble_*` in ARGVUS state;
`hypr/state.lua` is generated and must not be edited manually.

This requires Hyprland **0.57.0 or newer**, enforced by `argvus-hyprland`'s
package dependency. Version 0.56 is unsupported for this configuration. The
intensity maximum follows the [released 0.57.0 source](https://github.com/hyprwm/Hyprland/blob/v0.57.0/src/config/values/ConfigValues.cpp),
which limits it to `2`, even though newer documentation may list `3`.

Welcome opens with the ARGVUS logo and WELCOME. Press F6 Next to show the checklist without completing a step.

Fresh installations default to the personal time zone `America/New_York` and only the `us` keyboard layout enabled. Existing personal settings are preserved; the system time zone is unchanged.

Taskbar module options for Battery and Bluetooth appear only when the corresponding hardware is detected. Hiding Keep awake hides its indicator without changing the suspension inhibitor. Utilities supports a collapsed hover drawer. Workspace icon presentation displays icons for open windows; the system tray controls background application icons.


The keyboard shortcuts page includes **AI agent selector (optional argvus-ai package)** with default SUPER + A. It uses the app.ai catalog ID, so remapping and disabling follow the same canonical keyboard_shortcuts configuration as other entries. Its executable Lua bind is supplied by argvus-ai; the catalog entry alone does not activate it without that optional package.


Control Center > Appearance > Taskbar > Icons > Optional modules now includes **AI Agents**. It defaults to enabled and is stored in /taskbar/icons/ai_agents_enabled. Toggle it in the taskbar draft and Apply to persist and regenerate the utility group; disabling it does not change the SUPER + A shortcut or application launcher entries.

Autostart switches edit the user’s `.desktop` entry or create a user copy of a system entry. Only the enabled entries in the user’s `~/.config/autostart` run at login: `argvus-autostart.service` starts them through `argvus config session-autostart`. System entries from `/etc/xdg/autostart` and `/usr/share/autostart` are shown off until you enable them, and enabling one creates the user copy. An entry is off when its `Hidden` key is `true` or its `X-GNOME-Autostart-enabled` key is `false`; that key is read case-insensitively, so the correct spelling and the older ARGVUS spelling both work. Names, commands and enable flags come from `[Desktop Entry]`; additional desktop action groups remain unchanged.

Service confirmations retain the selected user/system scope together with the unit and action. A unit with the same name in another scope cannot redirect a confirmed action; detail pages also retain the original scope.

Storage includes nested mountpoints such as `/home`, `/boot` and `/boot/efi` from the filesystem inventory. Diagnostics uses the same inventory for its existing root and home filesystem usage checks.

New restore safety snapshots use Snapper’s `number` cleanup algorithm. Their removal follows the configured number retention policy when cleanup runs. Existing snapshots without a cleanup algorithm are not changed, and manual creation keeps its existing policy.

Snapshot comparisons report unsupported path records separately. Valid files remain available for review; paths with invalid encoding, control characters or unsupported components do not offer diff or restore actions.

Power settings write the ARGVUS logind drop-in under `[Login]`, creating its directory when needed. Reload failures are reported. Battery lid behavior maps to `HandleLidSwitch`; the legacy `default` context is an alias, while AC and docked behavior use their separate logind keys.

Mirrorlist application accepts only comments, blank lines and HTTP/HTTPS `Server` entries. Payloads are limited to 64 KiB and checked before elevation and again by the privileged helper; pacman directives such as `SigLevel` and `XferCommand` are rejected.

Cache cleanup for uninstalled packages retains no cached versions. Repository operations refuse includes shared by multiple repository sections. Hostnames with surrounding whitespace and an empty generated-locale selection are rejected. Settings file writes refuse symlinked destinations and existing temporary files.

Package searches and page loads discard results from an earlier page or query. The current page is then loaded again, so an old result cannot mark a different view as recently refreshed.

Transaction output is sanitized and bounded. The display retains up to 10,000 lines or 4 MiB and reports omitted output. Captured process streams honor their configured limit, defaulting to 8 MiB for live execution; excess output is drained and reported after the process finishes.

Boot inventory reads the Arch kernel `pkgbase` to locate kernel images, initramfs files and mkinitcpio presets while displaying the kernel release separately. Literal mkinitcpio arrays are read without including their parentheses or executing the configuration.

In **Boot > Initramfs**, press `Tab` to focus **Regenerate** in the action bar and `Enter` to open confirmation.

Power changes for lid, power button and keep-awake are saved to the canonical configuration only after the runtime action succeeds. Cancelling authorization leaves the previous saved value intact. When no ARGVUS logind drop-in supplies a value, the main logind configuration is read as a fallback.

After a retention change fails, the page rereads the current settings before showing their values again. Configuration selection starts at the first entry.

ARGVUS package operations share an exclusive lock with selective restore. Installation, removal, reinstallation, downgrade, cache cleanup and repository or mirror changes are refused while that lock is held. This coordination covers operations started through the ARGVUS helper; external pacman and AUR tools do not use this lock.

While an operation is applying changes, `q` and `Ctrl+C` do not close the Control Center at once: it asks whether to exit anyway. This also applies after navigating away from the page that started the action. The question starts on Cancel, which is the safer choice: wait for the result, then request exit again. **Exit anyway** is for an operation that is stuck; it may continue in the background or stop halfway, and its result is not shown. During a package transaction or a display change that still waits for confirmation, only a notice to wait is shown. Ordinary read-only refreshes do not block exit.

Wi-Fi password, manual DNS and network search fields accept bracketed paste. Pasted controls and line breaks are omitted. Unsupported Ctrl-only or Alt-only character shortcuts do not insert letters. Editors accept printable AltGr events encoded as Ctrl+Alt; Ctrl+S saves only without Alt. The shared text editor keeps vertical navigation in visual columns and aligns horizontal scrolling for wide characters. Every other text field of the Control Center also accepts paste, including the list searches of the settings pages, the hostname, the Services search, the Audio volume, the Boot fields, the Displays values and the Bluetooth PIN; each field keeps only the characters it accepts.

Audio volume and mute changes for microphones and nondefault outputs no longer overwrite the saved default-output preferences. The backend persists those preferences only when it can identify the selected node as the current default output. The page displays amplified volumes above 100% as reported by PipeWire; explicit volume edits remain limited to 0–100%.

Hardware Overview identifies GPU models separately from their PCI address and device class, preserving commercial names in brackets. Its Summary shows the OpenGL renderer queried for the session and all device names returned by the Vulkan probe, including software devices. These global results are not presented as capabilities of each physical GPU.

When an administrator locks or removes the account configured for automatic login, the account provider first disables its greetd automatic-login entry. If that cleanup fails, the account operation is refused. If locking or removal later fails, automatic login remains disabled. Automatic login for another account is preserved; unlocking an account does not enable automatic login. Existing sessions are not closed and greetd is not restarted.


## Create and manage keyboard shortcuts

**Desktop & Input → Keyboard Shortcuts** opens a menu with **Create Shortcuts** and **All Shortcuts**. Existing CLI aliases (`keybindings`, `shortcuts`, `keyboard`) open this menu; add `create` or `list` to open a child directly. Global search also finds both children.

- `Alt+Tab` — Go to the next workspace
- `Super+Tab` — Focus and raise the next window (Floating Windows only)

**Create Shortcuts** asks for a description, keyboard combination and action type. Select **Current shortcut** and press `Enter`, then press the desired key combination. **Change shortcut** starts the same capture; neither opens a text editor. Capturing changes only the draft. If a combination is already in use, the conflict is shown immediately, even before the description and command are filled. Confirming **Replace** selects the combination and records your choice; it does not create the shortcut or disable another one until **Create**/**Save**. Cancelling the conflict preserves the previous combination. A **Command** runs when the shortcut is pressed; creation never runs it. A **Hyprland dispatcher** uses a supported Lua dispatcher name, such as `window.float`, with optional arguments as a JSON object, for example `{"action":"toggle"}`. Submaps, mouse bindings and advanced flags remain outside this form.

Use `Tab` to switch between the form and **Actions**, `←/→` to move between **Create** and **Cancel**, and `Enter` to run the selected action. Cancel or `Esc` discards the draft. After creating, **All Shortcuts** opens with the new item selected and visible. Custom entries appear in **Custom Shortcuts**; search matches description, keys and action. `Enter` edits description, action and keys, `Space` enables/disables, and selecting the **Delete** row and pressing `Enter` opens a confirmation focused on Cancel. Confirming deletes the record and returns to the refreshed list; cancelling keeps it.

Enabled shortcuts in the same context cannot reuse a combination silently: configurable conflicts require confirmation to replace, and protected shortcuts cannot be replaced. Replacement saves the new shortcut and disables conflicts in one configuration transaction. **Restore default** applies to official entries only; **Restore all shortcuts** preserves custom records. If restoring would collide with an active custom shortcut, change or disable that custom shortcut first.

Save and apply run in the background. If saving fails, the draft stays available. If application to the session fails after saving, the page says it was saved and retains the same ID for retry. Custom records live in `/hyprland/custom_shortcuts` in the canonical configuration, projected to `data/generated/hypr/custom-shortcuts.lua`; do not edit generated files.

Shortcut errors stay inside the TUI: the popup sizes itself to the wrapped message and keeps **Enter OK** visible. Technical shortcut diagnostics go to the local journal (`journalctl -t argvus-control-center`) instead of stdout/stderr. A deletion that is saved but cannot be applied reports that distinction; reload the session configuration to remove the previously active binding.

**Update Status** in **Taskbar → Icons → Optional modules** displays the available update count and is enabled by default. **Check AUR** is disabled by default and requires `paru` or `yay`; apply the taskbar draft to save either setting. Checks run at startup and hourly; clicking the indicator opens the official Packages updates page.

## Global window mode

Open **Control Center → Desktop & Input → Hyprland → Windows → Mode** and select **Tile Windows (Default)** or **Floating Windows**. The same selector is available from the window-mode icon in the taskbar utility group.

The preference applies to every monitor and workspace and is remembered after logout. Floating converts existing application windows and newly opened windows. Tile restores only windows that this policy converted; dialogs and other windows that were already floating remain floating. A window explicitly pinned while Floating is active also remains floating to preserve its pin. The tiled layout is recalculated; its exact previous split tree is not restored.

`SUPER + SHIFT + Space` keeps its normal per-window behavior in Tile. In Floating it does not switch a window back to tiling. Panels, the taskbar and notifications are layer-shell surfaces and are not affected. Fullscreen and maximization continue to use Hyprland's normal behavior.

The canonical preference is `/hyprland/window_mode` in `$XDG_CONFIG_HOME/argvus/config/hyprland.json`. Its generated projection is `data/generated/hypr/window-mode.lua`; do not edit it. The per-window restoration registry lives under `$XDG_RUNTIME_DIR/argvus`, scoped to the compositor instance, and survives configuration reloads. It is not reused in a new session.

If application is pending or fails, the interface distinguishes this from the saved preference. Select the option again to retry. Without a compositor, the preference is saved for the next login.

## Window buttons and application bar

Floating mode adds an ARGVUS title bar with **Minimize**, **Maximize / Restore**, and **Close** to normal application windows. Double-clicking the title bar toggles maximization. The additional decoration is hidden in Tile and fullscreen. Applications that draw their own controls may display both bars; uniform ARGVUS controls are intentional.

A secondary Quickshell bar appears on every monitor, on the edge opposite the main taskbar. It lists only the windows of that monitor's current workspace, including its minimized windows. Hidden group tabs do not create extra entries. Minimized entries retain their original monitor/workspace association. Click an inactive window to activate it, an active window to minimize it, or a minimized window to restore it; its context menu offers restore, minimize, maximize/restore and close. Unknown application icons fall back to a window symbol.

`SUPER + Alt + Up` places the main bar at the top and the window bar at the bottom. `SUPER + Alt + Down` does the reverse. Repeating a direction leaves the positions unchanged. Tile has only the main bar. Returning to Tile restores all minimized windows before removing the window bar, and then preserves the original tiled/floating policy.

Minimization uses the reserved `special:argvus-minimized` workspace. Do not use that workspace manually. The `argvus windows service` process records identity, original workspace/monitor, geometry, fullscreen/maximization and pin state in a compositor-instance-specific runtime registry under `$XDG_RUNTIME_DIR/argvus`. Records survive a service restart or config reload, but do not cross compositor sessions. Closing a window removes its record. If a monitor disappears, restoration uses an available output. A missing or failed recovery bar prevents new minimizations; failed restoration retains the record and recovery bar.

The session owns `argvus-windows.service` and `argvus-window-bar.service`. The latter hosts the Dock; in Tile the Dock is presented only when **Show in Tile Windows** is enabled. Minimize remains a Floating Windows feature. The hyprbars plugin is bundled by `argvus-hyprland`, built for the Hyprland 0.57.0 ABI on x86_64; it is not compiled in the user's home directory. Rebuild the plugin with a compositor ABI update.

Taskbar and Widget Telemetry are independent surfaces in the Quickshell process managed by `argvus-shell.service`. Use `argvus-taskbar.service` and `argvus-widget-telemetry.service` to control each surface.

Commands: `argvus windows list --json`, `watch --json`, `position top|bottom`, `restore-all`, and `minimize|restore|activate|maximize|close ADDRESS`. The window addresses come from the list. `position top --persist` stores/projects the preference without restarting the main bar. Configuration and runtime error details are written to the journal; visible action failures also show a translated notification.

## Windows submenu and closing the application

**Desktop & Input → Hyprland → Windows** groups **Rules**, **Spaces** and **Mode**.
Rules edits per-application placement; Spaces edits inner and outer gaps; Mode
contains the immediate Tile/Floating selector, separate from the rules form.
Search opens the same pages, and Back returns to Windows before Hyprland.

Direct routes are `argvus control-center hyprland windows`, followed optionally
by `rules`, `spaces` or `mode`. The existing `window-rules` and
`appearance window-spaces` routes remain aliases and show the new breadcrumbs.

`SUPER + Q` closes the dedicated Control Center window immediately, without
Kitty's OS-window confirmation. Unapplied drafts are discarded when the window
is closed this way. The override applies only to ARGVUS application windows, such as Control Center, Password Generator and System Monitor; regular terminals, SSH, AI agents and terminal file managers keep their close-confirmation policy.

`SUPER + Alt + Space` toggles the global Tile/Floating mode, using the same preference as the taskbar and Control Center. The equivalent command is `argvus config window-mode toggle`. Concurrent invocations are serialized; toggling uses the saved preference even when application is pending. The shortcut can be changed or disabled in Keyboard Shortcuts; `SUPER + Shift + Space` keeps its individual-window action.

## Install a community theme from Git

Publish the skeleton-format repository, including its wallpaper, then install it:

```sh
argvus theme install https://github.com/USER/argvus-theme-NAME.git
argvus theme install https://gitlab.com/USER/argvus-theme-NAME.git --ref v1.0
argvus theme install git@host:USER/argvus-theme-NAME.git --replace
argvus theme apply NAME
argvus theme uninstall NAME
```

HTTPS and SSH use your existing Git authentication. Install `git`, and `openssh`
for SSH. Installation uses the default branch unless `--ref` selects a branch or
tag. The repository must contain exactly one schema-2 theme under
`src/usr/share/argvus/themes/<id>/`. The manifest ID must match its directory.
Wallpaper and preview assets must be committed regular files, either relative to
the theme or shipped under `src/usr/share/`. Submodules and Git LFS are unsupported.
Repository scripts and package build instructions are never executed.

Installation is per user in `$XDG_DATA_HOME/argvus/themes/<id>` and does not apply
the theme. Select it in Control Center → Appearance → Themes → Custom themes;
press `r` to refresh an already open page. Existing custom IDs require `--replace`;
official installed IDs cannot be replaced. Reapply an active theme after replacing
it to see changes. Apply another theme before uninstalling the active one, including
when deleting through the Control Center. Official packages remain managed by pacman.

Opening **Packages → Official Repositories → Update**, including from the taskbar indicator, automatically checks and lists updates in the background using `checkupdates`, the same tool as the taskbar. You do not need **Refresh** first. This check uses a separate database and needs no administrator privileges. If `checkupdates` is not installed, the page falls back to the local pacman database.

After package operations in the Control Center finish (including official and AUR upgrades), the taskbar automatically checks the remaining updates without restarting. It also checks after failures, since some packages may already have changed. The hourly check remains enabled; operations outside the Control Center are detected by that periodic check.

The Control Center keeps its update-check database in `$XDG_CACHE_HOME/argvus/control-center/checkupdates` (default: `~/.cache/argvus/control-center/checkupdates`), separate from the taskbar database to avoid concurrent synchronization locks.

## Launcher and Search

The main launcher uses Quickshell/QML with a local Rust search engine. It searches applications, open windows, settings, actions, projects, SSH hosts, files and shortcuts. With the files source enabled, file search scans the user's HOME folder automatically and excludes system folders such as .config and .cache. In every display mode, choose All to search enabled sources or Files to search only files. The disk index is refreshed on demand and covers HOME or the configured folders. Only names and paths are indexed, never document contents. Recent files depend on the XDG recent-file registry. Hidden files are excluded by default, and directory symlinks are not followed. In Launcher and Search, choose A–Z or Recently opened; Recently opened is the default. **Open now** is off by default; enable it in Control Center > Preferences > Launcher and Search to show current windows when the query is empty. Clear application usage history from the same page. The files source and the Index file names toggle stay in sync: enabling either one searches HOME, disabling either one stops file search.

**Launcher Display Mode** in the same page offers three presentations that share the same search engine and results: **Classic** (current launcher), **Windowed Grid** (floating grid, default for new installations) and **Fullscreen Grid** (fullscreen GNOME-inspired grid). The choice is saved in `$XDG_CONFIG_HOME/argvus/config/launcher.json` and applies to an open launcher immediately. Search sources selected in Control Center are honored by all three modes: applications, windows, settings, actions, projects, SSH, files and help. Disabling a source removes it everywhere.

`argvus launcher` · `argvus control-center launcher`

↑↓ Navigate · Enter Open · Esc Back · Ctrl+F Favorite

- Configure search: Applications, Windows, Settings, Actions, Projects, SSH, files, Help.
- Add indexed folder / Add exclusion — Absolute path.
- Pause indexing / Clear index and pause / Rebuild index.
- ↑↓ Navigate · Enter Toggle/Add · Delete Remove · Ctrl+↑↓ Reorder · F5 Refresh · Esc Back

`argvus config get /launcher --effective`

`$XDG_CONFIG_HOME/argvus/config/launcher.json` → `$XDG_CACHE_HOME/argvus/launcher/index.json`

Quickshell: `launcher/Theme.qml`

`--config` / Rasi: Configure search → `argvus control-center launcher`.


`/launcher/show_icons`: `true` / `false`.

`/launcher/selected_category`: `""` (All), `applications`, `windows`, `settings`, `actions`, `projects`, `ssh`, `files`, `help`.

- `Super + Shift + A` · Open accent color picker · `argvus config accent`

Clipboard is enabled by default. Open it from the taskbar utility group. To stop recording text and images, clear the Clipboard option under Control Center → Appearance → Taskbar → Icons → Optional modules and select Apply. This also hides the icon and blocks opening history. Re-enable the option to access previously saved entries.

**Firewall** shows a summary: the **Firewall** and **Start at boot** switches, the backend, the protection profile, other incoming connections, the number of active rules and any warnings. Each switch asks for confirmation, then for the administrator password. **Open ARGVUS Firewall** opens the application where rules and options are edited (the same as `argvus firewall`). The action bar has only **Reload**; use `Tab` to focus it.

**Desktop Style > Dock** controls position, visibility, icon size, magnification, running indicators and monitor selection. Its first option, **Show in Tile Windows** (`/dock/tile_mode`, off by default), also presents the Dock in Tile Windows; the same preference is set with `argvus config set /dock/tile_mode true`. Floating Windows always presents the Dock and ignores this preference. Changes apply while the Shell is running. Reset Defaults preserves pinned applications and turns Show in Tile Windows off.

### ARGVUS Dock Settings

Right-click the Dock background to open Dock Settings. Choose an edge, alignment and theme. Always Visible reserves the normal icon depth with padding and outer margin. Magnification expands into a separate surface area. Auto Hide and overlap policies reserve zero. Resetting preferences keeps the pins in their original order.

`argvus control-center appearance dock`

Choose **ARGVUS Dark** or **ARGVUS Light** under Dock Settings → Appearance. Both use a continuous shelf behind the icons. The shelf grows with the icon row during magnification so side icons stay on it. Icons remain fully visible in the foreground, and indicators sit on top of the shelf. Sticky uses square corners; Spaced uses rounded corners.


- **Workspace Scope** · All workspaces / Current Workspace Only
- **Cross-workspace Activation** · Switch to application's workspace / Move window to current workspace / Open new window in current workspace

## ARGVUS Password Generator

**ARGVUS Password Generator** · `argvus password-generator` · `Super + Shift + P`

- Control Center → Desktop & Input → Keyboard Shortcuts → All Shortcuts
- Control Center → Appearance → Taskbar → Icons → Optional modules → Password Generator · `/taskbar/icons/password_generator_enabled` = `true`
- Control Center → Appearance → Application Style → Application Interfaces → ARGVUS Password Generator · TUI (Default) / GTK

Switch between GTK and TUI directly in the list.

## AI Agents / Removable devices

- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS AI Agents** · GTK / TUI · `argvus control-center appearance ai-agents`
- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS Removable Devices** · GTK / TUI · `argvus control-center appearance removable-devices`
- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS Projects** · GTK / TUI · `argvus control-center appearance projects`
- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS SSH** · GTK / TUI · `argvus control-center appearance ssh`
- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS TODO** · GTK / TUI · `argvus control-center appearance todo` (listed only when the independent `argvus-todo` package is installed)
- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS Backup** · GTK / TUI · `argvus control-center appearance backup` (listed only when the independent `argvus-backup` package is installed)
- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS Connect** · GTK / TUI · `argvus control-center appearance connect` (listed only when the independent `argvus-connect` package is installed)
- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS Firewall** · GTK / TUI · `argvus control-center appearance firewall`
- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS Wellness** · GTK (Default) / TUI · `argvus control-center appearance wellness` (listed only when the independent `argvus-wellness` package is installed)
- Control Center → Appearance → Taskbar → Icons → Optional modules → **ARGVUS Wellness** · `/taskbar/icons/wellness_enabled` = `false` (listed only when the independent `argvus-wellness` package is installed)
- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS Wallpapers** · TUI (Default) / GTK · `argvus control-center appearance wallpapers-app`
- Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS Capture** · TUI (Default) / GTK · sets whether the capture history opens as a window or in the terminal (`/appearance/application_interfaces/capture`). Open it from `argvus control-center appearance application-interfaces`.

## Application Interfaces

Control Center → Appearance → Application Style → **Application Interfaces**

```sh
argvus control-center appearance application-interfaces
```

TUI is the default for every application. GTK opens a graphical window. TUI opens a terminal interface. Set the preference separately for each application; it applies the next time you open it.

- ARGVUS Weather · GTK / TUI · `argvus weather`

Changing the theme or layout keeps your saved interface preferences.

- ARGVUS Snippets · GTK / TUI · `argvus snippets --tui` / `argvus snippets --gui`

### Accessibility

Desktop & Input → Accessibility · `argvus control-center accessibility`

Press Enter or Space to toggle the **Reduce Motion** checkbox.

- **High Contrast** · `Enter` / `Space`

`argvus accessibility contrast on|off` · `argvus accessibility motion on|off` · `argvus accessibility reader`

Open applications update when you toggle High Contrast. Turning it off restores the configured appearance.

### Assistive Tools

Tools & Diagnostics → Assistive Tools · `argvus control-center assistive-tools`

**ARGVUS OCR** · `Super+Ctrl+Print` · `argvus control-center assistive-tools ocr`

Choose an installed language in Assistive Tools. It applies to the next capture. Use Application Interfaces to choose the GTK or TUI result viewer.

Press the shortcut and drag to select a region. `Enter` copies the result and `Esc` closes it. Closing before copying asks for confirmation.

Without a saved choice, OCR uses Portuguese for a Portuguese interface when available, then English or the first installed model in code order. If the saved model is unavailable, select another installed model.

`argvus control-center appearance ocr` · GTK / TUI

- Speech recognition (by Whisper) · `Super+Ctrl+D` · `argvus dictation toggle` · `argvus dictation status`

**Speech Recognition** · GTK / TUI. Choose the transcript viewer in Application Interfaces. The recording indicator always uses GTK.

- GTK · `Enter` Stop · `Esc` Cancel
- GTK / TUI · `Enter` Copy · `Esc` Close
  > You haven't copied the transcript. Do you really want to close the window?

- Screen reader (by Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle` · `argvus screen-reader status` · `argvus screen-reader settings`

With Orca running, new ARGVUS terminal apps use the accessible VTE terminal. The Control Center announces navigation and selected menu items. The terminal uses the ARGVUS theme. Closing its focused window stops the current speech.

If Orca is running, it restarts automatically when the ARGVUS interface language changes.

Use **Upgrade all** or run `argvus update apply` from a text console for the assisted full pacman update. The operation reports free space, failed system services and whether a compatible root snapshot can be created. Without Snapper integration, proceeding requires explicit confirmation. Keep independent backups of personal files. See `/usr/share/argvus/update-recovery.txt` for offline recovery instructions. If `pacman -Dk` reports a problem after a successful upgrade, the problem is shown as a warning and written to the update record in `/var/log/argvus-update`; the update is not reported as failed. · `argvus-assistive-tools`

## Microphone Test

**Hardware & Connectivity > Audio > Input > Microphone Test**

Select an input with `←/→` and use `Enter` on the test control to start or stop the live meter (dBFS). The test ends when you leave the page. Audio is processed in memory. The `pipewire-audio` package is required.

During the test, you can hear the microphone through the default audio output. Use headphones to avoid feedback.

`argvus control-center audio microphone-test`
