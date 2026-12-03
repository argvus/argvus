//! Entry point for interactive updates from the Control Center or a console.

use crate::exec::{Failure, Outcome};
use argvus_i18n::{Lang, user_locale};
use std::ffi::OsString;
use std::process::{Command, ExitCode};

fn invoke(program: &str, arguments: &[&str]) -> Result<(), Failure> {
  let status = Command::new(program)
    .args(arguments)
    .status()
    .map_err(|error| Failure::new(format!("{program}: {error}")))?;
  if status.success() {
    Ok(())
  } else {
    Err(Failure::new(format!("{program} exited with {status}")))
  }
}

fn helper(lang: Lang, domain: &str, action: &str) -> Result<(), Failure> {
  invoke(
    "/usr/lib/argvus/commands/control-center",
    &["system-settings", domain, action, &lang.locale()],
  )
}

fn preview() {
  let unprivileged = Command::new("/usr/bin/id")
    .arg("-u")
    .output()
    .is_ok_and(|result| result.status.success() && result.stdout != b"0\n");
  if !unprivileged || !std::path::Path::new("/usr/bin/checkupdates").is_file() {
    println!(
      "Fresh package estimate unavailable. Pacman will resolve the transaction at execution."
    );
    return;
  }
  let status = Command::new("/usr/bin/timeout")
    .args(["120", "/usr/bin/checkupdates", "--nocolor"])
    .status();
  match status.ok().and_then(|status| status.code()) {
    Some(0) => println!("Estimate from a separate package database."),
    Some(2) => println!("No updates found in the separate package database."),
    _ => println!(
      "Fresh package estimate unavailable. Pacman will resolve the transaction at execution."
    ),
  }
}

fn verify(lang: Lang) -> Result<(), Failure> {
  invoke("/usr/bin/pacman", &["-Dk"])?;
  invoke("/usr/bin/systemctl", &["--failed", "--no-pager"])?;
  if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none() {
    println!("{} argvus update verify", lang.tr("update.session_pending"));
    return Ok(());
  }
  for unit in ["argvus-session.target", "argvus-shell.service"] {
    invoke("/usr/bin/systemctl", &["--user", "is-active", unit])?;
  }
  invoke("/usr/bin/hyprctl", &["version"])?;
  let result = Command::new("/usr/bin/hyprctl")
    .arg("configerrors")
    .output()
    .map_err(|error| Failure::new(error.to_string()))?;
  if !result.status.success() || !String::from_utf8_lossy(&result.stdout).trim().is_empty() {
    return Err(Failure::new(format!(
      "Hyprland configuration check failed: {}",
      String::from_utf8_lossy(&result.stdout)
    )));
  }
  println!("{} argvus update verify", lang.tr("update.session_checked"));
  Ok(())
}

fn successful_update() -> Result<bool, Failure> {
  let directory =
    std::fs::read_dir("/var/log/argvus-update").map_err(|error| Failure::new(error.to_string()))?;
  let latest = directory
    .filter_map(Result::ok)
    .filter(|entry| {
      entry
        .path()
        .extension()
        .is_some_and(|extension| extension == "log")
    })
    .max_by_key(|entry| entry.file_name())
    .ok_or_else(|| Failure::new("No assisted update record is available"))?;
  let record =
    std::fs::read_to_string(latest.path()).map_err(|error| Failure::new(error.to_string()))?;
  if record.lines().last() == Some("No installed package changes observed") {
    return Ok(false);
  }
  let version = Command::new("/usr/bin/pacman")
    .args(["-Q", "argvus"])
    .output()
    .map_err(|error| Failure::new(error.to_string()))?;
  let expected = format!(
    "Packages changed; database check passed: {}",
    String::from_utf8_lossy(&version.stdout).trim()
  );
  if !version.status.success() || record.lines().last() != Some(expected.as_str()) {
    return Err(Failure::new(
      "The latest assisted update has no verified result for the installed ARGVUS version",
    ));
  }
  Ok(true)
}

