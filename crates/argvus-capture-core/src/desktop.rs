//! The desktop programs that receive a capture: clipboard, annotation,
//! notifications and the default applications.

use std::io::{self, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use argvus_projects_core::projects::{lua_string, shell_quote};

use crate::{CaptureError, Result, output, run};

/// The application name of the notifications. The Dunst rules match it.
pub const APP_NAME: &str = "ARGVUS Capture";

/// Copies an encoded PNG.
///
/// # Errors
///
/// Returns an error when `wl-copy` is missing or refuses the data.
pub fn copy_png(png: &[u8]) -> Result<()> {
  copy(&["--type", "image/png"], png)
}

/// Copies text.
///
/// # Errors
///
/// Returns an error when `wl-copy` is missing or refuses the data.
pub fn copy_text(text: &str) -> Result<()> {
  copy(&["--type", "text/plain;charset=utf-8"], text.as_bytes())
}

fn copy(arguments: &[&str], contents: &[u8]) -> Result<()> {
  let failure = |message: &dyn std::fmt::Display| CaptureError::tool("wl-copy", message);
  // wl-copy leaves a process behind that owns the selection. It must not keep
  // the output of this program open.
  let mut child = Command::new("wl-copy")
    .args(arguments)
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .map_err(|error| failure(&error))?;
  let written = child
    .stdin
    .take()
    .map_or(Ok(()), |mut input| input.write_all(contents));
  let status = child.wait().map_err(|error| failure(&error))?;
  written.map_err(|error| failure(&error))?;
  if status.success() {
    Ok(())
  } else {
    Err(failure(&status))
  }
}

/// Where the annotated version of `original` is saved. It is always a new file.
///
/// # Errors
///
/// Returns an error when no name is free.
pub fn annotated_path(original: &Path, suffix: &str) -> Result<PathBuf> {
  let directory = original
    .parent()
    .ok_or_else(|| CaptureError::Invalid("the image has no folder".into()))?;
  let stem = original
    .file_stem()
    .map(|stem| stem.to_string_lossy().into_owned())
    .unwrap_or_default();
  output::free_path(directory, &format!("{stem} - {suffix}"), "png")
}

/// The Satty command that annotates `original` and saves to `annotated`. `Enter`
/// copies and saves, so the result is never lost.
pub fn annotate_command(original: &Path, annotated: &Path) -> Command {
  let mut command = Command::new("satty");
  command
    .arg("--filename")
    .arg(original)
    .arg("--output-filename")
    .arg(annotated)
    .args(["--copy-command", "wl-copy"])
    .args(["--actions-on-enter", "save-to-clipboard"])
    .args(["--actions-on-enter", "save-to-file"]);
  command
}

/// Opens a file or folder in its default application.
///
/// # Errors
///
/// Returns the error of `xdg-open`.
pub fn open(path: &Path) -> Result<()> {
  spawn_detached(Command::new("xdg-open").arg(path))
    .map_err(|error| CaptureError::tool("xdg-open", error))
}

/// Like [`open`], for a floating window that stays open: Hyprland draws tiled
/// windows below the floating ones, so the application floats as well.
///
/// # Errors
///
/// Returns the error of [`open`], which is used when Hyprland does not answer.
pub fn open_in_front(path: &Path) -> Result<()> {
  let Some(name) = path.to_str() else {
    return open(path);
  };
  let command = format!("xdg-open {}", shell_quote(name));
  let dispatch = format!(
    "hl.dsp.exec_cmd({}, {{ float = true, center = true }})",
    lua_string(&command)
  );
  // hyprctl also succeeds for a refused dispatch, which it only prints.
  let started = run(
    "hyprctl",
    Command::new("hyprctl").args(["dispatch", &dispatch]),
  )
  .is_ok_and(|output| output.stdout.trim_ascii() == b"ok");
  if started { Ok(()) } else { open(path) }
}

/// Starts a program that outlives this one, without its output. It gets a
/// session of its own: a terminal that closes ends every program of its session.
///
/// # Errors
///
/// Returns the I/O error of starting the program.
pub fn spawn_detached(command: &mut Command) -> io::Result<()> {
  command
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
  // SAFETY: setsid is async-signal-safe and runs in the child before exec.
  unsafe {
    command.pre_exec(|| {
      if libc::setsid() < 0 {
        return Err(io::Error::last_os_error());
      }
      Ok(())
    });
  }
  let mut child = command.spawn()?;
  // Collects the exit status, so no zombie stays while this program runs.
  thread::spawn(move || child.wait());
  Ok(())
}

/// Moves a file to the trash. It is never deleted for good.
///
/// # Errors
///
/// Returns the error of `gio trash`, for example on a file system without trash.
pub fn move_to_trash(path: &Path) -> Result<()> {
  run("gio", Command::new("gio").args(["trash", "--"]).arg(path)).map(|_| ())
}

/// A desktop notification.
pub struct Notification<'a> {
  /// An icon name or the path of a picture.
  pub icon: &'a Path,
  pub title: &'a str,
  pub body: &'a str,
  /// Identifiers and labels. With actions, [`Notification::show`] waits until
  /// the notification closes.
  pub actions: &'a [(&'a str, &'a str)],
}

impl Notification<'_> {
  /// Shows it and returns the identifier of the chosen action. A capture does
  /// not depend on it, so a failure only means that nothing was chosen.
  pub fn show(&self) -> Option<String> {
    let mut command = Command::new("notify-send");
    command.args(["-a", APP_NAME, "-i"]).arg(self.icon);
    for (identifier, label) in self.actions {
      command.arg("-A").arg(format!("{identifier}={label}"));
    }
    // The body accepts markup, and a file name may contain its characters.
    command.arg("--").arg(self.title).arg(escape(self.body));
    let output = run("notify-send", &mut command).ok()?;
    let chosen = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (!chosen.is_empty()).then_some(chosen)
  }
}

fn escape(text: &str) -> String {
  text
    .replace('&', "&amp;")
    .replace('<', "&lt;")
    .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn annotations_never_replace_the_original_or_each_other() {
    let directory = tempfile::tempdir().unwrap();
    let original = directory.path().join("Screenshot 1.png");
    std::fs::write(&original, b"original").unwrap();
    let first = annotated_path(&original, "annotated").unwrap();
    assert_eq!(first, directory.path().join("Screenshot 1 - annotated.png"));
    std::fs::write(&first, b"annotated").unwrap();
    let second = annotated_path(&original, "annotated").unwrap();
    assert_eq!(
      second,
      directory.path().join("Screenshot 1 - annotated (2).png")
    );
  }

  #[test]
  fn a_detached_program_leaves_the_session_of_the_terminal() {
    let directory = tempfile::tempdir().unwrap();
    let report = directory.path().join("report");
    // Written under another name first, so a half-written file is never read.
    let script = r#"cut -d ' ' -f 1,6 "/proc/$$/stat" > "$0.part" && mv "$0.part" "$0""#;
    spawn_detached(Command::new("sh").args(["-c", script]).arg(&report)).unwrap();
    let ids = (0..500)
      .find_map(|_| {
        thread::sleep(std::time::Duration::from_millis(10));
        std::fs::read_to_string(&report).ok()
      })
      .expect("the program ran");
    let (process, session) = ids.trim().split_once(' ').unwrap();
    assert_eq!(process, session);
  }

  #[test]
  fn notification_bodies_are_plain_text() {
    assert_eq!(escape("<b>&"), "&lt;b&gt;&amp;");
  }
}
