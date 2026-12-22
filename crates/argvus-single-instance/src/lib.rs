//! One window per ARGVUS application.
//!
//! A launcher calls [`claim`] before it opens a window. When the application is
//! already open, Hyprland is asked to focus it (which also switches to its
//! workspace) and the caller returns without opening a second one. Otherwise the
//! caller receives a [`Guard`] that holds a per-application lock: two key presses
//! that arrive before Hyprland reports the new window cannot both start it.
//!
//! Outside Hyprland (SSH, a text console) there is no window to find, so only the
//! lock decides. `argvus-ferret` is the one application that does not use this
//! crate: it may open several windows.

use serde_json::Value;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::Duration;

/// How long to wait for a new window to register with Hyprland (20 × 100 ms).
const REGISTRATION_ATTEMPTS: u32 = 20;
const REGISTRATION_INTERVAL: Duration = Duration::from_millis(100);
const DEFAULT_RUNTIME_DIR: &str = "/tmp";
/// Some terminal backends expose their own class, so the title is the fallback.
const KITTY_CLASS: &str = "kitty";

/// How the window of an application is recognised in Hyprland.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target<'a> {
  /// A toplevel window with this class (the GTK application ID or the class
  /// given to the terminal wrapper).
  Class(&'a str),
  /// A layer-shell surface with this namespace. It has no workspace to go to,
  /// so an open one is only detected, never focused.
  Namespace(&'a str),
}

/// The result of [`claim`].
#[derive(Debug)]
pub enum Claim {
  /// The application is open, or another invocation is starting it. The window
  /// was focused when it has one; the caller must not open another.
  Existing,
  /// Nothing is open: the caller starts the application.
  Start(Guard),
}

/// The start lock of an application, released when it is dropped. Keep it for
/// the lifetime of an in-process window, or hand it to
/// [`Guard::wait_for_registration`] after spawning one.
#[derive(Debug)]
pub struct Guard {
  _lock: File,
  target: OwnedTarget,
}

#[derive(Debug, Clone)]
enum OwnedTarget {
  Class(String),
  Namespace(String),
}

impl OwnedTarget {
  fn from(target: Target<'_>) -> Self {
    match target {
      Target::Class(class) => Self::Class(class.to_owned()),
      Target::Namespace(namespace) => Self::Namespace(namespace.to_owned()),
    }
  }

  fn as_target(&self) -> Target<'_> {
    match self {
      Self::Class(class) => Target::Class(class),
      Self::Namespace(namespace) => Target::Namespace(namespace),
    }
  }
}

/// Claims the single instance of `name` (the lock is `argvus-<name>.lock` in the
/// runtime directory). An open window is focused first, then the lock is taken
/// and the window is looked up again, because another invocation may have
/// started it in between.
///
/// # Errors
///
/// Returns the I/O error of the lock file when it cannot be created.
pub fn claim(name: &str, target: Target<'_>) -> io::Result<Claim> {
  if focus_existing(target) {
    return Ok(Claim::Existing);
  }
  // Another invocation holds the lock while it starts the window: the window is
  // already on its way, so do not wait for it.
  let Some(lock) = try_lock(&runtime_dir(), name)? else {
    return Ok(Claim::Existing);
  };
  if focus_existing(target) {
    return Ok(Claim::Existing);
  }
  Ok(Claim::Start(Guard {
    _lock: lock,
    target: OwnedTarget::from(target),
  }))
}

impl Guard {
  /// Waits until the window of the spawned `child` registers with Hyprland, or
  /// until `child` exits, and then releases the lock. Returns the exit status
  /// when the child has already exited. The child does not inherit the lock: the
  /// descriptor is close-on-exec.
  ///
  /// # Errors
  ///
  /// Returns the error of waiting for the child.
  pub fn wait_for_registration(self, child: &mut Child) -> io::Result<Option<ExitStatus>> {
    let target = self.target.as_target();
    wait_for_registration(child, || find_address(target).is_some())
  }
}

/// The result of [`spawn_once`].
#[derive(Debug)]
pub enum Spawned {
  /// The application was already open and has been focused; nothing was started.
  Existing,
  /// The command was started. Holds its exit status when it already ended.
  Started(Option<ExitStatus>),
}

/// Starts `command` (the terminal window of a TUI) unless the application is
/// already open, in which case that window is focused instead. The lock is held
/// until the new window registers with Hyprland.
///
/// # Errors
///
/// Returns the I/O error of the lock file, of starting the command, or of waiting
/// for it.
pub fn spawn_once(name: &str, target: Target<'_>, command: &mut Command) -> io::Result<Spawned> {
  match claim(name, target)? {
    Claim::Existing => Ok(Spawned::Existing),
    Claim::Start(guard) => {
      let mut child = command.spawn()?;
      guard
        .wait_for_registration(&mut child)
        .map(Spawned::Started)
    }
  }
}

/// Focuses the open window of `target`, without taking the lock. For GTK
/// applications whose `GApplication` already keeps one process: an open window
/// is brought to the front (Hyprland switches to its workspace) and the caller
/// returns. Returns whether the application is open.
#[must_use]
pub fn focus_existing(target: Target<'_>) -> bool {
  match find_address(target) {
    Some(address) => {
      if matches!(target, Target::Class(_)) {
        focus_window(&address);
      }
      true
    }
    None => false,
  }
}

/// The Hyprland address of the first window or surface that matches `target`.
/// Without `hyprctl` there is nothing to find.
pub fn find_address(target: Target<'_>) -> Option<String> {
  match target {
    Target::Class(class) => find_client_address(|client| is_class_window(client, class)),
    Target::Namespace(namespace) => {
      hyprctl_json(&["layers", "-j"]).and_then(|layers| find_layer_address(&layers, namespace))
    }
  }
}

