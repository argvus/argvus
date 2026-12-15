//! Clipboard and focus-aware keyboard delivery.
use argvus_config_core::hyprland_ipc;
use serde_json::Value;
use std::{
  env, fs, io,
  path::PathBuf,
  process::Command,
  thread,
  time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Hidden special workspace that holds the TUI picker while the target pastes.
const PICKER_PARKING: &str = "special:argvus-emoji";

/// Window classes and process names of terminals. They keep `Ctrl+V` for the
/// literal control character and paste the clipboard with `Ctrl+Shift+V`.
const TERMINALS: &[&str] = &[
  "kitty",
  "foot",
  "footclient",
  "alacritty",
  "org.wezfurlong.wezterm",
  "wezterm-gui",
  "com.mitchellh.ghostty",
  "ghostty",
  "org.kde.konsole",
  "konsole",
  "org.gnome.terminal",
  "gnome-terminal-server",
  "org.gnome.console",
  "kgx",
  "org.gnome.ptyxis",
  "ptyxis",
  "xfce4-terminal",
  "com.gexperts.tilix",
  "tilix",
  "terminator",
];

fn query(command: &str) -> Option<Value> {
  let output = Command::new("hyprctl")
    .args(["-j", command])
    .output()
    .ok()?;
  if !output.status.success() {
    return None;
  }
  serde_json::from_slice(&output.stdout).ok()
}

fn focused_window() -> Option<Value> {
  query("activewindow")
}

fn address_of(window: &Value) -> Option<&str> {
  window["address"]
    .as_str()
    .filter(|address| valid_address(address))
}

pub fn active_window() -> Option<String> {
  let window = focused_window()?;
  address_of(&window).map(str::to_owned)
}

pub fn picker_size() -> (i32, i32) {
  const DEFAULT: (i32, i32) = (1120, 590);
  let Some(monitors) = query("monitors") else {
    return DEFAULT;
  };
  let Some(monitor) = monitors.as_array().and_then(|items| {
    items
      .iter()
      .find(|item| item["focused"].as_bool() == Some(true))
  }) else {
    return DEFAULT;
  };
  let scale = monitor["scale"].as_f64().unwrap_or(1.0);
  let width = monitor["width"].as_f64().unwrap_or(f64::from(DEFAULT.0));
  let height = monitor["height"].as_f64().unwrap_or(f64::from(DEFAULT.1));
  let rotated = monitor["transform"].as_u64().unwrap_or_default() % 2 == 1;
  let (width, height) = if rotated {
    (height, width)
  } else {
    (width, height)
  };
  let available = |pixels: f64, default: i32| ((pixels * 0.92 / scale) as i32).clamp(1, default);
  (available(width, DEFAULT.0), available(height, DEFAULT.1))
}

/// The key combination that makes a window paste the regular clipboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PasteShortcut {
  Control,
  ControlShift,
}

impl PasteShortcut {
  fn for_window(window: &Value) -> Self {
    let command = window["pid"]
      .as_u64()
      .and_then(|pid| fs::read_to_string(format!("/proc/{pid}/comm")).ok());
    Self::for_names([
      window["class"].as_str(),
      window["initialClass"].as_str(),
      command.as_deref().map(str::trim),
    ])
  }

  /// Kitty windows with an ARGVUS class (`argvus-*-tui`) are terminals too, so
  /// the process name counts as much as the window class.
  fn for_names(names: [Option<&str>; 3]) -> Self {
    let is_terminal = names.into_iter().flatten().any(|name| {
      TERMINALS
        .iter()
        .any(|terminal| name.eq_ignore_ascii_case(terminal))
    });
    if is_terminal {
      Self::ControlShift
    } else {
      Self::Control
    }
  }

  fn hyprland_mods(self) -> &'static str {
    match self {
      Self::Control => "CTRL",
      Self::ControlShift => "CTRL SHIFT",
    }
  }

  fn wtype_args(self) -> &'static [&'static str] {
    match self {
      Self::Control => &["-M", "ctrl", "-P", "v", "-p", "v", "-m", "ctrl"],
      Self::ControlShift => &[
        "-M", "ctrl", "-M", "shift", "-P", "v", "-p", "v", "-m", "shift", "-m", "ctrl",
      ],
    }
  }
}

