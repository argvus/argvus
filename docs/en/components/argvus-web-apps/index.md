# ARGVUS Web Apps

Open a site in a desktop window using an installed browser. Open **ARGVUS Web
Apps** from the Launcher or run `argvus web-apps --gtk`. Use
`argvus web-apps --tui` for the terminal interface.

Choose GTK or TUI in **Control Center → Appearance → Application Style →
Application Interfaces → ARGVUS Web Apps**. The Launcher and `argvus web-apps`
use this setting in tiling mode. The GTK interface opens as a centered Wayland
overlay when the compositor supports layer shell.

Choose **New**, enter a name and HTTP or HTTPS URL, then save. Search by name or
URL. Select an entry to launch, edit or remove it. In the TUI, use Enter to launch
or change a form field, Ctrl+N to create, Ctrl+E to edit, Ctrl+S to save and
Ctrl+Delete to remove. Both interfaces ask before removing a registration.
Profile data is retained by default. Dedicated browser data can be deleted as
part of removal after a separate confirmation, with the browser closed.

```sh
argvus control-center appearance web-apps
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --name "Example site"
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
argvus web-apps remove <id> --yes --delete-profile
```

Automatic browser selection uses a compatible system default, then an installed
fallback. You can create a Web App for a regular site without installing it as a PWA. Supported launch candidates include Chromium, Google Chrome, Brave,
Microsoft Edge, Vivaldi and Opera. An explicit browser must be available at
launch. Use `--browser auto` to restore automatic selection. Window association
uses the ID published by the browser and is available for the standard native
Wayland identities of Chrome, Brave and Chromium. Other variants and XWayland
can show a generic icon, and an already open window can retain its previous
identity after a URL or browser change.

Choose automatic icons from the site, a local image, an HTTP(S) image URL, a
theme icon, or the generic icon. Automatic discovery falls back to the generic
icon when it cannot obtain an image. Use `--icon-file`, `--icon-url`,
`--icon-theme`, `--icon-auto` or `--icon-generic` on the CLI.

The shared profile uses existing browser sessions. A dedicated profile starts
with separate cookies and settings. Select `--profile isolated` for a separate
profile, including when two web apps would share a window identity. Browser
sandboxing is provided by the browser in both modes.

Metadata is stored under `$XDG_CONFIG_HOME/argvus/web-apps`. Desktop Entries and
custom icons live in `applications/` and `icons/hicolor/` under `$XDG_DATA_HOME`.
Dedicated browser data lives under `$XDG_DATA_HOME/argvus/web-apps/profiles`.
