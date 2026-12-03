//! Line-oriented accessibility operations for terminal screen readers.

use std::{
  ffi::OsString,
  io::{self, IsTerminal, Write},
  process::{Command, ExitCode},
  time::{Duration, Instant},
};

use argvus_config_core::{ConfigStore, monitor_state};
use argvus_i18n::{Lang, tr};
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::terminal;

use crate::exec::{Failure, Outcome};

const USAGE: &str = "argvus accessibility [motion [on|off] | contrast [on|off] | scale [MONITOR VALUE] | reader [start]]";

pub(crate) fn run(arguments: &[OsString]) -> Outcome {
  match arguments {
    [] => {
      println!("argvus accessibility motion");
      println!("argvus accessibility reader");
      println!("argvus accessibility contrast");
      println!("argvus accessibility scale");
      Ok(ExitCode::SUCCESS)
    }
    [command] if command == "--help" || command == "-h" => {
      println!("{USAGE}");
      Ok(ExitCode::SUCCESS)
    }
    [command] if command == "contrast" => effect("high-contrast", "status"),
    [command, value] if command == "contrast" && value == "on" => effect("high-contrast", "on"),
    [command, value] if command == "contrast" && value == "off" => effect("high-contrast", "off"),
    [command] if command == "motion" => motion("status"),
    [command, value] if command == "motion" && value == "on" => motion("on"),
    [command, value] if command == "motion" && value == "off" => motion("off"),
    [command] if command == "scale" => scale(),
    [command, monitor, value] if command == "scale" => {
      let (Some(monitor), Some(value)) = (monitor.to_str(), value.to_str()) else {
        return Err(Failure::new(USAGE));
      };
      set_scale(monitor, value)
    }
    [command] if command == "reader" => {
      crate::assistive_tools::require_package()?;
      let output = Command::new("orca")
        .arg("--version")
        .output()
        .map_err(Failure::new)?;
      if !output.status.success() {
        return Err(Failure::new(output.status));
      }
      print!("{}", String::from_utf8_lossy(&output.stdout));
      let status = Command::new("busctl")
        .args(["--user", "status", "org.a11y.Bus"])
        .status()
        .map_err(Failure::new)?;
      Ok(ExitCode::from(status.code().unwrap_or(1) as u8))
    }
    [command, action] if command == "reader" && action == "start" => {
      crate::assistive_tools::reader(&[OsString::from("start")])
    }
    _ => Err(Failure::with_code(USAGE, 64)),
  }
}

fn motion(operation: &str) -> Outcome {
  effect("reduced-motion", operation)
}

fn effect(name: &str, operation: &str) -> Outcome {
  let arguments = [name.to_owned(), operation.to_owned()];
  Ok(ExitCode::from(
    argvus_config_core::effects::run(&arguments) as u8
  ))
}

fn monitors() -> Result<Vec<serde_json::Value>, Failure> {
  let result = Command::new("hyprctl")
    .args(["-j", "monitors"])
    .output()
    .map_err(Failure::new)?;
  if !result.status.success() {
    return Err(Failure::new(String::from_utf8_lossy(&result.stderr)));
  }
  serde_json::from_slice(&result.stdout).map_err(Failure::new)
}

fn scale() -> Outcome {
  for output in monitors()? {
    if let (Some(name), Some(scale)) = (output["name"].as_str(), output["scale"].as_f64()) {
      println!("{name} {scale}");
    }
  }
  Ok(ExitCode::SUCCESS)
}

fn set_scale(monitor: &str, value: &str) -> Outcome {
  let lang = Lang::detect();
  if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
    return Err(Failure::new(USAGE));
  }
  let requested = value
    .parse::<f64>()
    .ok()
    .filter(|scale| scale.is_finite())
    .ok_or_else(|| Failure::new(USAGE))?;
  if !monitors()?.iter().any(|output| output["name"] == monitor) {
    return Err(Failure::new(tr(lang, "control_center.error")));
  }

  let store = ConfigStore::from_environment().map_err(Failure::new)?;
  let pointer = format!(
    "/displays/monitors/{}/scale",
    monitor.replace('~', "~0").replace('/', "~1")
  );
  let previous = store.load().map_err(Failure::new)?.get(&pointer).cloned();
  let raw_input = RawInput::new()?;
  let result = (|| {
    monitor_state::set(&store, monitor, "scale", value).map_err(Failure::new)?;
    reload()?;
    if !monitors()?.iter().any(|output| {
      output["name"] == monitor
        && output["scale"]
          .as_f64()
          .is_some_and(|effective| (effective - requested).abs() < 0.001)
    }) {
      return Err(Failure::new(tr(lang, "control_center.error")));
    }
    confirm_scale(lang)
  })();
  if matches!(result, Ok(true)) {
    drop(raw_input);
    println!("{}", tr(lang, "control_center.applied"));
    return Ok(ExitCode::SUCCESS);
  }

  let mut changed = false;
  store
    .modify(|document| {
      if document.get(&pointer).and_then(serde_json::Value::as_f64) == Some(requested) {
        changed = true;
        return match previous {
          Some(previous) => document.set(&pointer, previous),
          None => document.unset(&pointer),
        };
      }
      Ok(())
    })
    .map_err(Failure::new)?;
  if changed {
    argvus_config_core::project::project(&store, false).map_err(Failure::new)?;
    reload()?;
  }
  drop(raw_input);
  result?;
  println!("{}", tr(lang, "control_center.reverted"));
  Ok(ExitCode::SUCCESS)
}

fn reload() -> Result<(), Failure> {
  let status = Command::new("hyprctl")
    .arg("reload")
    .stdout(std::process::Stdio::null())
    .status()
    .map_err(Failure::new)?;
  if status.success() {
    Ok(())
  } else {
    Err(Failure::new(status))
  }
}

struct RawInput;

impl RawInput {
  fn new() -> Result<Self, Failure> {
    terminal::enable_raw_mode().map_err(Failure::new)?;
    Ok(Self)
  }
}

impl Drop for RawInput {
  fn drop(&mut self) {
    let _ = terminal::disable_raw_mode();
  }
}

fn confirm_scale(lang: Lang) -> Result<bool, Failure> {
  let mut stdout = io::stdout().lock();
  write!(
    stdout,
    "{} (15 s)\r\nY  {}   Esc  {}\r\n",
    tr(lang, "control_center.keep_configuration_title"),
    tr(lang, "control_center.keep"),
    tr(lang, "control_center.revert")
  )
  .map_err(Failure::new)?;
  stdout.flush().map_err(Failure::new)?;
  drop(stdout);
  let deadline = Instant::now() + Duration::from_secs(15);
  while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
    if !event::poll(remaining).map_err(Failure::new)? {
      break;
    }
    if let Event::Key(key) = event::read().map_err(Failure::new)? {
      match key.code {
        KeyCode::Char('y' | 'Y') => return Ok(true),
        KeyCode::Esc | KeyCode::Enter | KeyCode::Char('n' | 'N') => return Ok(false),
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return Ok(false),
        _ => {}
      }
    }
  }
  Ok(false)
}
