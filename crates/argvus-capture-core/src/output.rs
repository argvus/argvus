//! Folders, file names and safe writing of the captures.

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use argvus_i18n::Lang;
use chrono::{DateTime, Local};

use crate::settings::Settings;
use crate::{CaptureError, Result, env_nonempty, run};

/// How many names are tried when files with the same name already exist.
const MAX_NAME_ATTEMPTS: u32 = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
  Image,
  Video,
}

impl Kind {
  /// The XDG user directory, its usual name, and the translation keys of the
  /// folder and of the file name.
  const fn names(self) -> (&'static str, &'static str, &'static str, &'static str) {
    match self {
      Self::Image => (
        "PICTURES",
        "Pictures",
        "screenshot.folder.images",
        "screenshot.filename.image",
      ),
      Self::Video => (
        "VIDEOS",
        "Videos",
        "screenshot.folder.videos",
        "screenshot.filename.video",
      ),
    }
  }
}

/// The folder where captures of `kind` are saved. It is not created here.
///
/// # Errors
///
/// Returns an error when the home of the user is unknown.
pub fn directory(kind: Kind, settings: &Settings) -> Result<PathBuf> {
  let chosen = match kind {
    Kind::Image => &settings.image_directory,
    Kind::Video => &settings.video_directory,
  };
  if let Some(directory) = chosen {
    return Ok(directory.clone());
  }
  let (user_directory, usual_name, folder_key, _) = kind.names();
  Ok(user_dir(user_directory, usual_name)?.join(label(folder_key)))
}

/// The file name of a capture taken at `moment`, without the extension.
pub fn stem(kind: Kind, moment: DateTime<Local>) -> String {
  let (_, _, _, name_key) = kind.names();
  format!("{} {}", label(name_key), moment.format("%Y-%m-%d_%H-%M-%S"))
}

/// Writes `contents` to a new file named `<stem>.<extension>` in `directory`,
/// creating the folder when needed. Nothing is ever replaced: a name in use gets
/// a number. The file appears only when it is complete.
///
/// # Errors
///
/// Returns the I/O error of the folder or of the file.
pub fn save_new(directory: &Path, stem: &str, extension: &str, contents: &[u8]) -> Result<PathBuf> {
  fs::create_dir_all(directory)?;
  let mut file = tempfile::Builder::new()
    .prefix(".argvus-capture-")
    // Reduced by the umask of the user, like any file they create.
    .permissions(fs::Permissions::from_mode(0o666))
    .tempfile_in(directory)?;
  file.write_all(contents)?;
  file.as_file().sync_all()?;
  for candidate in candidates(directory, stem, extension) {
    match file.persist_noclobber(&candidate) {
      Ok(_) => return Ok(candidate),
      Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => file = error.file,
      Err(error) => return Err(error.error.into()),
    }
  }
  Err(no_free_name(directory))
}

/// A path named `<stem>.<extension>` that does not exist, for the programs that
/// write their own file. The folder is created.
///
/// # Errors
///
/// Returns the I/O error of the folder.
pub fn free_path(directory: &Path, stem: &str, extension: &str) -> Result<PathBuf> {
  fs::create_dir_all(directory)?;
  candidates(directory, stem, extension)
    .find(|candidate| candidate.symlink_metadata().is_err())
    .ok_or_else(|| no_free_name(directory))
}

fn candidates(directory: &Path, stem: &str, extension: &str) -> impl Iterator<Item = PathBuf> {
  (1..=MAX_NAME_ATTEMPTS).map(move |attempt| {
    directory.join(if attempt == 1 {
      format!("{stem}.{extension}")
    } else {
      format!("{stem} ({attempt}).{extension}")
    })
  })
}

fn no_free_name(directory: &Path) -> CaptureError {
  CaptureError::Invalid(format!("no free file name in {}", directory.display()))
}

/// A folder of `xdg-user-dirs`, or `~/<usual_name>` without that program.
fn user_dir(name: &str, usual_name: &str) -> Result<PathBuf> {
  let configured = run("xdg-user-dir", Command::new("xdg-user-dir").arg(name))
    .ok()
    .and_then(|output| String::from_utf8(output.stdout).ok())
    .map(|path| PathBuf::from(path.trim()))
    .filter(|path| path.is_absolute());
  if let Some(directory) = configured {
    return Ok(directory);
  }
  env_nonempty("HOME")
    .map(|home| PathBuf::from(home).join(usual_name))
    .ok_or_else(|| CaptureError::Invalid("HOME is not set".into()))
}

/// The names shared with the previous capture script, so new files go to the
/// folders the user already has.
fn label(key: &str) -> String {
  // A translation becomes one path component.
  Lang::for_domain(&argvus_i18n::user_locale(), "hyprland")
    .tr(key)
    .trim()
    .replace('/', "-")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn two_captures_with_the_same_name_make_two_files() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path().join("new folder");
    let first = save_new(&folder, "Screenshot", "png", b"first").unwrap();
    let second = save_new(&folder, "Screenshot", "png", b"second").unwrap();
    assert_eq!(first, folder.join("Screenshot.png"));
    assert_eq!(second, folder.join("Screenshot (2).png"));
    assert_eq!(fs::read(first).unwrap(), b"first");
    assert_eq!(fs::read(second).unwrap(), b"second");
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
    assert_eq!(
      free_path(&folder, "Screenshot", "png").unwrap(),
      folder.join("Screenshot (3).png")
    );
  }

  #[test]
  fn a_folder_that_cannot_be_written_is_an_error_without_leftovers() {
    let directory = tempfile::tempdir().unwrap();
    let blocked = directory.path().join("file");
    fs::write(&blocked, b"").unwrap();
    assert!(save_new(&blocked, "Screenshot", "png", b"x").is_err());
  }

  #[test]
  fn a_chosen_folder_wins_over_the_translated_one() {
    let settings = Settings {
      image_directory: Some("/tmp/chosen".into()),
      ..Settings::default()
    };
    assert_eq!(
      directory(Kind::Image, &settings).unwrap(),
      PathBuf::from("/tmp/chosen")
    );
  }
}
