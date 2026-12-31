# Development

This repository is the `argvus` master package. It is the Rust workspace of the
`argvus` command (`crates/`), the Control Center, the configuration model and the
translations, and it also builds the greeter (`crates/argvus-greeter`, with its
handoff helper `crates/argvus-greeter-handoff`).
Every component package depends on `argvus`. Session, Hyprland and theme files live
in the component repositories listed in [README.md](../README.md).

Most changes here are dispatcher routes, packaging metadata or install and
validation tooling. Still, test the full session behavior in a real ARGVUS
session when possible, not only syntax.

## Repository layout

```text
Cargo.toml               workspace root; [workspace.dependencies] for every crate
crates/                  one crate per command or library (`argvus-cli` is the dispatcher; `argvus-greeter` keeps its README and greetd files in `crates/argvus-greeter/` (`packaging/greetd/`))
resources/locales/       shared JSON translation catalogs (18 languages; en-US is canonical)
packaging/archlinux/src/ data payload installed by the package (usr/, etc/)
packaging/archlinux/pkgbuilds/remote/ PKGBUILD for tagged releases (pkgbase and package `argvus`)
packaging/archlinux/pkgbuilds/local/  PKGBUILD for working-tree builds (same package)
packaging/archlinux/pkgbuilds/common/ functions.sh shared by both PKGBUILDs
packaging/archlinux/README.md        packaging layout and build notes
tools/sh/                pkgbuild_local.sh, validate.sh, install helpers
docs/                    documentation in en and pt-br; contributor files (AUTHORS, FLOWCHART); community policies (CONTRIBUTING, SECURITY, CODE_OF_CONDUCT) live in the .github repository
.github/workflows/       ci.yml (validation on push and pull request to main)
                         release.yml (Arch packages for tags v*)
.gitlab-ci.yml  GitLab pipeline, includes orbitbits/packaging
```

## Local setup

Install the dispatcher for user-level testing:

```sh
tools/sh/install.sh --user --restart
```

`--user` installs into `~/.local` by default (`--prefix <dir>` changes it).
`--restart` reloads the ARGVUS runtime after the install when it is available.

Install system-like paths for package testing:

```sh
tools/sh/install.sh --system
```

Use `--dry-run` with either mode to print the actions without changing files.

`install.sh` only installs the `argvus` command from this checkout. A complete
desktop comes from the packages (`sudo pacman -S argvus`), so test runtime
changes in the owning module repository.

## Build and validation

| Target | What it does |
|--------|--------------|
| `make build` (`make package`) | Runs `tools/sh/pkgbuild_local.sh`, writing archives to `build/artifacts/` and the package (`argvus`) to `build/dist/`. Cargo builds and tests the checkout with a persistent cache in `build/cargo-target/` by default. The helper verifies declared `makedepends` with `pacman -T`, then uses `makepkg --nodeps` so runtime dependencies do not need to be installed. The build tools must already be present; the helper does not install packages. |
| `make install` | Installs the newest package in `build/dist/` with `sudo pacman -U <package> --overwrite="*"`; pacman resolves required runtime dependencies from configured repositories as part of installation. |
| `make validate` | Checks the workspace version, then runs `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test --locked` for the workspace (the greeter included), then `tools/sh/validate.sh`. |
| `make set-permissions` | Makes the shell scripts executable. |
| `make clean` | Removes `build/`. |

Cargo runs each test from its crate directory. Resolve shipped test fixtures from that directory at runtime so the packaging cache can reuse test binaries across source extractions.

`make help` also lists `make uninstall`, which has no target in this repository.

`tools/sh/validate.sh` requires `bash`, `makepkg` and `shellcheck`. It runs
`shellcheck` and `bash -n` on the shell scripts, verifies that the remote and local
PKGBUILDs have the same metadata, runs `makepkg --printsrcinfo` for both, and
checks `git diff --check`.

