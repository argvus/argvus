---
title: Greeter
description: The login greeter that greetd starts, shipped in the argvus package.
---

`argvus-greeter` is the login greeter for greetd. It is a keyboard-first terminal
frontend that discovers the installed Wayland sessions, shows the accounts with their
avatars, and applies the active ARGVUS theme for the selected account.

It is part of the `argvus` package, the single package of the desktop. Its source lives
in `crates/argvus-greeter` of the `argvus` repository, as a member of the root Cargo
workspace, and it is built together with the rest of `argvus`.

The greeter does not authenticate users itself. greetd handles authentication through
PAM. The launcher opens the greeter with `argvus tui-terminal`, so the greeter does not
need a separate terminal program.

The greeter configuration files are installed under `/etc/argvus`. Use
`argvus greeter-setup --help` to see the setup options that the package provides. `--enable` and `--now` reinstall `/etc/greetd/config.toml`, but keep an existing `[initial_session]` section (automatic login set in **System Administration > Users & Groups > Users**) and print `Kept automatic login from the previous greetd config`.
For the login flow, see [Sessions](/docs/user-guide/sessions/).

Sessions are discovered in `/usr/share/wayland-sessions` and `/usr/share/xsessions`. X11 sessions appear only when both `startx` (package `xorg-xinit`) and `Xorg` (package `xorg-server`) are installed, and they start through `startx`. Unreadable session directories and entries are skipped and logged, so one broken `.desktop` file does not hide the others. `XDG_CURRENT_DESKTOP` receives all `DesktopNames` of the session joined with `:`, and `XDG_SESSION_DESKTOP` receives the first one.

The `default` value in the `[session]` section of `greeter.toml` selects exactly one session: first by id (the `.desktop` file name), then by name, then by `DesktopNames`. For example, `default = "hyprland"` selects plain Hyprland, not ARGVUS. If `default` is `argvus` and that session is not installed, another Hyprland session is selected.

An invalid or unreadable `greeter.toml` does not prevent the login: the greeter uses the defaults and shows a warning on the status line. Missing translation catalogs fall back to the built-in English texts. If the login screen closes unexpectedly, it is reopened. After five failures in a row, the greeter compositor ends and greetd starts the greeter again; a login screen that ran for at least 60 seconds starts the count over.

The login handoff socket authorizes each client with kernel peer credentials. Only root, the helper owner and the account authenticated by greetd may send control commands. Other local accounts are refused even though the socket permits connections across users. A prepared DRM frame is shared with the descriptor that acquires master, and the helper waits for that descriptor before taking over the display. The spinner shows on all active monitors.

When the authentication field is focused, printable characters (including `j` and `k`) enter the response. Tab and Shift-Tab move focus; Backspace removes the last character. This applies to secret and non-secret prompts.

Esc clears the typed text. With nothing typed, Esc cancels the login attempt in progress, including while PAM is still working, and moves focus to the account list. Once the session is starting, the attempt can no longer be cancelled. Choosing another account or another session while an attempt is open cancels that attempt, so a password is never sent to the previously selected account.

Ctrl+U clears the authentication field. Other Ctrl, Alt and Super combinations type nothing. Messages from PAM, such as a locked account and the minutes left to unlock, stay visible together with the result of the attempt. Common PAM errors (locked or expired account, expired password, too many attempts, login not allowed) are translated.

At startup, the login screen applies the system keyboard to its compositor. The keyboard settings come from the `XKB*` values in `/etc/vconsole.conf`, then from `/etc/X11/xorg.conf.d/00-keyboard.conf`, then from the `KEYMAP` of `/etc/vconsole.conf` converted with `/usr/share/systemd/kbd-model-map`. This happens only while `/etc/argvus/hyprland-argvus-greeter.lua` still sets `kb_layout = "us"` with no variant. Another layout, or a variant set there, is kept. If nothing is configured on the system, or applying fails, the layout stays as it is and the login continues. To change the login keyboard, run `localectl set-x11-keymap br abnt2` (for example); the new keyboard is used the next time the login screen starts.

The password field shows a keyboard icon and the active layout name in its lower right corner, for example `Portuguese (Brazil)`. While Caps Lock is on, the warning "Caps Lock is on" replaces the layout name next to the icon. The hint updates within about half a second. Nothing is shown if the compositor reports no keyboard.

The account list scrolls to keep the selected account visible as you navigate or resize the terminal.
