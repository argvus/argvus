//! The keyboard of the login screen.
//!
//! The packaged compositor configuration uses the `us` layout, and pacman keeps
//! an existing copy in `/etc/argvus` on upgrades. So the greeter reads the
//! keyboard the system was configured with and applies it to the running
//! compositor: a password typed on the wrong layout fails without a visible
//! reason, because the field is hidden.

use crate::handoff::is_instance_signature;
use anyhow::{Context, bail};
use serde::Deserialize;
use std::{
  collections::HashMap,
  fs,
  io::{Read, Write},
  os::unix::net::UnixStream,
  path::{Path, PathBuf},
  time::Duration,
};

const VCONSOLE_CONFIG: &str = "/etc/vconsole.conf";
const X11_KEYBOARD_CONFIG: &str = "/etc/X11/xorg.conf.d/00-keyboard.conf";
/// The table systemd uses to turn a console keymap into an XKB layout.
const KEYMAP_TABLE: &str = "/usr/share/systemd/kbd-model-map";
/// The layout of the packaged compositor configuration.
const PACKAGED_LAYOUT: &str = "us";
/// The login screen waits for the answer, so a stuck compositor must not hold it.
const IPC_TIMEOUT: Duration = Duration::from_millis(250);

/// XKB settings, each in the form the compositor takes. Only `layout` is
/// always present.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct XkbSettings {
  layout: String,
  model: String,
  variant: String,
  options: String,
}

/// What the login screen shows about the keyboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyboardState {
  /// The name of the active layout, for example `Portuguese (Brazil)`, when
  /// the compositor knows it.
  pub layout: Option<String>,
  pub caps_lock: bool,
}

/// The control socket of the greeter compositor.
pub struct Compositor {
  socket: PathBuf,
}

#[derive(Deserialize)]
struct OptionReply {
  #[serde(default)]
  str: String,
}

#[derive(Deserialize)]
struct DevicesReply {
  keyboards: Vec<Keyboard>,
}

#[derive(Deserialize)]
struct Keyboard {
  active_keymap: String,
  #[serde(rename = "capsLock", default)]
  caps_lock: bool,
  #[serde(default)]
  main: bool,
}

impl Compositor {
  /// The compositor this process runs in, or `None` outside Hyprland.
  pub fn from_env() -> Option<Self> {
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")?;
    let signature = std::env::var("HYPRLAND_INSTANCE_SIGNATURE")
      .ok()
      .filter(|signature| is_instance_signature(signature))?;
    Some(Self {
      socket: Path::new(&runtime_dir)
        .join("hypr")
        .join(signature)
        .join(".socket.sock"),
    })
  }

  /// Applies the keyboard of the system, unless the administrator chose one in
  /// the compositor configuration. A failure leaves the layout as it is.
  pub fn apply_system_keyboard(&self) {
    let Some(settings) = system_keyboard() else {
      tracing::info!("the system configures no keyboard layout");
      return;
    };
    match self.apply(&settings) {
      Ok(true) => tracing::info!(layout = %settings.layout, "system keyboard applied"),
      Ok(false) => tracing::info!("keeping the keyboard of the compositor configuration"),
      Err(error) => {
        tracing::warn!(
          error = format!("{error:#}"),
          "could not apply the system keyboard"
        )
      }
    }
  }

  /// Returns whether the settings were applied.
  fn apply(&self, settings: &XkbSettings) -> anyhow::Result<bool> {
    if self.option("kb_layout")? != PACKAGED_LAYOUT || !self.option("kb_variant")?.is_empty() {
      return Ok(false);
    }
    let reply = self.request(&format!("/eval {}", settings.to_lua()?))?;
    if reply != "ok" {
      bail!("the compositor answered {reply:?}");
    }
    Ok(true)
  }

  fn option(&self, name: &str) -> anyhow::Result<String> {
    let reply = self.request(&format!("j/getoption input:{name}"))?;
    let option: OptionReply =
      serde_json::from_str(&reply).with_context(|| format!("reading input:{name}"))?;
    // Hyprland versions differ in how they print an empty string.
    Ok(option.str.replace("[[EMPTY]]", ""))
  }

  /// The active layout and the Caps Lock state, or `None` when unknown.
  pub fn keyboard_state(&self) -> Option<KeyboardState> {
    keyboard_state(&self.request("j/devices").ok()?)
  }

  fn request(&self, request: &str) -> anyhow::Result<String> {
    let mut stream = UnixStream::connect(&self.socket).context("connecting to the compositor")?;
    stream.set_read_timeout(Some(IPC_TIMEOUT))?;
    stream.set_write_timeout(Some(IPC_TIMEOUT))?;
    stream.write_all(request.as_bytes())?;
    let mut reply = String::new();
    stream.read_to_string(&mut reply)?;
    Ok(reply.trim().to_owned())
  }
}

