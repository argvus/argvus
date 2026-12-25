//! Loading of the small system-wide Greeter configuration.
//!
//! Configuration is intentionally read-only at runtime. The greeter needs
//! presentation defaults and a session preference, but it must not mutate
//! system configuration while a user is waiting to authenticate.

use serde::Deserialize;
use std::{
  fs,
  path::{Path, PathBuf},
};
use tracing::{error, info};

const CONFIG_PATH: &str = "/etc/argvus/greeter.toml";
// Kept as a compatibility default for existing configuration files. The TUI
// itself does not render a wallpaper, but deserializing this field preserves
// the established configuration contract.
const DEFAULT_WALLPAPER: &str = "/usr/share/backgrounds/argvus/argvus-dark.jxl";

/// Top-level Greeter configuration parsed from TOML.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Config {
  /// Presentation preferences used by the TUI.
  pub appearance: AppearanceConfig,
  /// Session preference used to mark the initial Wayland selection.
  pub session: SessionConfig,
}

/// Optional clock/date presentation settings.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AppearanceConfig {
  /// Legacy wallpaper path retained for configuration compatibility.
  pub wallpaper: PathBuf,
  /// Whether the local clock should be drawn.
  pub show_clock: bool,
  /// Whether the date should accompany the clock.
  pub show_date: bool,
}

/// Session selection policy for the initial login screen.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct SessionConfig {
  /// Case-insensitive session id, name, or desktop name to prefer.
  pub default: String,
}

impl Default for AppearanceConfig {
  fn default() -> Self {
    // These defaults are safe for a fresh installation and keep the login
    // screen useful when the optional configuration file is absent.
    Self {
      wallpaper: PathBuf::from(DEFAULT_WALLPAPER),
      show_clock: true,
      show_date: true,
    }
  }
}

impl Default for SessionConfig {
  fn default() -> Self {
    // ARGVUS is preferred, with discovery still retaining every installed
    // Wayland session as an available fallback.
    Self {
      default: "argvus".to_string(),
    }
  }
}

/// The configuration in use and whether the file on disk could be used.
#[derive(Debug)]
pub struct LoadedConfig {
  pub config: Config,
  /// The file exists but is malformed or unreadable, so `config` holds the
  /// defaults. The login screen tells the administrator.
  pub is_invalid: bool,
}

impl Config {
  /// Loads `/etc/argvus/greeter.toml`. Its absence is normal.
  ///
  /// A mistake in the file never prevents the login: ending here would leave
  /// an empty compositor with no way to log in and fix it.
  pub fn load() -> LoadedConfig {
    Self::load_from(Path::new(CONFIG_PATH))
  }

  fn load_from(path: &Path) -> LoadedConfig {
    let parsed = match fs::read_to_string(path) {
      Ok(contents) => toml::from_str(&contents).map_err(anyhow::Error::from),
      Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
        info!(path = %path.display(), "configuration not found, using defaults");
        Ok(Self::default())
      }
      Err(error) => Err(error.into()),
    };
    match parsed {
      Ok(config) => LoadedConfig {
        config,
        is_invalid: false,
      },
      Err(error) => {
        error!(path = %path.display(), %error, "invalid configuration, using defaults");
        LoadedConfig {
          config: Self::default(),
          is_invalid: true,
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn load(test: &str, contents: Option<&[u8]>) -> LoadedConfig {
    let path =
      std::env::temp_dir().join(format!("argvus-greeter-{test}-{}.toml", std::process::id()));
    if let Some(contents) = contents {
      fs::write(&path, contents).unwrap();
    }
    let loaded = Config::load_from(&path);
    let _ = fs::remove_file(&path);
    loaded
  }

  #[test]
  fn bug_003_an_invalid_file_falls_back_to_the_defaults_and_is_reported() {
    for (test, contents) in [
      ("syntax", b"[session\ndefault =".as_slice()),
      ("type", b"[appearance]\nshow_clock = \"yes\"\n"),
      ("encoding", &[0xff, 0xfe]),
    ] {
      let loaded = load(test, Some(contents));
      assert!(loaded.is_invalid, "{test}");
      assert_eq!(loaded.config.session.default, "argvus");
      assert!(loaded.config.appearance.show_clock);
    }
  }

  #[test]
  fn a_valid_or_absent_file_is_not_reported() {
    let loaded = load("valid", Some(b"[session]\ndefault = \"gnome\"\n"));
    assert!(!loaded.is_invalid);
    assert_eq!(loaded.config.session.default, "gnome");
    assert!(!load("absent", None).is_invalid);
  }
}