Common checks before a change is ready:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
make validate
(cd packaging/archlinux/pkgbuilds/remote && makepkg -p PKGBUILD --printsrcinfo >/dev/null)
```

For Hyprland changes, test inside a real ARGVUS session when possible. Check that
the session starts from a clean user, the taskbar appears, the Quickshell sidebar
toggles, theme switching creates only intentional user overrides, and package
defaults remain read-only.

## Packaging metadata

`packaging/archlinux/pkgbuilds/remote/PKGBUILD` and `packaging/archlinux/pkgbuilds/local/PKGBUILD` share the same
metadata (`pkgname`, `pkgver`, `pkgrel`, `pkgdesc`, `arch`, `license`,
`depends`, `makedepends`, `options`). Keep them identical when you edit
dependencies. `validate.sh` fails when they differ.

Only the source input differs: the remote PKGBUILD downloads the GitHub tag archive,
and the local PKGBUILD uses the archive generated from the working tree.
The `argvus.install` hook gets the installed package version from pacman and displays its `pkgver`; keep the local and remote hook copies synchronized.

The `depends` array is the list of ARGVUS components and third-party packages
that define the desktop. Optional themes and applications belong in
`optdepends`.

## Configuration model

Package installation owns `/usr/share/argvus`. User configuration under
`$XDG_CONFIG_HOME/<app>` is an optional complete-application override, not a
startup requirement. Generated Argvus runtime config belongs under
`$XDG_CONFIG_HOME/argvus/data/generated` so theme changes can be rebuilt from the
current packaged defaults after upgrades.

Runtime scripts should source `/usr/share/argvus/session/sh/bootstrap.sh` unless
a user-copied override explicitly replaces that script. Keep Hyprland's Lua theme
loader aligned with the preference directory used by runtime scripts:
`$XDG_CONFIG_HOME/argvus/data`.

Do not make package install scripts write directly to `$HOME`. User-level
application config should be created only by explicit customization flows such
as `argvus --setup --copy <app>`. Theme tools should write small preference files
under `$XDG_CONFIG_HOME/argvus/data` and generated runtime config under
`$XDG_CONFIG_HOME/argvus/data/generated`, not native `$XDG_CONFIG_HOME/<app>` trees.

Hyprland user Lua overrides live under `$XDG_CONFIG_HOME/argvus/data/hypr`.
Supported files are loaded after packaged defaults in this order:
`monitors.lua`, `rules.lua`, `bindings.lua`, `user.lua`. Missing files must be
ignored.

The removable-devices helper is the `argvus removable-devices` route, provided by the
`argvus` package. Its system defaults belong under
`/usr/share/argvus/removable-devices/config` (shipped by `argvus`), and its system-wide
JSON config lives under `/etc/argvus/removable-devices/`.

ARGVUS Focus (`argvus focus`) and ARGVUS Clock (`argvus clock`) are GTK 4 applications of the
`argvus` package (crates `argvus-focus`, `argvus-clock`, sharing `argvus-time-core` and
`argvus-time-ui`). Their preferences live in `$XDG_CONFIG_HOME/argvus/data/{focus,clock}/`,
their records in `$XDG_DATA_HOME/argvus/{focus,clock}/` and their checkpoints in
`$XDG_STATE_HOME/argvus/{focus,clock}/`. Packaged sounds are in `/usr/share/argvus/sounds/`
and their colours come from the `time` theme consumer. `cargo run` and `cargo test` read the
sounds and application icons of the source tree through `ARGVUS_SOUNDS_DIR` and
`ARGVUS_ICONS_DIR` (set in `.cargo/config.toml`).

`argvus-wallpapers` and `argvus-fonts` own wallpapers and bundled fonts. Desktop
configs should reference `/usr/share/backgrounds/argvus` and system fonts rather
than copying those assets into `~/.config`.

Kitty launch commands must pass the resolved Argvus `kitty.conf`, because Kitty
does not consume `/usr/share/argvus/terminal/config/kitty.conf` through
`XDG_CONFIG_DIRS`.

Use the `argvus --spf`, `argvus --yazi` and `argvus --system-monitor` routes for
bundled TUI apps that do not consume `/usr/share/argvus` directly. Each route
keeps `$XDG_CONFIG_HOME/<app>` as a native user override and otherwise points the
app at the Argvus config tree.

Yazi themes are shipped only as native flavors under
`argvus-app-profiles/src/usr/share/argvus/app-profiles/config/yazi/flavors/<theme>.yazi/flavor.toml`.
Theme switching writes `theme.toml` with the active Argvus flavor and fills
missing packaged flavors into `$XDG_CONFIG_HOME/argvus/data/yazi` when needed.

Btop themes must use the native `theme[key]="value"` syntax. Runtime refresh
copies the active packaged theme into `$XDG_CONFIG_HOME/argvus/data/btop` so older
materialized Argvus themes are repaired after package upgrades.

Foot themes are selected by rewriting the `include` in `foot/foot.ini` to the
active `foot/themes/<theme>/theme.ini`. When `foot` is the default terminal,
Hyprland should launch it with `foot -c <resolved foot.ini>` so the Argvus tree
is used even when the app does not read `$XDG_CONFIG_HOME/argvus/data` by itself.

Hyprlock lockscreen wallpaper caches belong under `$XDG_CACHE_HOME/argvus/hypr`;
do not use legacy `~/.cache/hypr` paths.

Session ownership: the `argvus` package owns `/usr/bin/argvus`. `argvus-session`
owns `/usr/lib/argvus/commands/session`, `/usr/lib/argvus/commands/start`, `/usr/lib/argvus/commands/tty`,
the user systemd units, and the Wayland session entry
`/usr/share/wayland-sessions/argvus.desktop`. The greeter that `greetd` starts is
the login greeter that this repository installs as part of the `argvus` package.

## Control Center search destinations

When adding a settings page, register its search destination with the same Cargo feature as its navigation entry. Give it a stable ID and route. The launcher consumes the JSON from `--search-catalog` and opens destinations with `--search-id`.

Inside the Control Center, use the page's translated breadcrumb and row labels to index the terms shown on screen. Include labels for controls that depend on a provider when those controls should be discoverable before the first visit. Opening a result should go through the page's normal initialization. Account results use a session-local snapshot and resolve the selected account by name before opening it.

Exercise the search from another page. Check the result path, the loaded page, keyboard focus after cancellation, and the build with the feature disabled.

## Release flow

The Arch Linux package is built from `packaging/archlinux/pkgbuilds/remote/PKGBUILD` in this
repository, which produces the single `argvus` package. The release workflow
(`.github/workflows/release.yml`) runs when a `v*` tag is pushed, or manually with an
existing tag as its `tag` input (start it on branch `main`). It sets `pkgver` in the
remote PKGBUILD from the tag, builds the package, lints it with `namcap`, writes
`SHA256SUMS`, and uploads both as a workflow artifact kept for one day, which
`orbitbits/packaging` downloads. The package job also creates a GitHub release for the tag without generated release notes; GitHub attaches only the source archives, and no package file and no `SHA256SUMS` is attached to it. The OrbitBits pacman repository is not live yet, so until it is, the package is not available anywhere else.

Because `argvus` is an environment metapackage whose runtime dependencies
include Argvus components and packages that are not guaranteed to exist in the
base Arch runner, the workflow builds with `makepkg --nodeps` and installs the
non-ARGVUS `makedepends` and `checkdepends` beforehand. Dependency metadata
remains declared in the `PKGBUILD`.

A separate `publish` job sends a `publish-package` request (`package_type=arch`) to
`orbitbits/packaging`. That repository validates the package, signs it with the
OrbitBits key and publishes it to the `orbitbits` pacman repository at
`https://packages.orbitbits.com/arch/$arch`. A version is listed in the database only
when its `argvus*` dependencies are published there. Published files are immutable:
a rebuild with different content needs a higher `pkgrel`. To retry a failed
publication, re-run only the failed `publish` job. Pull requests never publish.