fn keyboard_state(devices: &str) -> Option<KeyboardState> {
  let devices: DevicesReply = serde_json::from_str(devices).ok()?;
  let caps_lock = devices.keyboards.iter().any(|keyboard| keyboard.caps_lock);
  // Hyprland reports `error` or `none` for a keymap without a name, such as
  // the one of a virtual keyboard.
  let mut named = devices
    .keyboards
    .iter()
    .filter(|keyboard| !matches!(keyboard.active_keymap.as_str(), "" | "error" | "none"));
  let first = named.clone().next();
  let active = named.find(|keyboard| keyboard.main).or(first);
  Some(KeyboardState {
    layout: active.map(|keyboard| keyboard.active_keymap.clone()),
    caps_lock,
  })
}

impl XkbSettings {
  fn new(layout: &str, model: &str, variant: &str, options: &str) -> Option<Self> {
    (!layout.is_empty()).then(|| Self {
      layout: layout.to_owned(),
      model: model.to_owned(),
      variant: variant.to_owned(),
      options: options.to_owned(),
    })
  }

  /// The configuration call for the compositor. The values become part of Lua
  /// code, so anything that is not an XKB name is refused.
  fn to_lua(&self) -> anyhow::Result<String> {
    let fields = [
      ("kb_layout", &self.layout),
      ("kb_model", &self.model),
      ("kb_variant", &self.variant),
      ("kb_options", &self.options),
    ];
    for (name, value) in fields {
      let is_xkb = |character: char| {
        character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '+' | ':' | ',' | '.')
      };
      if !value.chars().all(is_xkb) {
        bail!("invalid {name}: {value:?}");
      }
    }
    let input = fields
      .map(|(name, value)| format!("{name} = \"{value}\""))
      .join(", ");
    Ok(format!("hl.config({{ input = {{ {input} }} }})"))
  }
}

/// The keyboard configured with `localectl` or by the installer.
fn system_keyboard() -> Option<XkbSettings> {
  let read = |path: &str| fs::read_to_string(path).unwrap_or_default();
  let vconsole_config = read(VCONSOLE_CONFIG);
  let vconsole = parse_assignments(&vconsole_config);
  xkb_from_vconsole(&vconsole)
    .or_else(|| xkb_from_x11(&read(X11_KEYBOARD_CONFIG)))
    .or_else(|| xkb_from_keymap(&read(KEYMAP_TABLE), vconsole.get("KEYMAP")?))
}

/// Reads `NAME=value` lines, with optional quotes around the value.
fn parse_assignments(contents: &str) -> HashMap<&str, &str> {
  contents
    .lines()
    .map(str::trim)
    .filter(|line| !line.starts_with('#'))
    .filter_map(|line| line.split_once('='))
    .map(|(name, value)| (name.trim(), value.trim().trim_matches(['"', '\''])))
    .collect()
}

fn xkb_from_vconsole(vconsole: &HashMap<&str, &str>) -> Option<XkbSettings> {
  let value = |name| vconsole.get(name).copied().unwrap_or_default();
  XkbSettings::new(
    value("XKBLAYOUT"),
    value("XKBMODEL"),
    value("XKBVARIANT"),
    value("XKBOPTIONS"),
  )
}

/// Reads the `Option "XkbLayout" "br"` lines that systemd-localed writes.
fn xkb_from_x11(contents: &str) -> Option<XkbSettings> {
  let options: HashMap<String, &str> = contents
    .lines()
    .map(str::trim)
    .filter(|line| line.starts_with("Option"))
    .filter_map(|line| {
      let mut quoted = line.split('"').skip(1).step_by(2);
      Some((quoted.next()?.to_ascii_lowercase(), quoted.next()?))
    })
    .collect();
  let value = |name| options.get(name).copied().unwrap_or_default();
  XkbSettings::new(
    value("xkblayout"),
    value("xkbmodel"),
    value("xkbvariant"),
    value("xkboptions"),
  )
}

