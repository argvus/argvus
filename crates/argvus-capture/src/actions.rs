//! What happens to an image after it is captured, and the notifications.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use argvus_capture_core::desktop::{self, Notification};
use argvus_capture_core::output::{self, Kind};
use argvus_capture_core::settings::Settings;
use argvus_capture_core::{CaptureError, Result, qr, shot};
use image::RgbImage;

use crate::keys::Action;
use crate::text::tr;

const IMAGE_ICON: &str = "image-x-generic";
const ERROR_ICON: &str = "dialog-error";

/// Carries out `action` on a captured image.
///
/// # Errors
///
/// Returns the first error. When a file cannot be saved the image is still in
/// the clipboard, and the message says so.
pub fn deliver(image: &RgbImage, action: Action, settings: &Settings) -> Result<()> {
  match action {
    Action::Copy => {
      desktop::copy_png(&shot::encode_png(image)?)?;
      notify(IMAGE_ICON, tr("notice.image_copied"), "");
      Ok(())
    }
    Action::Save => {
      let path = save_and_copy(image, settings)?;
      start_notification("--notify-image", &path);
      Ok(())
    }
    Action::Annotate => annotate(&save_and_copy(image, settings)?),
    Action::Pin => pin(&save_and_copy(image, settings)?),
    Action::Qr => read_qr(image),
    Action::Text => read_text(image, None, false),
  }
}

fn save_and_copy(image: &RgbImage, settings: &Settings) -> Result<PathBuf> {
  let png = shot::encode_png(image)?;
  let copied = desktop::copy_png(&png);
  let stem = output::stem(Kind::Image, chrono::Local::now());
  let saved = output::directory(Kind::Image, settings)
    .and_then(|directory| output::save_new(&directory, &stem, "png", &png));
  match saved {
    Ok(path) => {
      // The file is safe, so a clipboard failure is only worth a message.
      if let Err(error) = copied {
        eprintln!("argvus capture: {error}");
      }
      Ok(path)
    }
    Err(error) if copied.is_ok() => Err(CaptureError::Invalid(format!(
      "{error}\n{}",
      tr("error.only_copied")
    ))),
    Err(error) => Err(error),
  }
}

/// Opens an image in the annotation editor. The original is never changed.
///
/// # Errors
///
/// Returns an error when the editor cannot be started.
pub fn annotate(original: &Path) -> Result<()> {
  let annotated = desktop::annotated_path(original, tr("filename.annotated"))?;
  spawn_detached(
    &mut desktop::annotate_command(original, &annotated),
    "satty",
  )
}

/// Keeps an image above the windows.
///
/// # Errors
///
/// Returns an error when this program cannot be started again.
pub fn pin(path: &Path) -> Result<()> {
  spawn_detached(own_command()?.arg("--pin").arg(path), "argvus capture")
}

/// Starts a new capture that waits for the history to close first.
///
/// # Errors
///
/// Returns an error when this program cannot be started again.
pub fn capture_after_history() -> Result<()> {
  spawn_detached(own_command()?.arg("--after-history"), "argvus capture")
}

/// Recognizes the text of an image and shows it, or prints it.
///
/// # Errors
///
/// Returns an error when the recognition does not finish.
pub fn read_text(image: &RgbImage, language: Option<&str>, to_stdout: bool) -> Result<()> {
  let mut arguments = vec!["ocr", "--stdin"];
  if let Some(language) = language {
    arguments.extend(["--lang", language]);
  }
  if to_stdout {
    arguments.push("--stdout");
  }
  send_to_argvus(&arguments, &shot::encode_png(image)?)
}

fn read_qr(image: &RgbImage) -> Result<()> {
  let contents = qr::read(image);
  if contents.is_empty() {
    notify(IMAGE_ICON, tr("notice.no_qr"), "");
    return Ok(());
  }
  // Shown as text and never opened: a code can hold any address.
  send_to_argvus(
    &["ocr", "--show-text", tr("qr.title")],
    contents.join("\n").as_bytes(),
  )
}

fn send_to_argvus(arguments: &[&str], input: &[u8]) -> Result<()> {
  let failure = |message: String| CaptureError::Invalid(format!("argvus ocr: {message}"));
  let mut child = Command::new("argvus")
    .args(arguments)
    .stdin(Stdio::piped())
    .spawn()
    .map_err(|error| failure(error.to_string()))?;
  if let Some(mut stdin) = child.stdin.take() {
    // A command that already failed closes its input; its status tells why.
    let _ = stdin.write_all(input);
  }
  let status = child.wait()?;
  if status.success() {
    Ok(())
  } else {
    Err(failure(status.to_string()))
  }
}

/// This program, to be started again for something that outlives the capture.
///
/// # Errors
///
/// Returns the I/O error of finding the executable.
pub fn own_command() -> Result<Command> {
  Ok(Command::new(std::env::current_exe()?))
}

fn spawn_detached(command: &mut Command, name: &str) -> Result<()> {
  desktop::spawn_detached(command)
    .map_err(|error| CaptureError::Invalid(format!("{name}: {error}")))
}

/// Announces a file from another process, which waits for the chosen action.
pub fn start_notification(kind: &str, path: &Path) {
  let started = own_command()
    .and_then(|mut command| spawn_detached(command.arg(kind).arg(path), "argvus capture"));
  if let Err(error) = started {
    eprintln!("{error}");
  }
}

/// Shows the notification of a saved file and runs the action the user picks.
///
/// # Errors
///
/// Returns the error of the action.
pub fn notify_saved(path: &Path, is_video: bool) -> Result<()> {
  let name = path
    .file_name()
    .map(|name| name.to_string_lossy().into_owned())
    .unwrap_or_default();
  let mut choices = vec![
    ("open", tr("notice.open")),
    ("folder", tr("notice.open_folder")),
  ];
  if !is_video {
    choices.push(("annotate", tr("action.annotate")));
  }
  let chosen = Notification {
    icon: if is_video {
      Path::new("media-record")
    } else {
      path
    },
    title: if is_video {
      crate::text::recording("saved")
    } else {
      tr("notice.image_saved")
    },
    body: &name,
    actions: &choices,
  }
  .show();
  match chosen.as_deref() {
    Some("open") => desktop::open(path),
    Some("folder") => desktop::open(path.parent().unwrap_or(path)),
    Some("annotate") => annotate(path),
    _ => Ok(()),
  }
}

pub fn notify(icon: &str, title: &str, body: &str) {
  Notification {
    icon: Path::new(icon),
    title,
    body,
    actions: &[],
  }
  .show();
}

/// Reports a failure. A keyboard shortcut has no terminal to print to.
pub fn report(error: &CaptureError) {
  eprintln!("argvus capture: {error}");
  notify(ERROR_ICON, tr("error.title"), &error.to_string());
}
