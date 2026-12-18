# Internal notes: argvus-single-instance

Developer-only material. The crate is `crates/argvus-single-instance` (library
`argvus_single_instance`, dependencies `libc` and `serde_json`). It gives each
ARGVUS application one window: a second start focuses the open window instead of
opening another one.

## Target and claim

- `Target::Class(class)` names a toplevel window (the GTK application ID, or the class
  of the terminal wrapper). It can be focused.
- `Target::Namespace(namespace)` names a layer-shell surface (`hyprctl layers -j`). It has
  no workspace, so an open one is detected but never focused.
- `claim(name, target)` returns `Claim::Existing` or `Claim::Start(Guard)`. The sequence is:
  1. focus the open window, if any, and return `Existing`;
  2. take the lock `argvus-<name>.lock` (`flock`, `LOCK_EX | LOCK_NB`) in `$XDG_RUNTIME_DIR`
     (`/tmp` when unset). A busy lock means another invocation is already starting the
     window, so the result is `Existing`;
  3. look again, because the other invocation may have opened the window in between.
- `spawn_once(name, target, command)` wraps `claim` for a terminal window: it spawns the
  command and waits for the window to register (`Guard::wait_for_registration`).
- `focus_existing(target)` is the lookup without the lock, for GTK applications that keep
  one process.

## Hyprland lookup

- `find_address` reads `hyprctl clients -j` for classes, and `hyprctl layers -j` for
  namespaces. The layer listing nests surfaces by monitor and level, so the whole tree is
  searched.
- `is_class_window` matches `class`, `initialClass`, and a kitty window whose title ends
  with the class (terminal wrappers may expose kitty as the class).
- `focus_window` runs `hyprctl eval` with `hl.dispatch(hl.dsp.focus({ window = "address:..." }))`.
  Hyprland moves to the window's workspace. A failed focus is ignored.
- The registration wait polls 20 times, every 100 ms, and only when `hyprctl` is on `PATH`.
  It stops early when the window appears or the child exits.

Outside Hyprland there is no `hyprctl`: the lookup finds nothing and only the lock decides.

## Call sites

- `crates/argvus-cli/src/single.rs`: `overlay(name, namespace)`, the helper for in-process
  GTK overlays. The guard lives as long as the window.
- `crates/argvus-cli/src/dispatch.rs`: `picker_terminal` (the TUI pickers: launcher,
  clipboard, snippets, calculator, ai-agents, weather) and `game_snake`.
- `crates/argvus-cli/src/clipboard.rs`: the Clipboard GTK overlay, namespace `argvus-clipboard`.
- `crates/argvus-cli/src/weather/dashboard/gtk_dashboard.rs`: the Weather GTK overlay,
  namespace `argvus-weather`.
- `crates/argvus-cli/src/weather.rs`: the location picker, with its own lock
  (`weather-location`, namespace `argvus-weather-location`).
- `crates/argvus-cli/src/control_center.rs`: uses the class lookup and focus helpers of
  this crate.

## Exceptions

- `argvus ferret` does not use the crate: it may open several windows.
- `argvus terminal`, `argvus spf` and `argvus yazi` do not call the crate.

## Tests

Unit tests in `crates/argvus-single-instance/src/lib.rs` cover class and kitty-title
matching, the nested layer lookup, and the exclusivity of the lock file.
