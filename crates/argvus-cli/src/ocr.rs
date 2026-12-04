//! Local screen text recognition. The captured image is piped to Tesseract.

use std::{
  ffi::OsString,
  io::{self, Write},
  process::{Command, ExitCode, Stdio},
};

use argvus_config_core::ConfigStore;
use argvus_i18n::Lang;

use crate::exec::{Failure, Outcome};

const LANGUAGE: &str = "/extensions/ocr_language";

const USAGE: &str = "argvus ocr [--region GEOMETRY | --active-window] [--lang LANGUAGE] [--stdout] | argvus ocr languages [--json] | argvus ocr language LANGUAGE";

pub(crate) fn run(arguments: &[OsString]) -> Outcome {
  if let [flag, path] = arguments
    && flag == "--result-tui"
  {
    let text = std::fs::read_to_string(path).map_err(Failure::new)?;
    return crate::dictation_result::tui(
      &text,
      Lang::for_domain(&argvus_i18n::user_locale(), "ocr"),
    );
  }
  let arguments = arguments
    .iter()
    .map(|argument| argument.to_str().ok_or_else(|| Failure::new(USAGE)))
    .collect::<Result<Vec<_>, _>>()?;
  match arguments.as_slice() {
    ["--help" | "-h"] => {
      println!("{USAGE}");
      return Ok(ExitCode::SUCCESS);
    }
    ["languages", "--json"] => {
      let installed = languages()?;
      let saved = saved_language()?;
      let effective = effective_language(&installed, saved.as_deref(), &argvus_i18n::user_locale());
      println!(
        "{}",
        serde_json::json!({"installed": installed, "saved": saved, "effective": effective})
      );
      return Ok(ExitCode::SUCCESS);
    }
    ["languages"] => {
      for language in languages()? {
        println!("{language}");
      }
      return Ok(ExitCode::SUCCESS);
    }
    ["language", language] => {
      require_language(&languages()?, language)?;
      ConfigStore::from_environment()
        .and_then(|store| store.update(LANGUAGE, serde_json::json!(language)))
        .map_err(Failure::new)?;
      return Ok(ExitCode::SUCCESS);
    }
    _ => {}
  }

  let locale = argvus_i18n::user_locale();
  let installed = languages()?;
  let saved_language = saved_language()?;
  let mut language = None;
  let mut geometry = None;
  let mut active_window = false;
  let mut stdout = false;
  let mut options = arguments.into_iter();
  while let Some(option) = options.next() {
    match option {
      "--lang" if language.is_none() => {
        language = Some(options.next().ok_or_else(|| Failure::new(USAGE))?)
      }
      "--region" if geometry.is_none() && !active_window => {
        geometry = Some(
          options
            .next()
            .ok_or_else(|| Failure::new(USAGE))?
            .to_owned(),
        )
      }
      "--active-window" if geometry.is_none() && !active_window => active_window = true,
      "--stdout" if !stdout => stdout = true,
      _ => return Err(Failure::new(USAGE)),
    }
  }
  let language = language
    .or_else(|| effective_language(&installed, saved_language.as_deref(), &locale))
    .ok_or_else(|| {
      Failure::new(saved_language.as_deref().map_or_else(
        || "No Tesseract language models installed".to_owned(),
        |code| format!("Tesseract language model unavailable: {code}"),
      ))
    })?;
  require_language(&installed, language)?;

  let geometry = match geometry {
    Some(geometry) => geometry,
    None if active_window => focused_window()?,
    None => {
      let output = Command::new("slurp")
        .output()
        .map_err(|error| command_error("slurp", error))?;
      if !output.status.success() {
        if output.stderr.is_empty() && output.status.code() == Some(1) {
          return Ok(ExitCode::SUCCESS);
        }
        return Err(command_error(
          "slurp",
          String::from_utf8_lossy(&output.stderr).trim(),
        ));
      }
      String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }
  };
  let geometry = parse_geometry(&geometry).ok_or_else(|| Failure::new(USAGE))?;
  let text = recognize(&geometry, language)?;
  if stdout {
    io::stdout()
      .write_all(text.as_bytes())
      .map_err(Failure::new)?;
  } else {
    show_result(&text)?;
  }
  Ok(ExitCode::SUCCESS)
}

fn saved_language() -> Result<Option<String>, Failure> {
  ConfigStore::from_environment()
    .and_then(|store| store.load_effective())
    .map(|document| {
      document
        .get(LANGUAGE)
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
    })
    .map_err(Failure::new)
}

fn effective_language<'a>(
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

fn command_error(program: &str, error: impl std::fmt::Display) -> Failure {
  Failure::new(format!("{program}: {error}"))
}

