//! Session accessibility preferences shared by application renderers.

use std::{env, fs, path::PathBuf};

pub fn effects_path() -> Option<PathBuf> {
  let nonempty = |name| {
    env::var_os(name)
      .filter(|value| !value.is_empty())
      .map(PathBuf::from)
  };
  let config = nonempty("ARGVUS_CONFIG_HOME")
    .or_else(|| nonempty("XDG_CONFIG_HOME"))
    .or_else(|| nonempty("HOME").map(|home| home.join(".config")))?;
  config
    .is_absolute()
    .then(|| config.join("argvus/config/effects.json"))
}

pub fn high_contrast() -> bool {
  effects_path().is_some_and(|path| read_high_contrast(&path))
}

fn read_high_contrast(path: &std::path::Path) -> bool {
  fs::read(path).is_ok_and(|contents| parse_high_contrast(&contents))
}

fn parse_high_contrast(contents: &[u8]) -> bool {
  serde_json::from_slice::<serde_json::Value>(contents)
    .is_ok_and(|effects| effects["high_contrast"] == true)
}

#[cfg(test)]
mod tests {
  use super::parse_high_contrast;

  #[test]
  fn only_the_boolean_true_enables_high_contrast() {
    assert!(parse_high_contrast(br#"{"high_contrast":true}"#));
    for contents in [
      "{}",
      "null",
      "{",
      r#"{"high_contrast":false}"#,
      r#"{"high_contrast":"true"}"#,
    ] {
      assert!(!parse_high_contrast(contents.as_bytes()));
    }
  }
  #[test]
  fn reads_each_atomic_replacement() {
    let directory = tempfile::tempdir().unwrap();
    let effects = directory.path().join("effects.json");
    let pending = directory.path().join("effects.pending");
    assert!(!super::read_high_contrast(&effects));
    for enabled in [true, false, true] {
      std::fs::write(&pending, format!(r#"{{"high_contrast":{enabled}}}"#)).unwrap();
      std::fs::rename(&pending, &effects).unwrap();
      assert_eq!(super::read_high_contrast(&effects), enabled);
    }
  }
}
