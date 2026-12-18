//! Session controls and taskbar status for the optional assistive package.

use std::{
  ffi::OsString,
  process::{Command, ExitCode, Stdio},
  time::Duration,
};

use argvus_config_core::keybindings::assistive_tools_available;
use argvus_i18n::Lang;

use crate::exec::{Failure, Outcome};

/// Themed icon of the notifications about the assistive tools.
const ICON: &str = "preferences-desktop-accessibility";
const READER_UNIT: &str = "argvus-screen-reader.service";

pub(crate) fn require_package() -> Result<(), Failure> {
  if assistive_tools_available() {
    return Ok(());
  }
  let lang = lang();
  let message = lang.tr("package_required");
  let _ = Command::new("notify-send")
    .args(["-a", "ARGVUS", "-i", ICON, &message])
    .status();
  Err(Failure::new(message))
}

fn lang() -> Lang {
  Lang::for_domain(&argvus_i18n::user_locale(), "dictation")
}

pub(crate) fn notify_voice_unavailable() {
  let lang = lang();
  let message = lang.tr("reader_voice_unavailable");
  eprintln!("Orca: {message}");
  let _ = Command::new("notify-send")
    .args(["-a", "ARGVUS", "-i", ICON])
    .args([lang.tr("screen_reader"), message])
    .status();
}

fn reader_running() -> bool {
  Command::new("systemctl")
    .args(["--user", "is-active", "--quiet", READER_UNIT])
    .status()
    .is_ok_and(|status| status.success())
}

pub(crate) fn reader(args: &[OsString]) -> Outcome {
  if args == ["status", "--taskbar"] {
    return taskbar(true, if reader_running() { "on" } else { "off" });
  }
  require_package()?;
  let _guard = if matches!(args, [action] if matches!(action.to_str(), Some("start" | "stop" | "toggle" | "settings")))
  {
    let Some(guard) = crate::control_center::try_lock("argvus-screen-reader-action.lock")? else {
      return Ok(ExitCode::SUCCESS);
    };
    Some(guard)
  } else {
    None
  };
  match args {
    [action] if action == "language" => println!("{}", crate::reader_voice::locale()),
    [action] if action == "status" => println!("{}", if reader_running() { "on" } else { "off" }),
    [action] if action == "stop" || (action == "toggle" && reader_running()) => {
      let output = Command::new("systemctl")
        .args(["--user", "stop", READER_UNIT])
        .output()
        .map_err(Failure::new)?;
      // The transient unit is collected after Orca has stopped.
      if !output.status.success() && output.status.code() != Some(5) {
        return Err(Failure::new(String::from_utf8_lossy(&output.stderr).trim()));
      }
    }
    [action] if action == "start" || action == "toggle" || action == "settings" => {
      if !reader_running() {
        let bin = std::env::current_exe().map_err(Failure::new)?;
        let mut command = Command::new("systemd-run");
        command.args([
          "--user",
          "--quiet",
          "--collect",
          "--unit",
          READER_UNIT,
          "--property=PartOf=graphical-session.target argvus-session.target",
        ]);
        for key in [
          "ARGVUS_SYSTEM_CONFIG",
          "ARGVUS_CONFIG_HOME",
          "ARGVUS_I18N_DIR",
          "XDG_CONFIG_HOME",
          "WAYLAND_DISPLAY",
          "PATH",
        ] {
          if let Some(value) = std::env::var_os(key) {
            let mut assignment = OsString::from(format!("--setenv={key}="));
            assignment.push(value);
            command.arg(assignment);
          }
        }
        command.arg(bin).args(["screen-reader", "--worker"]);
        if action == "settings" {
          command.arg("--setup");
        }
        checked(&mut command)?;
      } else if action == "settings" {
        checked(Command::new("orca").arg("--setup"))?;
      }
    }
    [action, options @ ..]
      if action == "--worker" && (options.is_empty() || options == ["--setup"]) =>
    {
      let mut command = Command::new("orca");
      command.env("LANGUAGE", crate::reader_voice::locale().replace('-', "_"));
      if crate::reader_voice::configure() {
        command.args(["--profile", crate::reader_voice::PROFILE]);
      }
      let mut child = command
        .args(options)
        .stdin(Stdio::null())
        .spawn()
        .map_err(Failure::new)?;
      while assistive_tools_available() {
        if let Some(status) = child.try_wait().map_err(Failure::new)? {
          return Ok(ExitCode::from(status.code().unwrap_or(1) as u8));
        }
        std::thread::sleep(Duration::from_millis(500));
      }
      let _ = child.kill();
      child.wait().map_err(Failure::new)?;
    }
    _ => {
      return Err(Failure::with_code(
        "argvus screen-reader start|stop|toggle|status|settings|language",
        64,
      ));
    }
  }
  Ok(ExitCode::SUCCESS)
}

fn checked(command: &mut Command) -> Result<(), Failure> {
  let status = command.status().map_err(Failure::new)?;
  if status.success() {
    Ok(())
  } else {
    Err(Failure::new(status))
  }
}

pub(crate) fn taskbar(reader: bool, state: &str) -> Outcome {
  if !assistive_tools_available() {
    println!("{{}}");
    return Ok(ExitCode::SUCCESS);
  }
  let lang = lang();
  let (glyph, title, status) = if reader {
    (
      if state == "on" { "󰈈" } else { "󰈉" },
      lang.tr("screen_reader"),
      lang.tr(state),
    )
  } else {
    let key = match state {
      "starting" | "recording" | "transcribing" => state,
      "ready" => "ready",
      _ => "off",
    };
    (
      if state == "recording" { "󱅰" } else { "󰍥" },
      lang.tr("speech_recognition"),
      lang.tr(key),
    )
  };
  println!(
    "{}",
    serde_json::json!({"text":glyph,"tooltip":format!("{title} · {status}"),"class":state})
  );
  Ok(ExitCode::SUCCESS)
}
