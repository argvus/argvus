//! Starts the applications that the user chose in the Autostart page.
//!
//! systemd already turns every `autostart/*.desktop` file into a user unit and
//! applies `OnlyShowIn`, `TryExec` and the other keys. ARGVUS starts only the
//! ones with a file in the user's own directory: the system directory also holds
//! agents and applets of other desktops, which ARGVUS replaces.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Starts the units of the enabled entries of `config_home/autostart`.
/// Returns the exit status of the command.
pub fn run(config_home: &Path) -> i32 {
  let units = enabled_units(&config_home.join("autostart"));
  if units.is_empty() {
    return 0;
  }
  // The units are generated when the user manager starts, and it may be older
  // than the last change of these files.
  if !systemctl(&["daemon-reload"]) {
    eprintln!("argvus: could not reload the user manager before the autostart");
  }
  let mut status = 0;
  for unit in units {
    // One broken entry must not stop the others.
    if !systemctl(&["start", "--no-block", &unit]) {
      eprintln!("argvus: could not start {unit}");
      status = 1;
    }
  }
  status
}

fn systemctl(arguments: &[&str]) -> bool {
  Command::new("systemctl")
    .arg("--user")
    .args(arguments)
    .status()
    .is_ok_and(|status| status.success())
}

fn enabled_units(directory: &Path) -> Vec<String> {
  let mut units: Vec<String> = fs::read_dir(directory)
    .into_iter()
    .flatten()
    .flatten()
    .filter_map(|entry| {
      let path = entry.path();
      let name = path
        .file_name()?
        .to_str()?
        .strip_suffix(".desktop")?
        .to_owned();
      let is_enabled = is_enabled(&fs::read_to_string(&path).ok()?);
      is_enabled.then(|| unit_name(&name))
    })
    .collect();
  units.sort();
  units
}

/// Whether a desktop file lets its application start with the session.
fn is_enabled(content: &str) -> bool {
  let mut in_entry = false;
  for line in content.lines().map(str::trim) {
    if line.starts_with('[') {
      in_entry = line == "[Desktop Entry]";
      continue;
    }
    let Some((key, value)) = line.split_once('=').filter(|_| in_entry) else {
      continue;
    };
    let (key, value) = (key.trim(), value.trim());
    let is_disabled = (key == "Hidden" && value.eq_ignore_ascii_case("true"))
      || (key.eq_ignore_ascii_case("X-GNOME-Autostart-enabled")
        && value.eq_ignore_ascii_case("false"));
    if is_disabled {
      return false;
    }
  }
  true
}

/// The unit that `systemd-xdg-autostart-generator` makes for a desktop file,
/// with its name escaped as `systemd-escape` does.
fn unit_name(desktop_id: &str) -> String {
  let mut escaped = String::new();
  for (index, byte) in desktop_id.bytes().enumerate() {
    match byte {
      b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b':' | b'_' => escaped.push(byte as char),
      b'.' if index > 0 => escaped.push('.'),
      _ => escaped.push_str(&format!("\\x{byte:02x}")),
    }
  }
  format!("app-{escaped}@autostart.service")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn unit_names_match_the_systemd_generator() {
    assert_eq!(
      unit_name("gnome-keyring-pkcs11"),
      r"app-gnome\x2dkeyring\x2dpkcs11@autostart.service"
    );
    assert_eq!(
      unit_name("org.gnome.Evolution"),
      "app-org.gnome.Evolution@autostart.service"
    );
  }

  #[test]
  fn disabled_entries_are_recognized() {
    assert!(is_enabled("[Desktop Entry]\nExec=a\n"));
    assert!(!is_enabled("[Desktop Entry]\nHidden=true\n"));
    assert!(!is_enabled(
      "[Desktop Entry]\nX-GNOME-Autostart-enabled=false\n"
    ));
    assert!(is_enabled(
      "[Desktop Entry]\nExec=a\n[Desktop Action b]\nHidden=true\n"
    ));
  }

  #[test]
  fn only_enabled_desktop_files_of_the_user_become_units() {
    let directory = std::env::temp_dir().join(format!("argvus-autostart-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("on.desktop"), "[Desktop Entry]\nExec=a\n").unwrap();
    fs::write(
      directory.join("off.desktop"),
      "[Desktop Entry]\nHidden=true\n",
    )
    .unwrap();
    fs::write(directory.join("note.txt"), "x").unwrap();
    assert_eq!(enabled_units(&directory), ["app-on@autostart.service"]);
    assert!(enabled_units(&directory.join("missing")).is_empty());
    fs::remove_dir_all(&directory).unwrap();
  }
}
