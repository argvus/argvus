//! System-operation validation and dispatch of the Settings pages.
use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{SystemTime, UNIX_EPOCH};

use argvus_control_center_core::config::AppConfig;
use argvus_control_center_core::files::{create_temporary, sync_parent};

use super::{host, keyboard, locale, pacman_repositories, time};

mod boot;
mod packages;
mod power;
#[cfg(feature = "printers")]
mod printers;
mod privileges;
#[cfg(feature = "snapshot")]
mod snapshot;
mod streaming;

pub(super) use boot::{backup_file, boot_write_atomic};
use boot::{run_boot, validate_boot};
use packages::{run_package, service_args, validate_package};
use power::{run_power, set_governor, validate_power};
use privileges::ensure_root;
pub(super) use streaming::{CommandIo, stream_command};

const ELEVATED_ENV: &str = "ARGVUS_SYSTEM_SETTINGS_ELEVATED";
const LOCALE_GEN: &str = "/etc/locale.gen";

pub fn run(args: &[String]) -> Result<(), String> {
  validate_args(args)?;
  if let [area, action, values @ ..] = args
    && area == "package"
    && action == "assisted-check"
  {
    return run_package(action, values);
  }
  ensure_root(args)?;
  match args {
    [area, action, value] if area == "timezone" && action == "set" => {
      run_command("timedatectl", &["set-timezone", "--", value])
    }
    [area, action, value] if area == "hostname" && action == "set" => {
      host::validate_hostname(value)?;
      run_command("hostnamectl", &["set-hostname", value])
    }
    [area, action, value] if area == "datetime" && action == "ntp" => {
      run_command("timedatectl", &["set-ntp", value])
    }
    [area, action, value] if area == "datetime" && action == "set" => {
      run_command("timedatectl", &["set-time", value])
    }
    [area, action, values @ ..] if area == "locale" && action == "set-generated" => {
      set_generated_locales(values)
    }
    [area, action, layout] if area == "keyboard" && action == "layout" => {
      run_command("localectl", &["set-x11-keymap", "--", layout])
    }
    [area, action, layout, variant] if area == "keyboard" && action == "variant" => {
      run_command("localectl", &["set-x11-keymap", "--", layout, "", variant])
    }
    [area, action, keymap] if area == "keyboard" && action == "console-keymap" => {
      run_command("localectl", &["set-keymap", "--", keymap])
    }
    [area, action, unit] if area == "service" => {
      let args = service_args(action, unit)?;
      run_command(
        "systemctl",
        &args.iter().map(String::as_str).collect::<Vec<_>>(),
      )
    }
    [area, action, governor] if area == "governor" && action == "set" => set_governor(governor),
    [area, action, values @ ..] if area == "power" => run_power(action, values),
    #[cfg(feature = "printers")]
    [area, action, values @ ..] if area == "printer" => printers::run(action, values),
    #[cfg(feature = "snapshot")]
    [area, action, values @ ..] if area == "snapshot" => snapshot::run(action, values),
    [area, action, values @ ..] if area == "boot" => run_boot(action, values),
    [area, action, values @ ..] if area == "package" => run_package(action, values),
    [area, action, values @ ..] if area == "package-interactive" => {
      packages::run_package_interactive(action, values)
    }
    [area, action, value] if area == "config" && action == "icons" => set_appearance_icons(value),
    _ => Err("unsupported system-settings command".to_string()),
  }
}

fn set_appearance_icons(value: &str) -> Result<(), String> {
  let enabled = match value {
    "true" => true,
    "false" => false,
    _ => return Err("config icons value must be true or false".into()),
  };
  let mut config = AppConfig::load();
  config.set_icons(enabled)
}