pub fn deliver(sequence: &str, insert: bool, target: Option<&str>) -> Result<(), &'static str> {
  if !insert {
    return run("wl-copy", sequence).map_err(|_| "copy_error");
  }
  let target = target
    .filter(|address| valid_address(address))
    .ok_or("focus_error")?;
  let window = wait_for_focus(target).ok_or("focus_error")?;
  let shortcut = PasteShortcut::for_window(&window);
  crate::clipboard::paste(sequence, || {
    if active_window().as_deref() != Some(target) {
      return Err("focus_error");
    }
    send_paste_shortcut(target, shortcut)
  })
}

fn wait_for_focus(target: &str) -> Option<Value> {
  for _ in 0..12 {
    if let Some(window) = focused_window()
      && address_of(&window) == Some(target)
    {
      return Some(window);
    }
    thread::sleep(Duration::from_millis(25));
  }
  None
}

/// Sends the shortcut through the compositor, which uses the keymap of the
/// real keyboard. A virtual keyboard (`wtype`) uploads its own keymap with
/// arbitrary keycodes: browsers then report the wrong `KeyboardEvent.code`,
/// and a physical key released meanwhile resets the virtual modifiers.
fn send_paste_shortcut(target: &str, shortcut: PasteShortcut) -> Result<(), &'static str> {
  match hyprland_ipc::eval(&send_shortcut_lua(target, shortcut)) {
    Ok(None) => Ok(()),
    Ok(Some(warning)) => {
      crate::diagnostic(format_args!("{warning}"));
      Err("focus_error")
    }
    Err(error) => {
      crate::diagnostic(format_args!(
        "compositor shortcut failed, using wtype: {error}"
      ));
      send_with_wtype(shortcut)
    }
  }
}

fn send_shortcut_lua(target: &str, shortcut: PasteShortcut) -> String {
  format!(
    "hl.dispatch(hl.dsp.send_shortcut({{ mods = {}, key = \"V\", window = {} }}))",
    lua_string(shortcut.hyprland_mods()),
    lua_string(&format!("address:{target}"))
  )
}

/// Fallback for a compositor without `send_shortcut`. The keymap switch of the
/// virtual keyboard must not raise a keyboard layout notification.
fn send_with_wtype(shortcut: PasteShortcut) -> Result<(), &'static str> {
  let stamp = suppression_stamp();
  let sent = Command::new("wtype")
    .args(shortcut.wtype_args())
    .status()
    .is_ok_and(|status| status.success());
  if let Some((path, value)) = stamp {
    thread::sleep(Duration::from_secs(1));
    if fs::read_to_string(&path).as_deref().ok() == Some(&value) {
      let _ = fs::remove_file(path);
    }
  }
  if sent { Ok(()) } else { Err("insert_error") }
}

fn run(program: &str, sequence: &str) -> io::Result<()> {
  let status = Command::new(program).args(["--", sequence]).status()?;
  if status.success() {
    Ok(())
  } else {
    Err(io::Error::other(status.to_string()))
  }
}

fn suppression_stamp() -> Option<(PathBuf, String)> {
  let cache = env::var_os("ARGVUS_CACHE_HOME")
    .map(PathBuf::from)
    .or_else(|| {
      let base = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".cache")))?;
      Some(base.join("argvus"))
    })?;
  let directory = cache.join("hypr");
  fs::create_dir_all(&directory).ok()?;
  let path = directory.join("keyboard-layout-notify.suppress");
  let value = format!(
    "{}\n",
    SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs()
  );
  fs::write(&path, &value).ok()?;
  Some((path, value))
}

fn valid_address(address: &str) -> bool {
  address.strip_prefix("0x").is_some_and(|digits| {
    !digits.is_empty()
      && digits.len() <= 16
      && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
      && digits.bytes().any(|byte| byte != b'0')
  })
}

/// Quotes text as a Lua string literal. Decimal escapes keep every byte inert.
fn lua_string(text: &str) -> String {
  let mut quoted = String::from("\"");
  for byte in text.bytes() {
    quoted.push_str(&format!("\\{byte:03}"));
  }
  quoted.push('"');
  quoted
}

/// Hyprland selects named workspaces with a `name:` prefix.
fn workspace_selector(name: &str) -> String {
  if name.starts_with("special:") || name.parse::<i64>().is_ok() {
    name.to_owned()
  } else {
    format!("name:{name}")
  }
}

/// The TUI picker window, as Hyprland reports it while it has focus.
struct PickerWindow {
  address: String,
  workspace: String,
}

fn focused_picker() -> Option<PickerWindow> {
  let window = focused_window()?;
  let picker_class = Some(crate::TUI_CLASS);
  if window["initialClass"].as_str() != picker_class && window["class"].as_str() != picker_class {
    return None;
  }
  Some(PickerWindow {
    address: address_of(&window)?.to_owned(),
    workspace: window.pointer("/workspace/name")?.as_str()?.to_owned(),
  })
}