fn languages() -> Result<Vec<String>, Failure> {
  let output = Command::new("tesseract")
    .arg("--list-langs")
    .output()
    .map_err(|error| command_error("tesseract", error))?;
  if !output.status.success() {
    return Err(command_error(
      "tesseract",
      String::from_utf8_lossy(&output.stderr).trim(),
    ));
  }
  Ok(
    String::from_utf8_lossy(&output.stdout)
      .lines()
      .skip(1)
      .filter(|code| *code != "osd" && !code.is_empty())
      .map(str::to_owned)
      .collect(),
  )
}

fn require_language(installed: &[String], language: &str) -> Result<(), Failure> {
  if installed.iter().any(|code| code == language) {
    Ok(())
  } else {
    Err(Failure::new(format!("tesseract-data-{language}")))
  }
}

fn focused_window() -> Result<String, Failure> {
  let output = Command::new("hyprctl")
    .args(["-j", "activewindow"])
    .output()
    .map_err(|error| command_error("hyprctl", error))?;
  if !output.status.success() {
    return Err(command_error("hyprctl", output.status));
  }
  let window: serde_json::Value = serde_json::from_slice(&output.stdout).map_err(Failure::new)?;
  let coordinates = || {
    Some((
      window["at"][0].as_i64()?,
      window["at"][1].as_i64()?,
      window["size"][0].as_u64()?,
      window["size"][1].as_u64()?,
    ))
  };
  let (x, y, width, height) = coordinates().ok_or_else(|| Failure::new("hyprctl activewindow"))?;
  Ok(format!("{x},{y} {width}x{height}"))
}

fn parse_geometry(geometry: &str) -> Option<String> {
  let (position, size) = geometry.split_once(' ')?;
  let (x, y) = position.split_once(',')?;
  let (width, height) = size.split_once('x')?;
  let (x, y) = (x.parse::<i32>().ok()?, y.parse::<i32>().ok()?);
  let (width, height) = (width.parse::<i32>().ok()?, height.parse::<i32>().ok()?);
  if width <= 0 || height <= 0 {
    return None;
  }
  x.checked_add(width)?;
  y.checked_add(height)?;
  Some(format!("{x},{y} {width}x{height}"))
}

fn recognize(geometry: &str, language: &str) -> Result<String, Failure> {
  let mut capture = Command::new("grim")
    .args(["-g", geometry, "-"])
    .stdout(Stdio::piped())
    .spawn()
    .map_err(|error| command_error("grim", error))?;
  let Some(image) = capture.stdout.take() else {
    let _ = capture.kill();
    let _ = capture.wait();
    return Err(command_error("grim", "stdout"));
  };
  let result = Command::new("tesseract")
    .args(["stdin", "stdout", "-l", language, "quiet"])
    .stdin(image)
    .output();
  let status = capture
    .wait()
    .map_err(|error| command_error("grim", error))?;
  let result = result.map_err(|error| command_error("tesseract", error))?;
  if !status.success() {
    return Err(command_error("grim", status));
  }
  if !result.status.success() {
    return Err(command_error(
      "tesseract",
      String::from_utf8_lossy(&result.stderr).trim(),
    ));
  }
  String::from_utf8(result.stdout).map_err(Failure::new)
}

fn show_result(text: &str) -> Result<(), Failure> {
  let lang = Lang::for_domain(&argvus_i18n::user_locale(), "ocr");
  if crate::dispatch::prefers_terminal("ocr")? {
    let launch = || -> Result<bool, Failure> {
      let runtime = crate::exec::env_nonempty("XDG_RUNTIME_DIR")
        .ok_or_else(|| Failure::new("XDG_RUNTIME_DIR"))?;
      let mut file = tempfile::NamedTempFile::new_in(runtime).map_err(Failure::new)?;
      file.write_all(text.as_bytes()).map_err(Failure::new)?;
      let executable = std::env::current_exe().map_err(Failure::new)?;
      Command::new(&executable)
        .args([
          "tui-terminal",
          "--class",
          "argvus-ocr-tui",
          "--profile",
          "tui-app",
          "--title",
          "ARGVUS OCR",
          "--",
        ])
        .arg(&executable)
        .args(["ocr", "--result-tui"])
        .arg(file.path())
        .status()
        .map(|status| status.success())
        .map_err(Failure::new)
    };
    if launch().unwrap_or(false) {
      return Ok(());
    }
  }
  crate::dictation_result::show_gtk(text, lang, true)
}

#[cfg(test)]
mod tests {
  use super::parse_geometry;

  #[test]
  fn resolves_installed_defaults_and_keeps_explicit_preferences() {
    use super::effective_language;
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

  #[test]
  fn validates_regions_with_negative_monitor_offsets() {
    assert_eq!(
      parse_geometry("-1920,24 500x300").as_deref(),
      Some("-1920,24 500x300")
    );
    assert_eq!(parse_geometry("0,0 0x300"), None);
    assert_eq!(parse_geometry("2147483647,0 1x300"), None);
    assert_eq!(parse_geometry("0,0 500x300 extra"), None);
  }
}
