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

The login handoff socket authorizes each client with kernel peer credentials. Only root, the helper owner and the account authenticated by greetd may send control commands. Other local accounts are refused even though the socket permits connections across users. A prepared DRM frame stays tied to its original descriptor; the helper waits for that descriptor before taking over the display.

When the authentication field is focused, printable characters (including `j` and `k`) enter the response. Tab and Shift-Tab move focus; Backspace removes the last character. This applies to secret and non-secret prompts.

The account list scrolls to keep the selected account visible as you navigate or resize the terminal.