/// Parks the picker on a hidden workspace and focuses the target. Focusing
/// warps the cursor to the target's centre, which is often under the floating
/// picker; with `follow_mouse` the slightest motion would focus it again.
fn hand_over(picker: &PickerWindow, target: &str) -> Result<(), &'static str> {
  eval_window_script(&format!(
    "local target = assert(hl.get_window({}), 'target window closed'); \
     local picker = assert(hl.get_window({}), 'picker window closed'); \
     hl.dispatch(hl.dsp.window.move({{ workspace = {}, follow = false, window = picker }})); \
     hl.dispatch(hl.dsp.focus({{ window = target }}))",
    lua_string(&format!("address:{target}")),
    lua_string(&format!("address:{}", picker.address)),
    lua_string(PICKER_PARKING),
  ))
}

/// Returns the picker to its workspace with focus, so it can show the error.
fn bring_back(picker: &PickerWindow) {
  let _ = eval_window_script(&format!(
    "local picker = assert(hl.get_window({}), 'picker window closed'); \
     hl.dispatch(hl.dsp.window.move({{ workspace = {}, follow = false, window = picker }})); \
     hl.dispatch(hl.dsp.focus({{ window = picker }}))",
    lua_string(&format!("address:{}", picker.address)),
    lua_string(&workspace_selector(&picker.workspace)),
  ));
}

fn eval_window_script(script: &str) -> Result<(), &'static str> {
  match hyprland_ipc::eval(script) {
    Ok(None) => Ok(()),
    Ok(Some(message)) => {
      crate::diagnostic(format_args!("{message}"));
      Err("focus_error")
    }
    Err(error) => {
      crate::diagnostic(format_args!("{error}"));
      Err("focus_error")
    }
  }
}

pub(crate) fn insert_from_terminal(
  sequence: &str,
  target: Option<&str>,
) -> Result<(), &'static str> {
  let target = target
    .filter(|address| valid_address(address))
    .ok_or("focus_error")?;
  let picker = focused_picker().ok_or("focus_error")?;
  if target == picker.address {
    return Err("focus_error");
  }
  let result = hand_over(&picker, target).and_then(|()| deliver(sequence, true, Some(target)));
  if result.is_err() {
    bring_back(&picker);
  }
  result
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn accepts_only_nonzero_hyprland_addresses_for_focus() {
    assert!(valid_address("0x1234ab"));
    for address in ["", "0x0", "0x0000", "0xbad\"}", "0x0123456789abcdef1"] {
      assert!(!valid_address(address), "{address}");
    }
  }

  #[test]
  fn terminals_paste_with_control_shift_and_other_windows_with_control() {
    for names in [
      [Some("kitty"), Some("kitty"), None],
      [Some("Alacritty"), None, None],
      [Some("argvus-launcher-tui"), None, Some("kitty")],
      [None, Some("org.wezfurlong.wezterm"), Some("wezterm-gui")],
    ] {
      assert_eq!(
        PasteShortcut::for_names(names),
        PasteShortcut::ControlShift,
        "{names:?}"
      );
    }
    for names in [
      [Some("google-chrome"), Some("google-chrome"), Some("chrome")],
      [Some("firefox"), None, Some("firefox")],
      [Some("code-oss"), None, Some("electron")],
      [None, None, None],
    ] {
      assert_eq!(
        PasteShortcut::for_names(names),
        PasteShortcut::Control,
        "{names:?}"
      );
    }
  }

  #[test]
  fn shortcut_dispatch_quotes_its_values() {
    assert_eq!(
      send_shortcut_lua("0xab", PasteShortcut::ControlShift),
      "hl.dispatch(hl.dsp.send_shortcut({ mods = \"\\067\\084\\082\\076\\032\\083\\072\\073\\070\\084\", \
       key = \"V\", window = \"\\097\\100\\100\\114\\101\\115\\115\\058\\048\\120\\097\\098\" }))"
    );
  }

  #[test]
  fn lua_strings_cannot_close_their_literal() {
    assert_eq!(lua_string("a\"b"), "\"\\097\\034\\098\"");
    assert_eq!(lua_string(""), "\"\"");
  }

  #[test]
  fn named_workspaces_get_a_selector_prefix() {
    assert_eq!(workspace_selector("4"), "4");
    assert_eq!(workspace_selector("-98"), "-98");
    assert_eq!(workspace_selector("special:notes"), "special:notes");
    assert_eq!(workspace_selector("dev"), "name:dev");
  }
}
