//! Desktop launcher for the password generator's dedicated terminal.
use crate::commands::{PrivateCommand, required_executable};
use crate::control_center::{
  find_client_address, focus_window, status_code, try_lock, wait_for_registration,
};
use crate::exec::{Failure, Outcome, replace_process};
use argvus_config_core::{ConfigStore, password_generator::Interface};
use std::{
  ffi::OsString,
  process::{Command, ExitCode},
};

/// Opens the password generator in its dedicated terminal profile.
pub fn open(arguments: &[OsString]) -> Outcome {
  const CLASS: &str = "argvus-password-generator";
  const TITLE: &str = "ARGVUS Password Generator";
  match arguments {
    [argument] if argument == "--help" || argument == "-h" => {
      println!("usage: argvus password-generator");
      return Ok(ExitCode::SUCCESS);
    }
    [] => {}
    _ => return Err(Failure::new("usage: argvus password-generator")),
  }
  let executable = required_executable(PrivateCommand::PasswordGenerator.executable_name())?;
  let config = ConfigStore::from_environment()
    .and_then(|store| store.load_effective())
    .map_err(Failure::new)?;
  if !argvus_config_core::window_mode::allows_terminal_applications(&config)
    || Interface::from_document(&config) == Interface::Gtk
  {
    return Err(replace_process(Command::new(executable).arg("--gtk")));
  }

  let find_window = || {
    find_client_address(|client| {
      client["class"].as_str() == Some(CLASS) || client["initialClass"].as_str() == Some(CLASS)
    })
  };
  let Some(_lock) = try_lock("argvus-password-generator.lock")? else {
    return Ok(ExitCode::SUCCESS);
  };
  if let Some(address) = find_window() {
    focus_window(&address);
    return Ok(ExitCode::SUCCESS);
  }

  let argvus = std::env::current_exe()
    .map_err(|error| Failure::new(format!("cannot locate argvus: {error}")))?;
  let mut child = Command::new(argvus)
    .args([
      "tui-terminal",
      "--class",
      CLASS,
      "--title",
      TITLE,
      "--term",
      "kitty",
      "--profile",
      "password-generator",
      "--",
    ])
    .arg(executable)
    .spawn()
    .map_err(|error| Failure::with_code(format!("cannot open password generator: {error}"), 127))?;
  match wait_for_registration(&mut child, find_window)? {
    Some(status) if !status.success() => Err(Failure::exit_status(status_code(status))),
    _ => Ok(ExitCode::SUCCESS),
  }
}
