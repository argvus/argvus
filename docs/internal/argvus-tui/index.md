# Internal notes: argvus-tui

Developer-only material of the terminal UI framework. The framework is a crate of the
`argvus` workspace (`crates/argvus-tui`), with the theme crate `crates/argvus-theme`
and the translation crate `crates/argvus-i18n-core`. These files are not published on
the user site.

## Where the code lives

- `crates/argvus-tui`: terminal lifecycle, shared chrome and widgets, menus, confirmation
  and footer hints.
- `crates/argvus-theme`: the ARGVUS theme consumer and the semantic TUI theme.
- `crates/argvus-i18n-core`: language detection and the catalogs used by the TUI texts.

The Control Center, which is the main consumer, is `crates/argvus-control-center*`.
It loads the shared TUI palette, then overlays colors from the optional
`control-center` theme consumer. Theme authors can use that consumer to style
the Control Center independently of other TUIs. The Control Center reads the
active build first and renders the consumer from the installed theme as a fallback.


ARGVUS TUI is a Terminal User Interface framework that provides consistent, keyboard-first UI components for text-based ARGVUS applications and tools.

## Features

- **Keyboard-First Navigation**: Designed for efficient keyboard-driven interaction
- **Consistent Styling**: Unified visual appearance across TUI applications
- **Theme Support**: Adapts to ARGVUS color schemes
- **Accessibility**: Built with accessible text interfaces in mind

## Components

The TUI framework includes:
- Text input fields
- Selection menus and lists
- Progress indicators
- Dialog boxes
- Status displays
- Help and documentation viewers

### Single menu list (`menu`)

Every page is one vertical list of typed rows (`RowKind`): **Info** (label
and value, never focused), **Action**, **Submenu** (`›` marker), **Toggle**
(`[x]`/`[ ]`), **Choice** (`●` on the current option), **Value** (Enter
edits; `←/→` adjust when it has a step), **Destructive** (always goes
through the confirmation), **Separator** and **CollapsibleSection** (a section title with `▸`/`▾` that
expands or collapses on `Enter`/`Space`; the page keeps the state and leaves out the rows of a collapsed
section). Each row carries its own icon
from the `icons` catalog; Info rows have no decorative icon.

The cursor (`MenuState`) only rests on selectable rows: Info rows,
separators and disabled rows are skipped by `↑/↓`, `j/k`, `PgUp/PgDn` and
`Home/End`, and the cursor stops at both ends instead of wrapping. A page
with no selectable row only scrolls. With icons turned off, the icon column
disappears and labels stay aligned.

### Confirmation (`confirm`)

One component confirms destructive or privileged actions: a title, the
message and two rows, Confirm and Cancel. The focus starts on Cancel.
`Enter` runs the focused row, `y` confirms and `n`/`Esc` cancel. It can
show a countdown (for example, to revert a display configuration).

### Contextual footer (`hints`)

The help footer is built from the selected row's kind and the page's
capabilities (search, refresh, back, quit), showing only the keys that
apply to the current row. Texts come from the `control-center` catalog of
`argvus-i18n` (`control_center.hint.*` keys).

### Picker panels and corners

The shared picker (`picker` module) draws its results and detail panels with
`BorderType::Rounded` or `BorderType::Plain`, chosen from `Theme::rounded_corners`
(`crates/argvus-theme/src/lib.rs`). `Loader::rounded_corners()` sets that flag from
the layout mode of the active theme ID and the `rounding=` value in `data/.borders`
under the ARGVUS config home (`$ARGVUS_CONFIG_HOME`, or `$XDG_CONFIG_HOME/argvus`):

- Sticky is always square.
- Spaced is rounded unless `rounding=0`. A missing `.borders` file keeps the rounded default.
- A theme chosen for another account (the greeter cannot read that file) uses only its layout mode.

`argvus config` writes `.borders` with the effective window rounding (0 when rounding is
off). `ThemeStamp` includes the `.borders` contents, so `LiveTheme::refresh()` reloads
the theme and redraws the corners when the rounding or the layout changes, without a restart.
The detail panel's preview fills the inside of its border; the border and the area
outside it keep the default background.

## Usage

ARGVUS TUI is used in:
- System administration tools
- Installation and setup utilities
- Status and monitoring displays
- Configuration interfaces

## For Developers

To use ARGVUS TUI in your application:

1. Add `argvus-tui` as a dependency
2. Import TUI components into your project
3. Use the provided API for UI elements
4. Follow ARGVUS UI guidelines

For detailed API documentation, see the repository.
