//! Wallpaper catalog and selection, shared by the GTK and terminal galleries.
use argvus_theme_selector::{model::Catalog, preview};
use std::path::{Path, PathBuf};

/// The installed themes and the wallpaper in use.
pub(crate) struct Library {
  pub catalog: Catalog,
  /// Wallpaper of the configuration, when it names one.
  pub current: Option<PathBuf>,
}

impl Library {
  pub(crate) fn load(locale: &str) -> Self {
    let config = argvus_config_core::ConfigStore::from_environment()
      .and_then(|store| store.load_effective())
      .ok();
    let setting = |key| {
      config
        .as_ref()
        .and_then(|document| document.get(key))
        .and_then(serde_json::Value::as_str)
    };
    let active = setting("/appearance/theme")
      .unwrap_or("argvus-dark")
      .trim_end_matches("-spaced");
    let catalog = Catalog::load(locale, active.into()).unwrap_or_else(|error| {
      eprintln!("argvus-wallpapers: {error}");
      Catalog {
        active: active.into(),
        ..Catalog::default()
      }
    });
    Self {
      catalog,
      current: setting("/appearance/wallpaper").map(PathBuf::from),
    }
  }

  /// The wallpaper on the desktop: the configured one, or the theme's own.
  pub(crate) fn active_wallpaper(&self) -> Option<&Path> {
    self
      .current
      .as_deref()
      .or_else(|| self.catalog.current()?.wallpaper.as_deref())
  }
}

/// Why a wallpaper was not chosen or applied.
#[derive(Debug)]
pub(crate) struct Failure {
  /// Key of the message for the user, in the `appearance` catalog.
  pub message_key: &'static str,
  /// Technical cause, for the log.
  pub detail: String,
}

impl Failure {
  fn new(message_key: &'static str, detail: String) -> Self {
    Self {
      message_key,
      detail,
    }
  }
}

/// Asks for an image through the default file manager and waits for the choice.
/// Returns `None` when it is cancelled.
pub(crate) fn choose_file() -> Result<Option<PathBuf>, Failure> {
  argvus_control_center_core::picker::pick_file("argvus-wallpaper-picker", "wallpaper-selection")
    .map_err(|error| Failure::new("wallpapers.open_error", error))
}

/// Saves `path` as the wallpaper and waits until the desktop shows it.
pub(crate) fn apply(path: &Path) -> Result<(), Failure> {
  if preview::wallpaper_png(path).is_none() {
    return Err(Failure::new(
      "wallpapers.invalid",
      path.display().to_string(),
    ));
  }
  argvus_control_center_appearance::persist_wallpaper_canonical(path)
    .and_then(|()| verify_wallpaper(path))
    .map_err(|error| Failure::new("wallpapers.apply_error", error))
}

pub(crate) fn same_file(left: &Path, right: &Path) -> bool {
  left
    .canonicalize()
    .is_ok_and(|left| right.canonicalize().is_ok_and(|right| left == right))
}

fn verify_wallpaper(path: &Path) -> Result<(), String> {
  let confirmed = std::process::Command::new("hyprctl")
    .args(["hyprpaper", "listactive"])
    .output()
    .is_ok_and(|output| {
      output.status.success() && active_on_monitor(&String::from_utf8_lossy(&output.stdout), path)
    });
  if confirmed || active_in_swaybg(path) {
    Ok(())
  } else {
    Err(format!(
      "The wallpaper backend did not confirm {}",
      path.display()
    ))
  }
}

fn active_in_swaybg(path: &Path) -> bool {
  use std::os::unix::ffi::OsStrExt;

  let arguments = std::process::Command::new("systemctl")
    .args([
      "--user",
      "show",
      "argvus-wallpaper.service",
      "--property=MainPID",
      "--value",
    ])
    .output()
    .ok()
    .filter(|output| output.status.success())
    .and_then(|output| String::from_utf8(output.stdout).ok())
    .and_then(|pid| pid.trim().parse::<u32>().ok())
    .filter(|pid| *pid != 0)
    .and_then(|pid| std::fs::read(format!("/proc/{pid}/cmdline")).ok());
  let Some(arguments) = arguments else {
    return false;
  };
  let mut arguments = arguments.split(|byte| *byte == 0);
  if !arguments.next().is_some_and(|binary| {
    Path::new(std::ffi::OsStr::from_bytes(binary)).file_name() == Some("swaybg".as_ref())
  }) {
    return false;
  }
  let current = arguments.skip_while(|argument| *argument != b"-i").nth(1);
  current.is_some_and(|current| same_file(Path::new(std::ffi::OsStr::from_bytes(current)), path))
}

fn active_on_monitor(output: &str, path: &Path) -> bool {
  output.lines().any(|line| {
    line
      .split_once(": ")
      .or_else(|| line.split_once(" = "))
      .is_some_and(|(_, current)| Path::new(current) == path || same_file(Path::new(current), path))
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn verifies_active_wallpaper_with_unicode_and_spaces() {
    let path = Path::new("/images/Verão azul.png");
    assert!(active_on_monitor(
      "DP-1: /images/Verão azul.png
",
      path
    ));
    assert!(!active_on_monitor(
      "DP-1: /images/Verão azul.png.old
",
      path
    ));
    assert!(!active_on_monitor(
      "error: unable to connect
",
      path
    ));
  }
}
