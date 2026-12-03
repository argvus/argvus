//! Local screen text recognition. The captured image is piped to Tesseract.

use std::{
  ffi::OsString,
  io::{self, Write},
  process::{Command, ExitCode, Stdio},
};

use argvus_config_core::ConfigStore;
use argvus_i18n::Lang;
use gtk::prelude::*;

use crate::exec::{Failure, Outcome};

const LANGUAGE: &str = "/extensions/ocr_language";

const USAGE: &str = "argvus ocr [--region GEOMETRY | --active-window] [--lang LANGUAGE] [--stdout] | argvus ocr languages | argvus ocr language LANGUAGE";

pub(crate) fn run(arguments: &[OsString]) -> Outcome {
  let arguments = arguments
    .iter()
    .map(|argument| argument.to_str().ok_or_else(|| Failure::new(USAGE)))
    .collect::<Result<Vec<_>, _>>()?;
  match arguments.as_slice() {
    ["--help" | "-h"] => {
      println!("{USAGE}");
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
  let document = ConfigStore::from_environment()
    .and_then(|store| store.load_effective())
    .map_err(Failure::new)?;
  let saved_language = document.get(LANGUAGE).and_then(serde_json::Value::as_str);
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
  let default_language = if locale.starts_with("pt") && installed.iter().any(|code| code == "por") {
    "por"
  } else {
    "eng"
  };
  let language = language.or(saved_language).unwrap_or(default_language);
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
  show_result_with_title(text, "OCR")
}

pub(crate) fn show_result_with_title(text: &str, title: &str) -> Result<(), Failure> {
  gtk::init().map_err(Failure::new)?;
  let locale = argvus_i18n::user_locale();
  let lang = Lang::for_domain(&locale, "clipboard");
  let result = gtk::TextView::builder()
    .editable(false)
    .wrap_mode(gtk::WrapMode::WordChar)
    .build();
  result.buffer().set_text(text);
  let scroll = gtk::ScrolledWindow::builder()
    .child(&result)
    .vexpand(true)
    .build();
  let copy = gtk::Button::with_label(&lang.tr("copy"));
  copy.set_sensitive(!text.trim().is_empty());
  let close = gtk::Button::with_label(&lang.tr("close"));
  let controls = gtk::Box::new(gtk::Orientation::Horizontal, 8);
  controls.append(&copy);
  controls.append(&close);
  let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
  content.append(&scroll);
  content.append(&controls);
  let window = gtk::Window::builder()
    .title(title)
    .default_width(600)
    .default_height(340)
    .child(&content)
    .build();
  let buffer = result.buffer();
  copy.connect_clicked(move |button| {
    let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
    if let Err(error) = copy_text(&text) {
      eprintln!("{}", error.message());
      button.set_tooltip_text(Some(error.message()));
    }
  });
  let weak_window = window.downgrade();
  close.connect_clicked(move |_| {
    if let Some(window) = weak_window.upgrade() {
      window.close();
    }
  });
  let keyboard = gtk::EventControllerKey::new();
  let weak_window = window.downgrade();
  keyboard.connect_key_pressed(move |_, key, _, _| {
    if key == gtk::gdk::Key::Escape {
      if let Some(window) = weak_window.upgrade() {
        window.close();
      }
      gtk::glib::Propagation::Stop
    } else {
      gtk::glib::Propagation::Proceed
    }
  });
  window.add_controller(keyboard);
  let event_loop = gtk::glib::MainLoop::new(None, false);
  let running = event_loop.clone();
  window.connect_close_request(move |_| {
    running.quit();
    gtk::glib::Propagation::Proceed
  });
  window.present();
  result.grab_focus();
  event_loop.run();
  Ok(())
}

fn copy_text(text: &str) -> Result<(), Failure> {
  let mut clipboard = Command::new("wl-copy")
    .args(["--type", "text/plain;charset=utf-8"])
    .stdin(Stdio::piped())
    .spawn()
    .map_err(|error| command_error("wl-copy", error))?;
  let written = clipboard
    .stdin
    .take()
    .ok_or_else(|| command_error("wl-copy", "stdin"))
    .and_then(|mut input| input.write_all(text.as_bytes()).map_err(Failure::new));
  let status = clipboard
    .wait()
    .map_err(|error| command_error("wl-copy", error))?;
  written?;
  if !status.success() {
    return Err(command_error("wl-copy", status));
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::parse_geometry;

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