fn validate_args(args: &[String]) -> Result<(), String> {
  match args {
    [area, action, value] if area == "timezone" && action == "set" => {
      if time::is_valid_timezone_name(value) {
        Ok(())
      } else {
        Err(format!("invalid time zone: {value}"))
      }
    }
    [area, action, value] if area == "hostname" && action == "set" => {
      host::validate_hostname(value)
    }
    [area, action, value] if area == "datetime" && action == "ntp" => match value.as_str() {
      "true" | "false" => Ok(()),
      _ => Err("NTP value must be true or false".to_string()),
    },
    [area, action, value] if area == "datetime" && action == "set" => {
      time::is_valid_datetime(value)
        .then_some(())
        .ok_or_else(|| "invalid date/time (expected YYYY-MM-DD HH:MM:SS)".to_string())
    }
    [area, action, values @ ..] if area == "locale" && action == "set-generated" => {
      if values.is_empty() {
        return Err("select at least one locale".into());
      }
      for value in values {
        let Some((name, encoding)) = value.split_once(' ') else {
          return Err(format!("invalid locale.gen entry: {value}"));
        };
        if !locale::is_locale_name(name) || !locale::is_encoding_name(encoding) {
          return Err(format!("invalid locale.gen entry: {value}"));
        }
      }
      Ok(())
    }
    [area, action, layout] if area == "keyboard" && action == "layout" => {
      if keyboard::is_xkb_name(layout) {
        Ok(())
      } else {
        Err(format!("invalid keyboard layout: {layout}"))
      }
    }
    [area, action, layout, variant] if area == "keyboard" && action == "variant" => {
      if keyboard::is_xkb_name(layout) && (variant.is_empty() || keyboard::is_xkb_name(variant)) {
        Ok(())
      } else {
        Err("invalid keyboard variant".to_string())
      }
    }
    [area, action, keymap] if area == "keyboard" && action == "console-keymap" => {
      if keyboard::is_keymap_name(keymap) {
        Ok(())
      } else {
        Err(format!("invalid console keymap: {keymap}"))
      }
    }
    [area, action, unit] if area == "service" => service_args(action, unit).map(|_| ()),
    [area, action, governor] if area == "governor" && action == "set" => (!governor.is_empty()
      && governor.len() <= 64
      && governor
        .chars()
        .all(|value| value.is_ascii_alphanumeric() || matches!(value, '-' | '_')))
    .then_some(())
    .ok_or_else(|| "unsupported governor".into()),
    [area, action, values @ ..] if area == "power" => validate_power(action, values),
    #[cfg(feature = "printers")]
    [area, action, values @ ..] if area == "printer" => printers::validate(action, values),
    #[cfg(feature = "snapshot")]
    [area, action, values @ ..] if area == "snapshot" => {
      argvus_control_center_snapshot::backend::validate_helper(action, values)
        .map_err(|error| error.to_string())
    }
    [area, action, values @ ..] if area == "boot" => validate_boot(action, values),
    [area, action, values @ ..] if matches!(area.as_str(), "package" | "package-interactive") => {
      validate_package(action, values)
    }
    [area, action, value] if area == "config" && action == "icons" => match value.as_str() {
      "true" | "false" => Ok(()),
      _ => Err("config icons value must be true or false".to_string()),
    },
    _ => {
      Err("usage: argvus-control-center system-settings <domain> <action> [value...]".to_string())
    }
  }
}

fn set_generated_locales(values: &[String]) -> Result<(), String> {
  if values.is_empty() {
    return Err("select at least one locale".into());
  }
  let path = Path::new(LOCALE_GEN);
  let contents = fs::read_to_string(path).map_err(|error| format!("{LOCALE_GEN}: {error}"))?;
  let entries = locale::parse_locale_gen(&contents);
  let valid: BTreeSet<String> = entries
    .iter()
    .map(|entry| format!("{} {}", entry.locale, entry.encoding))
    .collect();
  let selected: BTreeSet<String> = values.iter().cloned().collect();
  for value in &selected {
    if !valid.contains(value) {
      return Err(format!("locale is not listed in {LOCALE_GEN}: {value}"));
    }
  }
  let updated = locale::apply_locale_gen(&contents, &selected);
  if updated != contents {
    write_atomic(path, &updated)?;
  }
  stream_command("locale-gen", &[])
}

fn write_atomic(path: &Path, contents: &str) -> Result<(), String> {
  let metadata = fs::metadata(path).map_err(|error| error.to_string())?;
  replace_atomic(path, contents, metadata.permissions())
}

pub(super) fn replace_atomic(
  path: &Path,
  contents: &str,
  permissions: fs::Permissions,
) -> Result<(), String> {
  use std::os::fd::AsRawFd as _;
  let reject_symlink = || match fs::symlink_metadata(path) {
    Ok(metadata) if metadata.file_type().is_symlink() => {
      Err("refusing to replace a symlink".to_owned())
    }
    Ok(_) => Ok(()),
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
    Err(error) => Err(error.to_string()),
  };
  reject_symlink()?;
  let (tmp, mut file) = create_temporary(path, 0o600).map_err(|error| error.to_string())?;
  let result = (|| {
    if let Err(error) = file.set_permissions(permissions) {
      let mut statistics = std::mem::MaybeUninit::<libc::statfs>::uninit();
      // SAFETY: descriptor is live and statistics points to writable statfs storage.
      let fat = unsafe { libc::fstatfs(file.as_raw_fd(), statistics.as_mut_ptr()) } == 0
        // SAFETY: evaluated only after successful initialization by fstatfs.
        && matches!(unsafe { statistics.assume_init() }.f_type, libc::MSDOS_SUPER_MAGIC | 0x2011bab0);
      if error.raw_os_error() != Some(libc::EPERM) || !fat {
        return Err(error.to_string());
      }
    }
    file
      .write_all(contents.as_bytes())
      .and_then(|()| file.sync_all())
      .map_err(|error| error.to_string())?;
    reject_symlink()?;
    fs::rename(&tmp, path).map_err(|error| error.to_string())
  })();
  if result.is_err() {
    let _ = fs::remove_file(&tmp);
  } else {
    sync_parent(path);
  }
  result
}

fn run_command(command: &str, args: &[&str]) -> Result<(), String> {
  let output = argvus_control_center_core::process::command(command)
    .args(args)
    .stdin(Stdio::null())
    .output()
    .map_err(|error| format!("{command}: {error}"))?;
  if output.status.success() {
    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout.trim().is_empty() {
      println!("ok");
    } else {
      print!("{stdout}");
    }
    Ok(())
  } else {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    Err(if stderr.is_empty() {
      format!("{command} exited with {}", output.status)
    } else {
      stderr
    })
  }
}

#[cfg(test)]
mod tests;
