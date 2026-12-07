# Universal launcher

The `argvus-launcher` component owns the Quickshell/QML surface and its theme
consumer. `argvus-launcher-core` in the master workspace owns typed preferences,
ranking, provider orchestration, the file-name cache and action activation.
`argvus launcher-engine serve` runs the engine in-process in the public dispatcher.
The engine resolves the ARGVUS interface language and reports the locale and text
direction in `ready`. The panel loads its shared `launcher` catalog from
`ARGVUS_I18N_DIR` or the system catalog directory, with English fallback. When
the interface language changes, the engine rebuilds translated search entries
and the panel resubmits the current query.
The engine checks whether its executable was replaced during the session.
Once the replacement exists, the engine exits and Quickshell starts the new
binary automatically, then resends the current search.
No additional Rust executable is installed.

## Display modes

`/launcher/display_mode` is a typed `DisplayMode` in
`crates/argvus-launcher-core/src/settings.rs` with three stable identifiers:
`classic`, `windowed_grid` and `fullscreen_grid`. Fresh installations ship
`windowed_grid` through the packaged defaults; configurations written before the
setting existed keep their current layout because a missing value loads as
`classic`.

All three modes consume the same engine, `results`, ranking, actions and
`selectedIndex`; QML never reimplements search. `shell.qml` keeps ownership of the
engine, IPC, theme and state. The classic panel remains in `shell.qml` unchanged,
while `GridMode.qml` implements both grid variants and `AppGrid.qml` renders the
shared icon grid. A Loader instantiates only the visible layout. The shared
category picker selects All or an enabled source in every mode.

The overlay is a single `PanelWindow` anchored to every edge with
`WlrLayerShell` `Overlay` layer, `Exclusive` keyboard focus and
`ExclusionMode.Ignore`. The fullscreen variant paints an opaque surface over that
native layer-shell surface, so it is a genuine fullscreen surface rather than a
maximized window. The windowed variant draws a floating panel inside the same
overlay.

`GridView` supplies the spatial selection and scrolling. Arrow keys call
`navigateGrid(columns, dx, dy)`, which delegates to the pure `grid.js`
`navigate()` helper; the live column count comes from the grid width, so
resizing keeps navigation consistent. `tests/qml/tst_grid_navigation.qml` covers
horizontal, vertical and boundary moves with different column counts. Enter
activates the current cell, Esc closes, and typing filters through the same
debounced engine query. The
Control Center writes `display_mode` through the existing field-patch
`save_changes`; the QML `FileView` watching
`$XDG_CONFIG_HOME/argvus/config/launcher.json` sends `refresh`, the engine emits
`ready`, and the open launcher switches mode immediately without a session
restart or a second process.

## Sources of truth

- `argvus config`: `/launcher`, `/projects`, keyboard shortcuts and default apps.
- Control Center: `--search-catalog` exports destinations from the compiled search
  registry and enabled shortcut descriptions. `--search-id ID` opens a registry
  destination through the same route dispatcher as internal search. A running
  window receives the requested destination through the user's runtime directory.
- Quickshell: desktop entries and Hyprland toplevels. The frontend executes only
  application/window activation targets that still exist in its live models.
- Existing commands: `argvus projects list --resolved`, `argvus projects open`,
  `argvus ssh list` and `argvus ssh open`.
- Audio: the Control Center audio backend; device IDs are revalidated before use.

## Protocol and workers

The QML process keeps the engine's stdin open and exchanges one JSON object per
line. Requests contain `op` and, for queries, a monotonic `sequence`, `query` and
optional `category`. `clients` supplies application/window metadata, including
whether a window is active. `ready.suspend` advertises support for suspending the
engine after the panel closes, so the engine stays resident. `activate` accepts a visible result ID; it cannot
execute arbitrary shell text. `favorite`, `refresh`, `back`, `configure`,
`rebuild` and `clear_index` are control operations.