The pacman repository is not live yet.

Required repository secret:

```text
ORBITBITS_PACKAGING_TOKEN
```

It is a fine-grained token limited to `orbitbits/packaging` with **Contents: read
and write**.

Create an annotated git tag and push it to the remote:

```sh
git tag -a v1.2.3 -m "Release v1.2.3"
git push origin v1.2.3
```

## GitLab CI

`.gitlab-ci.yml` includes `ci/gitlab/arch-package.yml` from the GitLab project `orbitbits/packaging` (branch `main`). It sets only the inputs that differ from the defaults, such as `pkgbuild_dir` and `validate_command`.

- Merge request: `validate` runs `validate_command` as an unprivileged user, and `spellcheck` runs cspell on the changed files.
- Push to the default branch: the same two jobs are manual, to save GitLab compute minutes.
- Tag `v*`: `package` runs `make validate`, builds the Arch package, writes `SHA256SUMS` and keeps the artifact for one day. `release` creates the GitLab release. `publish` asks `orbitbits/packaging` to publish the package.

If the PKGBUILD names ARGVUS sources as GitHub archives, `package` creates them from the GitLab clones with `git archive`, so the PKGBUILD does not change. No secret is needed: `publish` uses `CI_JOB_TOKEN`.

GitLab and GitHub are independent. Push a tag to each platform to release there. Each platform builds its own copy, so the files of one version can differ. Configure only one of the two repositories as a package source.
