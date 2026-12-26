//! Local screen text recognition. ARGVUS Capture selects the region; this
//! command keeps the language preference, recognizes and shows the result.

use std::{
  ffi::OsString,
  io::{self, Read, Write},
  process::{Command, ExitCode},
};

use argvus_capture_core::{
  geometry::Rect,
  ocr::{effective_language, languages, recognize},
  shot::{self, Snapshot, Subject},
  targets::Targets,
};
use argvus_config_core::ConfigStore;
use argvus_i18n::Lang;

use crate::commands::PrivateCommand;
use crate::exec::{Failure, Outcome};

const LANGUAGE: &str = "/extensions/ocr_language";

const USAGE: &str = "argvus ocr [--region GEOMETRY | --active-window] [--lang LANGUAGE] [--stdout] | argvus ocr languages [--json] | argvus ocr language LANGUAGE";

/// Where the picture comes from.
#[derive(Debug, PartialEq, Eq)]
enum Source {
  /// Chosen by the user in ARGVUS Capture.
  Choose,
  Region(Rect),
  ActiveWindow,
  /// An encoded picture in the standard input, sent by ARGVUS Capture.
  Input,
}

#[derive(Debug, PartialEq, Eq)]
struct Options<'a> {
  source: Source,
  language: Option<&'a str>,
  stdout: bool,
}

pub(crate) fn run(arguments: &[OsString]) -> Outcome {
  if let [flag, path, title] = arguments
    && flag == "--result-tui"
  {
    let text = std::fs::read_to_string(path).map_err(Failure::new)?;
    return crate::dictation_result::tui(&text, &title.to_string_lossy(), lang());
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
      let installed = languages().map_err(Failure::new)?;
      let saved = saved_language()?;
      let effective = effective_language(&installed, saved.as_deref(), &argvus_i18n::user_locale());
      println!(
        "{}",
        serde_json::json!({"installed": installed, "saved": saved, "effective": effective})
      );
      return Ok(ExitCode::SUCCESS);
    }
    ["languages"] => {
      for language in languages().map_err(Failure::new)? {
        println!("{language}");
      }
      return Ok(ExitCode::SUCCESS);
    }
    ["language", language] => {
      require_language(&languages().map_err(Failure::new)?, language)?;
      ConfigStore::from_environment()
        .and_then(|store| store.update(LANGUAGE, serde_json::json!(language)))
        .map_err(Failure::new)?;
      return Ok(ExitCode::SUCCESS);
    }
    _ => {}
  }

  let options = parse(&arguments).ok_or_else(|| Failure::new(USAGE))?;
  let language = language_to_use(options.language)?;
  let picture = match options.source {
    Source::Choose => return choose_region(&options),
    Source::Input => {
      let mut picture = Vec::new();
      io::stdin()
        .read_to_end(&mut picture)
        .map_err(Failure::new)?;
      picture
    }
    Source::Region(region) => Targets::load()
      .and_then(|targets| Snapshot::take(&targets.monitors, false))
      .and_then(|snapshot| snapshot.region(region))
      .and_then(|image| shot::encode_png(&image))
      .map_err(Failure::new)?,
    Source::ActiveWindow => shot::capture(Subject::FocusedWindow, false)
      .and_then(|image| shot::encode_png(&image))
      .map_err(Failure::new)?,
  };
  let text = recognize(picture, &language).map_err(Failure::new)?;
  if options.stdout {
    io::stdout()
      .write_all(text.as_bytes())
      .map_err(Failure::new)?;
  } else {
    show_result(&text, argvus_i18n::tr(lang(), "window_title"))?;
  }
  Ok(ExitCode::SUCCESS)
}

/// `argvus ocr --show-text TITLE`: shows the text of the standard input.
pub(crate) fn show_text(arguments: &[OsString]) -> Outcome {
  let [title] = arguments else {
    return Err(Failure::new(USAGE));
  };
  let mut text = String::new();
  io::stdin()
    .read_to_string(&mut text)
    .map_err(Failure::new)?;
  show_result(&text, &title.to_string_lossy())?;
  Ok(ExitCode::SUCCESS)
}