Events are `ready` (effective preferences), `results` (sequence and entries),
`submenu`, `activate` (frontend action), `error` and `close`. `activate` is
emitted before the usage history is saved. File opening (`xdg-open`) and
non-window actions are started detached (`setsid`) without waiting for them.
Every `activate` event carries `environment`, an object with `LANG`, `LC_MESSAGES`
and `LANGUAGE` read from the user's `locale.conf` when the event is emitted
(`argvus_i18n::user_gettext_environment`). The long-running frontend cannot
inherit a language changed during the session, so it passes these values on: the
QML shell starts the application with them through a `Process`, and falls back
to `DesktopEntry.execute()` when the field is absent; the TUI
(`launch_desktop_entry`) sets the same variables on a GIO launch context.
The TUI launcher caches application entries by the modification times of the
`applications/` directories and launches one entry by desktop id
(`g_desktop_app_info_new`) instead of listing every application.
QML discards stale sequences and preserves the selected stable ID on refresh.
Result actions are serde-tagged enums. Provider failures are logged separately
and leave other sources usable.

The engine is resident. The Quickshell launcher starts it 3 seconds after the
service starts (or at the first open) and keeps it running. The `suspend`
operation cancels searches and makes the engine wait for the next message with a
blocking receive (no timers, no CPU use) instead of exiting. On the next `query`
it checks at once for a replaced executable and for a language change. Provider
refresh (settings, projects, SSH) runs only after the first results of an
opening. The presentation Loader stays loaded after the first open, and the panel
shows the last home results of the same category immediately until fresh results
arrive. Application and window model changes are coalesced before sending a new
snapshot. File
searches run on a single cancellable worker and use the same ranking as the
other sources. File candidates come from normalized title keys and trigram
matches, with a streaming fallback for approximate matches. `recently-used.xbel`
is parsed once and cached by its modification time and size.

The SQLite cache is `$XDG_CACHE_HOME/argvus/launcher/index.sqlite3` (falling
back to `~/.cache`). A missing or 15-minute-old snapshot is renewed when a file
query needs it. Builds stream eligible names and paths into a private staging
database with a bounded page cache. Publication is atomic and checks both the
current file policy and the clear generation. Older JSON caches are replaced
when a compatible SQLite snapshot is published.

Without explicit roots, the index covers HOME. XDG state directories and
automatic build and dependency directories are skipped. A build or dependency
directory can be searched when configured explicitly as a root. Exclusions
and the hidden-file setting apply to the configured scope, including XDG recent
files. Symlinked entries are skipped and paths are rechecked before opening.
Pausing retains the current snapshot. Clearing removes the snapshot and
pauses rebuilding.

## Entry points and compatibility

`argvus launcher` toggles one Quickshell instance by IPC. The SSH and Snippets scripts call the shared GTK 4 picker using the internal
`argvus launcher-picker` route. The route reads a JSON array of names and prints
the original zero-based index on selection. The default launcher setting is `argvus`; the historical `rofi`
value still selects the ARGVUS launcher in Hyprland. Other custom launchers retain
`<program> --show drun`. The main launcher rejects Rasi `--config` and other
legacy Rofi arguments with exit status 2.

Control Center lists Launcher and Search under Preferences. The page supports
source toggles and Ctrl+Up/Down ordering, favorite removal, explicit root and
exclusion entry, hidden files, recent files, reduced motion, pause, cache removal
and rebuild. It also exposes Launcher Display Mode as three choice rows (Classic,
Windowed Grid, Fullscreen Grid) and persists the selection through the same
field-patch save. Settings I/O runs off the render loop; F5 refreshes index status.
The new consumer renders `launcher/Theme.qml`; Rofi continues using
`launcher/theme.rasi`.

Application activations launched or selected through the launcher are recorded
by desktop-entry ID in `$XDG_STATE_HOME/argvus/launcher/application-usage.json`
(falling back to `~/.local/state/argvus/launcher/application-usage.json`). The
file keeps the existing activation counts and a most-recent-first ID list. Writes
are locked and atomic; no window title or timestamp is stored. Empty Applications
results use the configured A–Z or Recently opened order (Recently opened by default),
with unknown IDs falling back alphabetically. For typed searches, relevance remains
primary and the selected order breaks ties. The Control Center can clear both counts
and recency history.

The `show_open_now` preference defaults to `false`. When enabled, empty-query
results include the currently open windows before other results regardless of
the saved category; the active window is first and the remaining windows follow
the source order. The Windows source toggle remains authoritative. Typed queries
continue to respect the selected category.