/// Looks a console keymap up in the systemd table, whose columns are the
/// keymap, layout, model, variant and options, with `-` for an empty one.
fn xkb_from_keymap(table: &str, keymap: &str) -> Option<XkbSettings> {
  table
    .lines()
    .filter(|line| !line.starts_with('#'))
    .find_map(|line| {
      let mut columns = line.split_whitespace();
      if columns.next()? != keymap {
        return None;
      }
      let mut column = || columns.next().filter(|value| *value != "-").unwrap_or("");
      XkbSettings::new(column(), column(), column(), column())
    })
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::{os::unix::net::UnixListener, thread};

  fn abnt2() -> XkbSettings {
    XkbSettings::new("br", "abnt2", "", "terminate:ctrl_alt_bksp").unwrap()
  }

  #[test]
  fn bug_004_every_system_source_gives_the_same_keyboard() {
    let vconsole = "# comment\nFONT=ter-v32n\nKEYMAP=br-abnt2\nXKBLAYOUT=\"br\"\nXKBMODEL=abnt2\nXKBOPTIONS=terminate:ctrl_alt_bksp\n";
    assert_eq!(
      xkb_from_vconsole(&parse_assignments(vconsole)),
      Some(abnt2())
    );

    let x11 = "Section \"InputClass\"\n  Identifier \"system-keyboard\"\n  MatchIsKeyboard \"on\"\n  Option \"XkbLayout\" \"br\"\n  Option \"XkbModel\" \"abnt2\"\n  Option \"XkbOptions\" \"terminate:ctrl_alt_bksp\"\nEndSection\n";
    assert_eq!(xkb_from_x11(x11), Some(abnt2()));

    let table = "# consolelayout\nbr-abnt2\tbr\tabnt2\t-\tterminate:ctrl_alt_bksp\tpt-BR\nus-acentos\tus\tpc105\tintl\t-\t-\n";
    assert_eq!(xkb_from_keymap(table, "br-abnt2"), Some(abnt2()));
    assert_eq!(
      xkb_from_keymap(table, "us-acentos"),
      XkbSettings::new("us", "pc105", "intl", "")
    );
    assert_eq!(xkb_from_keymap(table, "unknown"), None);
  }

  #[test]
  fn a_system_without_a_keyboard_gives_none() {
    assert_eq!(
      xkb_from_vconsole(&parse_assignments("KEYMAP=br-abnt2\n")),
      None
    );
    assert_eq!(xkb_from_x11(""), None);
  }

  #[test]
  fn only_xkb_names_reach_the_compositor() {
    assert_eq!(
      abnt2().to_lua().unwrap(),
      "hl.config({ input = { kb_layout = \"br\", kb_model = \"abnt2\", kb_variant = \"\", kb_options = \"terminate:ctrl_alt_bksp\" } })"
    );
    for layout in ["br\" })", "br\n", "br us", "br\\"] {
      let settings = XkbSettings::new(layout, "", "", "").unwrap();
      assert!(settings.to_lua().is_err(), "{layout:?}");
    }
  }

  #[test]
  fn the_state_comes_from_the_main_keyboard_and_any_caps_lock() {
    let devices = r#"{"mice": [], "keyboards": [
      {"active_keymap": "English (US)", "capsLock": true, "main": false},
      {"active_keymap": "Portuguese (Brazil)", "capsLock": false, "main": true}
    ]}"#;
    assert_eq!(
      keyboard_state(devices),
      Some(KeyboardState {
        layout: Some("Portuguese (Brazil)".to_owned()),
        caps_lock: true,
      })
    );
    let unnamed = r#"{"keyboards": [{"active_keymap": "error", "capsLock": true, "main": true}]}"#;
    assert_eq!(
      keyboard_state(unnamed),
      Some(KeyboardState {
        layout: None,
        caps_lock: true,
      })
    );
    assert_eq!(keyboard_state("unknown request"), None);
  }

  /// Answers one request per item and returns the requests.
  fn serve(
    test: &str,
    replies: Vec<&'static str>,
  ) -> (Compositor, thread::JoinHandle<Vec<String>>) {
    let socket = std::env::temp_dir().join(format!("greeter-{test}-{}", std::process::id()));
    let _ = fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).unwrap();
    let served = socket.clone();
    let server = thread::spawn(move || {
      let requests = replies
        .into_iter()
        .map(|reply| {
          let (mut stream, _) = listener.accept().unwrap();
          let mut request = [0; 1024];
          let length = stream.read(&mut request).unwrap();
          stream.write_all(reply.as_bytes()).unwrap();
          String::from_utf8_lossy(&request[..length]).into_owned()
        })
        .collect();
      let _ = fs::remove_file(served);
      requests
    });
    (Compositor { socket }, server)
  }

  #[test]
  fn bug_004_the_system_keyboard_replaces_only_the_packaged_layout() {
    let (compositor, server) = serve(
      "packaged",
      vec![r#"{"str": "us"}"#, r#"{"str": "[[EMPTY]]"}"#, "ok"],
    );
    assert!(compositor.apply(&abnt2()).unwrap());
    let requests = server.join().unwrap();
    assert!(requests[2].starts_with("/eval hl.config("));

    let (compositor, server) = serve("custom", vec![r#"{"str": "fr"}"#]);
    assert!(!compositor.apply(&abnt2()).unwrap());
    assert_eq!(server.join().unwrap().len(), 1);
  }
}
