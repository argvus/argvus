//! The preferences of ARGVUS Capture.
//!
//! They are stored under `/extensions/capture`. A section of its own would make
//! applications built with an older `argvus-config` refuse the whole
//! configuration, because they reject sections they do not know.

use std::path::PathBuf;

use argvus_config_core::{ConfigDocument, ConfigStore};
use serde_json::Value;

/// The configuration object that holds every preference.
pub const POINTER: &str = "/extensions/capture";

/// The delays offered before a capture, in seconds.
pub const DELAYS: [u64; 4] = [0, 3, 5, 10];
/// The frame rates offered for recordings.
pub const FRAME_RATES: [u64; 2] = [30, 60];

/// What `Enter` does with a region.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RegionAction {
  /// Save, copy and open the annotation.
  #[default]
  Annotate,
  /// Save and copy.
  Save,
  /// Copy without a file.
  Copy,
  /// Wait for one of the action keys.
  Ask,
}

impl RegionAction {
  pub const ALL: [Self; 4] = [Self::Annotate, Self::Save, Self::Copy, Self::Ask];

  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Annotate => "annotate",
      Self::Save => "save",
      Self::Copy => "copy",
      Self::Ask => "ask",
    }
  }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VideoFormat {
  #[default]
  Mkv,
  Mp4,
}

impl VideoFormat {
  pub const ALL: [Self; 2] = [Self::Mkv, Self::Mp4];

  /// The stored value, which is also the file extension.
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Mkv => "mkv",
      Self::Mp4 => "mp4",
    }
  }
}

/// When the microphone is recorded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Microphone {
  /// When it exists and is not muted.
  #[default]
  Auto,
  On,
  Off,
}

impl Microphone {
  pub const ALL: [Self; 3] = [Self::Auto, Self::On, Self::Off];

  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Auto => "auto",
      Self::On => "on",
      Self::Off => "off",
    }
  }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
  /// The folder for images, or `None` for the translated folder in Pictures.
  pub image_directory: Option<PathBuf>,
  /// The folder for recordings, or `None` for the translated folder in Videos.
  pub video_directory: Option<PathBuf>,
  pub region_action: RegionAction,
  /// Whether images include the pointer. Recordings always do.
  pub show_cursor: bool,
  pub delay: u64,
  pub video_fps: u64,
  pub video_format: VideoFormat,
  pub system_audio: bool,
  pub microphone: Microphone,
}

impl Default for Settings {
  fn default() -> Self {
    Self {
      image_directory: None,
      video_directory: None,
      region_action: RegionAction::default(),
      show_cursor: false,
      delay: 0,
      video_fps: 60,
      video_format: VideoFormat::default(),
      system_audio: true,
      microphone: Microphone::default(),
    }
  }
}

impl Settings {
  /// The stored preferences. A configuration that cannot be read must not stop a
  /// capture, so the defaults are used.
  pub fn load() -> Self {
    ConfigStore::from_environment()
      .and_then(|store| store.load_effective())
      .map(|document| Self::from_document(&document))
      .unwrap_or_default()
  }

  /// Reads the preferences. A missing or invalid value falls back to its default.
  pub fn from_document(document: &ConfigDocument) -> Self {
    let defaults = Self::default();
    let value = |key: &str| document.get(&format!("{POINTER}/{key}"));
    let flag = |key: &str, default| value(key).and_then(Value::as_bool).unwrap_or(default);
    let number = |key: &str, allowed: &[u64], default| {
      value(key)
        .and_then(Value::as_u64)
        .filter(|number| allowed.contains(number))
        .unwrap_or(default)
    };
    Self {
      image_directory: value("image_directory").and_then(directory),
      video_directory: value("video_directory").and_then(directory),
      region_action: choice(
        value("region_action"),
        &RegionAction::ALL,
        RegionAction::as_str,
      ),
      show_cursor: flag("show_cursor", defaults.show_cursor),
      delay: number("delay", &DELAYS, defaults.delay),
      video_fps: number("video_fps", &FRAME_RATES, defaults.video_fps),
      video_format: choice(
        value("video_format"),
        &VideoFormat::ALL,
        VideoFormat::as_str,
      ),
      system_audio: flag("system_audio", defaults.system_audio),
      microphone: choice(value("microphone"), &Microphone::ALL, Microphone::as_str),
    }
  }
}

/// The option whose stored name is `value`, or the default one.
fn choice<T: Copy + Default>(
  value: Option<&Value>,
  options: &[T],
  name: fn(T) -> &'static str,
) -> T {
  let stored = value.and_then(Value::as_str);
  options
    .iter()
    .copied()
    .find(|option| Some(name(*option)) == stored)
    .unwrap_or_default()
}

/// A folder preference. `~/` is the home of the user; a relative path has no
/// defined base, so it is ignored.
fn directory(value: &Value) -> Option<PathBuf> {
  let text = value.as_str()?.trim();
  let path = match text.strip_prefix("~/") {
    Some(relative) => PathBuf::from(crate::env_nonempty("HOME")?).join(relative),
    None => PathBuf::from(text),
  };
  path.is_absolute().then_some(path)
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  fn settings(capture: Value) -> Settings {
    let mut document = ConfigDocument::default();
    document.set(POINTER, capture).expect("valid extension");
    Settings::from_document(&document)
  }

  #[test]
  fn an_empty_configuration_uses_the_defaults() {
    assert_eq!(
      Settings::from_document(&ConfigDocument::default()),
      Settings::default()
    );
  }

  #[test]
  fn reads_every_preference() {
    let stored = settings(json!({
      "image_directory": "/tmp/images", "video_directory": "/tmp/videos",
      "region_action": "copy", "show_cursor": true, "delay": 5, "video_fps": 30,
      "video_format": "mp4", "system_audio": false, "microphone": "off",
    }));
    assert_eq!(
      stored,
      Settings {
        image_directory: Some("/tmp/images".into()),
        video_directory: Some("/tmp/videos".into()),
        region_action: RegionAction::Copy,
        show_cursor: true,
        delay: 5,
        video_fps: 30,
        video_format: VideoFormat::Mp4,
        system_audio: false,
        microphone: Microphone::Off,
      }
    );
  }

  #[test]
  fn invalid_values_fall_back_one_by_one() {
    let stored = settings(json!({
      "image_directory": "relative", "region_action": "upload", "delay": 7,
      "video_fps": "60", "microphone": true, "video_format": "mp4",
    }));
    assert_eq!(
      stored,
      Settings {
        video_format: VideoFormat::Mp4,
        ..Settings::default()
      }
    );
  }
}
