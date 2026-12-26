//! The captures already saved in the image and video folders.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::Result;
use crate::output::{self, Kind};
use crate::settings::Settings;

const IMAGE_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
const VIDEO_EXTENSIONS: [&str; 3] = ["mkv", "mp4", "webm"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
  pub path: PathBuf,
  pub kind: Kind,
  pub modified: SystemTime,
  pub size: u64,
}

impl Entry {
  pub fn name(&self) -> String {
    self
      .path
      .file_name()
      .map(|name| name.to_string_lossy().into_owned())
      .unwrap_or_default()
  }

  /// When it was saved, in the local time zone.
  pub fn date(&self) -> String {
    chrono::DateTime::<chrono::Local>::from(self.modified)
      .format("%Y-%m-%d %H:%M")
      .to_string()
  }

  pub fn readable_size(&self) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut size = self.size as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit + 1 < UNITS.len() {
      size /= 1024.0;
      unit += 1;
    }
    if unit == 0 {
      format!("{size:.0} {}", UNITS[unit])
    } else {
      format!("{size:.1} {}", UNITS[unit])
    }
  }
}

/// The saved captures, the newest first. A folder that does not exist yet has
/// none.
///
/// # Errors
///
/// Returns an error when the folders cannot be determined.
pub fn list(settings: &Settings) -> Result<Vec<Entry>> {
  let images = output::directory(Kind::Image, settings)?;
  let videos = output::directory(Kind::Video, settings)?;
  let mut entries = read_folder(&images);
  if videos != images {
    entries.extend(read_folder(&videos));
  }
  entries.sort_by(|first, second| {
    second
      .modified
      .cmp(&first.modified)
      .then_with(|| second.path.cmp(&first.path))
  });
  Ok(entries)
}

fn read_folder(directory: &Path) -> Vec<Entry> {
  fs::read_dir(directory)
    .into_iter()
    .flatten()
    .filter_map(|entry| {
      let entry = entry.ok()?;
      let path = entry.path();
      let kind = kind_of(&path)?;
      let metadata = fs::metadata(&path).ok().filter(fs::Metadata::is_file)?;
      Some(Entry {
        path,
        kind,
        modified: metadata.modified().ok()?,
        size: metadata.len(),
      })
    })
    .collect()
}

fn kind_of(path: &Path) -> Option<Kind> {
  // Hidden files include the temporary ones of a capture being written.
  if path.file_name()?.to_str()?.starts_with('.') {
    return None;
  }
  let extension = path.extension()?.to_str()?.to_ascii_lowercase();
  if IMAGE_EXTENSIONS.contains(&extension.as_str()) {
    Some(Kind::Image)
  } else if VIDEO_EXTENSIONS.contains(&extension.as_str()) {
    Some(Kind::Video)
  } else {
    None
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::time::Duration;

  #[test]
  fn lists_images_and_videos_newest_first() {
    let directory = tempfile::tempdir().unwrap();
    let images = directory.path().join("images");
    let videos = directory.path().join("videos");
    fs::create_dir_all(images.join("folder.png")).unwrap();
    fs::create_dir(&videos).unwrap();
    for (age, path) in [
      (30, images.join("old.PNG")),
      (20, videos.join("clip.mkv")),
      (10, images.join("new.png")),
      (5, images.join("notes.txt")),
      (1, images.join(".argvus-capture-x.png")),
    ] {
      let file = fs::File::create(path).unwrap();
      file
        .set_modified(SystemTime::now() - Duration::from_secs(age))
        .unwrap();
    }
    let settings = Settings {
      image_directory: Some(images),
      video_directory: Some(videos),
      ..Settings::default()
    };
    let entries = list(&settings).unwrap();
    let names: Vec<_> = entries.iter().map(Entry::name).collect();
    assert_eq!(names, ["new.png", "clip.mkv", "old.PNG"]);
    assert_eq!(entries[1].kind, Kind::Video);
  }

  #[test]
  fn missing_folders_are_an_empty_history() {
    let settings = Settings {
      image_directory: Some("/nonexistent/images".into()),
      video_directory: Some("/nonexistent/videos".into()),
      ..Settings::default()
    };
    assert!(list(&settings).unwrap().is_empty());
  }

  #[test]
  fn sizes_are_readable() {
    let entry = |size| Entry {
      path: PathBuf::new(),
      kind: Kind::Image,
      modified: SystemTime::UNIX_EPOCH,
      size,
    };
    assert_eq!(entry(900).readable_size(), "900 B");
    assert_eq!(entry(1536).readable_size(), "1.5 KiB");
    assert_eq!(entry(5 * 1024 * 1024).readable_size(), "5.0 MiB");
  }
}