/// The Hyprland address of the first client for which `matches_window` is true.
pub fn find_client_address(matches_window: impl Fn(&Value) -> bool) -> Option<String> {
  let clients = hyprctl_json(&["clients", "-j"])?;
  let window = clients
    .as_array()?
    .iter()
    .find(|client| matches_window(client))?;
  window["address"].as_str().map(str::to_owned)
}

/// Focuses the window at `address`. Hyprland also switches to its workspace.
pub fn focus_window(address: &str) {
  let focus = format!("hl.dispatch(hl.dsp.focus({{ window = \"address:{address}\" }}))");
  // Focusing is best effort: a failed focus must not block opening the window.
  let _ = Command::new("hyprctl")
    .arg("eval")
    .arg(focus)
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .status();
}

/// Whether a Hyprland client is the window of `class`.
#[must_use]
pub fn is_class_window(client: &Value, class: &str) -> bool {
  let window_class = client["class"].as_str().unwrap_or_default();
  let initial_class = client["initialClass"].as_str();
  let title = client["title"].as_str().unwrap_or_default();
  window_class == class
    || initial_class == Some(class)
    || (window_class == KITTY_CLASS && title.ends_with(class))
}

/// The address of the first layer surface with `namespace`. `hyprctl layers -j`
/// nests the surfaces by monitor and level, so the whole tree is searched.
fn find_layer_address(layers: &Value, namespace: &str) -> Option<String> {
  match layers {
    Value::Object(map) => {
      if map.get("namespace").and_then(Value::as_str) == Some(namespace) {
        return map
          .get("address")
          .and_then(Value::as_str)
          .map(str::to_owned);
      }
      map
        .values()
        .find_map(|child| find_layer_address(child, namespace))
    }
    Value::Array(items) => items
      .iter()
      .find_map(|child| find_layer_address(child, namespace)),
    _ => None,
  }
}

fn hyprctl_json(arguments: &[&str]) -> Option<Value> {
  let output = Command::new("hyprctl")
    .args(arguments)
    .stderr(Stdio::null())
    .output()
    .ok()?;
  serde_json::from_slice(&output.stdout).ok()
}

/// The private directory of the session, for locks and short-lived results.
pub fn runtime_dir() -> PathBuf {
  std::env::var_os("XDG_RUNTIME_DIR")
    .filter(|value| !value.is_empty())
    .map_or_else(|| PathBuf::from(DEFAULT_RUNTIME_DIR), PathBuf::from)
}

/// Takes the non-blocking lock. `Ok(None)` means another invocation holds it.
fn try_lock(directory: &Path, name: &str) -> io::Result<Option<File>> {
  let path = directory.join(format!("argvus-{name}.lock"));
  let file = OpenOptions::new()
    .create(true)
    .truncate(true)
    .write(true)
    .open(path)?;
  // SAFETY: the descriptor belongs to `file`, which stays open for the call.
  let locked = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0;
  Ok(locked.then_some(file))
}

/// Polls every `REGISTRATION_INTERVAL` until `registered` is true or `child`
/// exits. Without Hyprland the wait is skipped.
fn wait_for_registration(
  child: &mut Child,
  registered: impl Fn() -> bool,
) -> io::Result<Option<ExitStatus>> {
  if hyprctl_available() {
    for _ in 0..REGISTRATION_ATTEMPTS {
      if registered() || child.try_wait()?.is_some() {
        break;
      }
      thread::sleep(REGISTRATION_INTERVAL);
    }
  }
  child.try_wait()
}

fn hyprctl_available() -> bool {
  std::env::var_os("PATH").is_some_and(|paths| {
    std::env::split_paths(&paths).any(|directory| directory.join("hyprctl").is_file())
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  #[test]
  fn matches_the_class_and_the_initial_class() {
    assert!(is_class_window(
      &json!({"class": "argvus-todo-tui"}),
      "argvus-todo-tui"
    ));
    assert!(is_class_window(
      &json!({"class": "other", "initialClass": "argvus-todo-tui"}),
      "argvus-todo-tui"
    ));
  }

  #[test]
  fn matches_a_kitty_window_by_its_title() {
    let client = json!({"class": "kitty", "title": "argvus-control-center"});
    assert!(is_class_window(&client, "argvus-control-center"));
  }

  #[test]
  fn ignores_other_windows() {
    assert!(!is_class_window(
      &json!({"class": "kitty", "title": "fish"}),
      "argvus-todo-tui"
    ));
    assert!(!is_class_window(
      &json!({"class": "firefox"}),
      "argvus-todo-tui"
    ));
  }

  #[test]
  fn finds_a_layer_surface_in_the_nested_listing() {
    let layers = json!({
      "DP-1": {"levels": {"0": [], "3": [
        {"address": "0x1", "namespace": "other"},
        {"address": "0x2", "namespace": "argvus-weather"}
      ]}}
    });
    assert_eq!(
      find_layer_address(&layers, "argvus-weather").as_deref(),
      Some("0x2")
    );
    assert_eq!(find_layer_address(&layers, "argvus-clipboard"), None);
  }

  #[test]
  fn the_lock_is_exclusive_until_it_is_dropped() {
    let directory = tempfile::tempdir().unwrap();
    let first = try_lock(directory.path(), "demo").unwrap();
    assert!(first.is_some());
    assert!(try_lock(directory.path(), "demo").unwrap().is_none());
    assert!(try_lock(directory.path(), "other").unwrap().is_some());
    drop(first);
    assert!(try_lock(directory.path(), "demo").unwrap().is_some());
  }
}
