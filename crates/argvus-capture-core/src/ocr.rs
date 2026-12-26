//! Text recognition with Tesseract, from a picture in memory.

use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;

use crate::{CaptureError, Result, run};

const PROGRAM: &str = "tesseract";

/// The installed language models.
///
/// # Errors
///
/// Returns an error when Tesseract is missing or fails.
pub fn languages() -> Result<Vec<String>> {
  let output = run(PROGRAM, Command::new(PROGRAM).arg("--list-langs"))?;
  Ok(
    String::from_utf8_lossy(&output.stdout)
      .lines()
      // The first line is a heading. `osd` detects orientation, not a language.
      .skip(1)
      .filter(|code| *code != "osd" && !code.is_empty())
      .map(str::to_owned)
      .collect(),
  )
}

/// The model to use: the saved one, or the best match for the locale. A saved
/// model that is not installed yields `None` instead of a silent replacement.
pub fn effective_language<'a>(
  installed: &'a [String],
  saved: Option<&str>,
  locale: &str,
) -> Option<&'a str> {
  let find = |code: &str| {
    installed
      .iter()
      .find(|model| *model == code)
      .map(String::as_str)
  };
  match saved {
    Some(code) => find(code),
    None => locale
      .starts_with("pt")
      .then(|| find("por"))
      .flatten()
      .or_else(|| find("eng"))
      .or_else(|| installed.iter().map(String::as_str).min()),
  }
}

/// The text of an encoded picture (PNG or PPM). The picture goes through a pipe
/// and is never written to disk.
///
/// # Errors
///
/// Returns an error when Tesseract is missing, fails or prints invalid text.
pub fn recognize(picture: Vec<u8>, language: &str) -> Result<String> {
  let failure = |message: &dyn std::fmt::Display| CaptureError::tool(PROGRAM, message);
  let mut child = Command::new(PROGRAM)
    .args(["stdin", "stdout", "-l", language, "quiet"])
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .map_err(|error| failure(&error))?;
  let input = child.stdin.take();
  // Written from another thread: a full pipe on either side would block both.
  let writer = thread::spawn(move || {
    if let Some(mut input) = input {
      // Tesseract closes the pipe when it fails; its own message is reported.
      let _ = input.write_all(&picture);
    }
  });
  let output = child.wait_with_output().map_err(|error| failure(&error));
  let _ = writer.join();
  let output = output?;
  if !output.status.success() {
    return Err(failure(&String::from_utf8_lossy(&output.stderr).trim()));
  }
  String::from_utf8(output.stdout).map_err(|error| failure(&error))
}

#[cfg(test)]
mod tests {
  use super::effective_language;

  #[test]
  fn resolves_installed_defaults_and_keeps_explicit_preferences() {
    let models = ["por", "fra", "eng"].map(str::to_owned);
    assert_eq!(effective_language(&models, None, "pt-BR"), Some("por"));
    assert_eq!(effective_language(&models, None, "de-DE"), Some("eng"));
    assert_eq!(effective_language(&models[..2], None, "en-US"), Some("fra"));
    assert_eq!(
      effective_language(&models, Some("fra"), "pt-BR"),
      Some("fra")
    );
    assert_eq!(effective_language(&models, Some("deu"), "pt-BR"), None);
    assert_eq!(effective_language(&[], None, "en-US"), None);
  }
}