fn lang() -> Lang {
  Lang::for_domain(&argvus_i18n::user_locale(), "ocr")
}

fn parse<'a>(arguments: &[&'a str]) -> Option<Options<'a>> {
  let mut source = None;
  let mut language = None;
  let mut stdout = false;
  let mut words = arguments.iter();
  while let Some(word) = words.next() {
    match *word {
      "--lang" if language.is_none() => language = Some(*words.next()?),
      "--region" if source.is_none() => source = Some(Source::Region(words.next()?.parse().ok()?)),
      "--active-window" if source.is_none() => source = Some(Source::ActiveWindow),
      "--stdin" if source.is_none() => source = Some(Source::Input),
      "--stdout" if !stdout => stdout = true,
      _ => return None,
    }
  }
  Some(Options {
    source: source.unwrap_or(Source::Choose),
    language,
    stdout,
  })
}

/// Opens the selection of ARGVUS Capture, which sends the picture back here.
fn choose_region(options: &Options) -> Outcome {
  let mut arguments = vec![OsString::from("text"), OsString::from("region")];
  if let Some(language) = options.language {
    arguments.extend(["--lang", language].map(OsString::from));
  }
  if options.stdout {
    arguments.push("--stdout".into());
  }
  crate::dispatch::exec_private(PrivateCommand::Capture, &arguments)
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

/// The language asked for, or the preferred one. It must be installed.
fn language_to_use(requested: Option<&str>) -> Result<String, Failure> {
  let installed = languages().map_err(Failure::new)?;
  if let Some(language) = requested {
    require_language(&installed, language)?;
    return Ok(language.to_owned());
  }
  let saved = saved_language()?;
  effective_language(&installed, saved.as_deref(), &argvus_i18n::user_locale())
    .map(str::to_owned)
    .ok_or_else(|| {
      Failure::new(saved.as_deref().map_or_else(
        || "No Tesseract language models installed".to_owned(),
        |code| format!("Tesseract language model unavailable: {code}"),
      ))
    })
}

fn require_language(installed: &[String], language: &str) -> Result<(), Failure> {
  if installed.iter().any(|code| code == language) {
    Ok(())
  } else {
    Err(Failure::new(format!("tesseract-data-{language}")))
  }
}

fn show_result(text: &str, title: &str) -> Result<(), Failure> {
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
        ])
        .arg(format!("ARGVUS {title}"))
        .arg("--")
        .arg(&executable)
        .args(["ocr", "--result-tui"])
        .arg(file.path())
        .arg(title)
        .status()
        .map(|status| status.success())
        .map_err(Failure::new)
    };
    if launch().unwrap_or(false) {
      return Ok(());
    }
  }
  crate::dictation_result::show_gtk(text, title, lang(), true)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn reads_one_source_with_its_options() {
    assert_eq!(
      parse(&[]),
      Some(Options {
        source: Source::Choose,
        language: None,
        stdout: false
      })
    );
    assert_eq!(
      parse(&["--stdout", "--region", "-1920,24 500x300", "--lang", "por"]),
      Some(Options {
        source: Source::Region(Rect::new(-1920, 24, 500, 300)),
        language: Some("por"),
        stdout: true
      })
    );
  }

  #[test]
  fn refuses_invalid_regions_and_repeated_options() {
    for arguments in [
      &["--region", "0,0 0x300"][..],
      &["--region", "2147483647,0 1x300"],
      &["--region", "0,0 500x300 extra"],
      &["--region"],
      &["--active-window", "--stdin"],
      &["--stdout", "--stdout"],
      &["--unknown"],
    ] {
      assert_eq!(parse(arguments), None, "{arguments:?}");
    }
  }
}