fn back_up_configuration() -> Result<(), Failure> {
  let config_home = std::env::var_os("ARGVUS_CONFIG_HOME")
    .filter(|value| !value.is_empty())
    .or_else(|| std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()))
    .map(std::path::PathBuf::from)
    .or_else(|| std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".config")))
    .filter(|path| path.is_absolute())
    .ok_or_else(|| Failure::new("No absolute ARGVUS configuration directory"))?;
  if !config_home.join("argvus").exists() {
    return Ok(());
  }
  let state_home = std::env::var_os("XDG_STATE_HOME")
    .map(std::path::PathBuf::from)
    .filter(|path| path.is_absolute())
    .or_else(|| {
      std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".local/state"))
    })
    .ok_or_else(|| Failure::new("No ARGVUS state directory"))?;
  let backups = state_home.join("argvus/update");
  std::fs::create_dir_all(&backups).map_err(|error| Failure::new(error.to_string()))?;
  let source = config_home
    .join("argvus")
    .canonicalize()
    .map_err(|error| Failure::new(error.to_string()))?;
  let backups = backups
    .canonicalize()
    .map_err(|error| Failure::new(error.to_string()))?;
  if backups.starts_with(source) {
    return Err(Failure::new(
      "The configuration backup directory is inside the configuration tree",
    ));
  }
  let directory = Command::new("/usr/bin/mktemp")
    .arg("-d")
    .arg(backups.join("config.XXXXXXXX"))
    .output()
    .map_err(|error| Failure::new(error.to_string()))?;
  if !directory.status.success() {
    return Err(Failure::new(
      "Could not create a private configuration backup directory",
    ));
  }
  let directory =
    String::from_utf8(directory.stdout).map_err(|error| Failure::new(error.to_string()))?;
  let archive = std::path::Path::new(directory.trim_end_matches('\n')).join("argvus.tar");
  let result = Command::new("/usr/bin/tar")
    .args(["-cf"])
    .arg(&archive)
    .arg("-C")
    .arg(config_home)
    .args(["--", "argvus"])
    .status()
    .map_err(|error| Failure::new(error.to_string()))?;
  if !result.success() {
    return Err(Failure::new(
      "Configuration backup failed; migration was not started",
    ));
  }
  println!("Configuration backup: {}", archive.display());
  Ok(())
}

fn migrate(lang: Lang) -> Result<(), Failure> {
  let uid = Command::new("/usr/bin/id")
    .arg("-u")
    .output()
    .map_err(|error| Failure::new(error.to_string()))?;
  if !uid.status.success() || uid.stdout == b"0\n" {
    println!(
      "{} argvus update resume",
      lang.tr("update.migration_pending")
    );
    return Ok(());
  }
  if !successful_update()? {
    return Ok(());
  }
  back_up_configuration()?;
  invoke("/usr/bin/argvus", &["config", "migrate"])?;
  invoke("/usr/bin/argvus", &["config", "validate"])?;
  invoke("/usr/bin/argvus", &["config", "project"])?;
  Ok(())
}

pub(crate) fn run(arguments: &[OsString]) -> Outcome {
  let lang = Lang::for_domain(&user_locale(), "control-center");
  match arguments {
    [action] if action == "check" => {
      helper(lang, "package", "assisted-check")?;
      println!("The Updates page also shows the available package estimate.");
    }
    [action] if action == "apply" => {
      preview();
      helper(lang, "package-interactive", "assisted-upgrade")?;
      migrate(lang)?;
      verify(lang)?;
    }
    [action] if action == "resume" => {
      migrate(lang)?;
      verify(lang)?;
    }
    [action] if action == "verify" => verify(lang)?,
    [] => println!("Usage: argvus update <check|apply|resume|verify>"),
    _ => {
      return Err(Failure::new(
        "usage: argvus update <check|apply|resume|verify>",
      ));
    }
  }
  Ok(ExitCode::SUCCESS)
}
