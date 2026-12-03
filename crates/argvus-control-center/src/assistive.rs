//! Accessibility and text tools in the standard Control Center navigation.

use std::{
  process::{Command, Stdio},
  sync::mpsc::{self, Receiver},
};

use argvus_control_center_core::sanitize::terminal_text;
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::page::{list, shell};
use crossterm::event::KeyCode;
use ratatui::{Frame, layout::Rect};

#[derive(Clone, Copy)]
pub(crate) enum Page {
  Accessibility,
  AssistiveTools,
  Reader,
  Speech,
  Ocr,
}

impl Page {
  fn title(self) -> &'static str {
    match self {
      Self::Accessibility => "control_center.accessibility",
      Self::AssistiveTools => "control_center.assistive_tools",
      Self::Reader => "control_center.assistive_reader",
      Self::Speech => "control_center.assistive_speech",
      Self::Ocr => "OCR",
    }
  }

  fn card(self) -> &'static str {
    match self {
      Self::Accessibility => "control_center.card_desktop_input",
      _ => "control_center.card_tools",
    }
  }

  fn breadcrumb(self, lang: Lang) -> String {
    let title = if matches!(self, Self::Ocr) {
      self.title()
    } else {
      tr(lang, self.title())
    };
    if matches!(self, Self::Reader | Self::Speech | Self::Ocr) {
      format!(
        "{} > {} > {title}",
        tr(lang, self.card()),
        tr(lang, Self::AssistiveTools.title())
      )
    } else {
      format!("{} > {title}", tr(lang, self.card()))
    }
  }

  fn rows(self) -> &'static [Row] {
    const ACCESSIBILITY: &[Row] = &[
      #[cfg(feature = "displays")]
      Row::link("control_center.scale", "displays/scale"),
      #[cfg(feature = "fonts")]
      Row::link("control_center.terminal_font", "fonts/terminal"),
      Row::toggle(
        "control_center.high_contrast",
        &["accessibility", "contrast"],
      ),
      Row::toggle(
        "control_center.reduced_motion",
        &["accessibility", "motion"],
      ),
      Row::link("control_center.keyboard_shortcuts", "settings/keybindings"),
    ];
    const TOOLS: &[Row] = &[
      Row {
        label: "control_center.assistive_reader",
        action: Action::Section(Page::Reader),
      },
      Row {
        label: "control_center.assistive_speech",
        action: Action::Section(Page::Speech),
      },
      Row {
        label: "OCR",
        action: Action::Section(Page::Ocr),
      },
    ];
    const READER: &[Row] = &[
      Row::run(
        "control_center.assistive_reader",
        &["screen-reader", "toggle"],
      ),
      Row::launch(
        "control_center.assistive_reader_settings",
        &["screen-reader", "settings"],
      ),
      Row::run(
        "control_center.assistive_reader_language",
        &["screen-reader", "language"],
      ),
      Row::run("Orca · AT-SPI", &["accessibility", "reader"]),
      Row::run("control_center.status_b853ab", &["screen-reader", "status"]),
    ];
    const OCR: &[Row] = &[
      Row::launch("OCR · Super+Ctrl+Print", &["ocr"]),
      Row::run("OCR · eng", &["ocr", "language", "eng"]),
      Row::run("OCR · por", &["ocr", "language", "por"]),
      Row::run("control_center.language", &["ocr", "languages"]),
    ];
    const SPEECH: &[Row] = &[
      Row::run("control_center.assistive_speech", &["dictation", "toggle"]),
      Row::run("control_center.cancel", &["dictation", "cancel"]),
      Row::run("Whisper · auto", &["dictation", "language", "auto"]),
      Row::run("Whisper · en", &["dictation", "language", "en"]),
      Row::run("Whisper · pt", &["dictation", "language", "pt"]),
      Row::run("control_center.status_b853ab", &["dictation", "status"]),
    ];
    match self {
      Self::Accessibility => ACCESSIBILITY,
      Self::AssistiveTools => TOOLS,
      Self::Reader => READER,
      Self::Speech => SPEECH,
      Self::Ocr => OCR,
    }
  }
}

#[derive(Clone, Copy)]
enum Action {
  Section(Page),
  Link(&'static str),
  Run(&'static [&'static str]),
  Toggle(&'static [&'static str]),
  Launch(&'static [&'static str]),
}

struct Row {
  label: &'static str,
  action: Action,
}

impl Row {
  const fn link(label: &'static str, route: &'static str) -> Self {
    Self {
      label,
      action: Action::Link(route),
    }
  }

  const fn run(label: &'static str, args: &'static [&'static str]) -> Self {
    Self {
      label,
      action: Action::Run(args),
    }
  }

  const fn toggle(label: &'static str, args: &'static [&'static str]) -> Self {
    Self {
      label,
      action: Action::Toggle(args),
    }
  }

  const fn launch(label: &'static str, args: &'static [&'static str]) -> Self {
    Self {
      label,
      action: Action::Launch(args),
    }
  }
}

#[derive(Default)]
pub(crate) struct Menu {
  selected: usize,
  section: Option<Page>,
  pending: Option<Receiver<Result<String, String>>>,
  status: String,
}

impl Menu {
  pub(crate) fn reset(&mut self) {
    self.selected = 0;
    self.section = None;
    self.status.clear();
  }

  pub(crate) fn back_section(&mut self) -> bool {
    if self.section.is_none() {
      return false;
    }
    self.reset();
    true
  }

  fn current_page(&self, page: Page) -> Page {
    if matches!(page, Page::AssistiveTools) {
      self.section.unwrap_or(page)
    } else {
      page
    }
  }

  pub(crate) fn poll(&mut self, lang: Lang) -> bool {
    let Some(pending) = &self.pending else {
      return false;
    };
    let result = match pending.try_recv() {
      Ok(result) => result,
      Err(mpsc::TryRecvError::Empty) => return false,
      Err(error) => Err(error.to_string()),
    };
    self.pending = None;
    self.status = match result {
      Ok(text) if text.is_empty() => tr(lang, "control_center.ready").to_string(),
      Ok(text) => terminal_text(&text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" "),
      Err(error) => format!(
        "{} {}",
        tr(lang, "control_center.error"),
        terminal_text(&error).trim()
      ),
    };
    true
  }

  pub(crate) fn handle(&mut self, page: Page, key: KeyCode) -> Option<&'static str> {
    let rows = self.current_page(page).rows();
    match key {
      KeyCode::Up | KeyCode::BackTab | KeyCode::Char('k') => {
        self.selected = self.selected.saturating_sub(1)
      }
      KeyCode::Down | KeyCode::Tab | KeyCode::Char('j') => {
        self.selected = (self.selected + 1).min(rows.len() - 1)
      }
      KeyCode::Enter | KeyCode::Right | KeyCode::Char(' ') if self.pending.is_none() => {
        let action = rows[self.selected].action;
        if let Action::Section(section) = action {
          self.section = Some(section);
          self.selected = 0;
          self.status.clear();
          let args: Option<&'static [&'static str]> = match section {
            Page::Reader => Some(&["screen-reader", "status"]),
            Page::Speech => Some(&["dictation", "status"]),
            _ => None,
          };
          if let Some(args) = args {
            let (sender, receiver) = mpsc::channel();
            self.pending = Some(receiver);
            std::thread::spawn(move || {
              let _ = sender.send(output(args));
            });
          }
          return None;
        }
        if let Action::Link(route) = action {
          return Some(route);
        }
        let (sender, receiver) = mpsc::channel();
        self.pending = Some(receiver);
        std::thread::spawn(move || {
          let _ = sender.send(run(action));
        });
      }
      _ => {}
    }
    None
  }

  pub(crate) fn draw(&self, page: Page, frame: &mut Frame, lang: Lang, theme: &Theme, area: Rect) {
    let page = self.current_page(page);
    let breadcrumb = page.breadcrumb(lang);
    let hint = if self.status.is_empty() {
      tr(lang, "control_center.navigate_enter_open_esc_back_help")
    } else {
      &self.status
    };
    let body = shell(frame, area, theme, lang, &breadcrumb, hint);
    let rows = page
      .rows()
      .iter()
      .map(|row| {
        let label = if row.label.starts_with("control_center.") {
          tr(lang, row.label)
        } else {
          row.label
        };
        format!("  {label}")
      })
      .collect::<Vec<_>>();
    list(frame, body, theme, &rows, self.selected);
  }
}

fn run(action: Action) -> Result<String, String> {
  match action {
    Action::Run(args) => output(args),
    Action::Toggle(args) => {
      let value = output(args)?;
      let next = if value.trim() == "on" { "off" } else { "on" };
      let mut command = args.to_vec();
      command.push(next);
      output(&command)
    }
    Action::Launch(args) => {
      let mut child = Command::new("argvus")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
      if args == ["accessibility", "reader", "start"] {
        std::thread::spawn(move || {
          let _ = child.wait();
        });
        return Ok(String::new());
      }
      let status = child.wait().map_err(|error| error.to_string())?;
      if status.success() {
        Ok(String::new())
      } else {
        Err(status.to_string())
      }
    }
    Action::Section(_) | Action::Link(_) => Ok(String::new()),
  }
}

fn output(args: &[&str]) -> Result<String, String> {
  let output = Command::new("argvus")
    .args(args)
    .output()
    .map_err(|error| error.to_string())?;
  if output.status.success() {
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
  } else {
    let error = String::from_utf8_lossy(&output.stderr);
    if error.trim().is_empty() {
      Err(output.status.to_string())
    } else {
      Err(error.into_owned())
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn home_search_and_cli_share_the_same_page() {
    use crate::{
      app::{InitialRoute, search_catalog::build_search_registry},
      cli,
      home::HomeDestination,
    };

    let lang = Lang::for_locale("en-US");
    let registry = build_search_registry(lang);
    for (page, route, initial, destination, breadcrumb) in [
      (
        Page::Accessibility,
        "accessibility",
        InitialRoute::Accessibility,
        HomeDestination::Accessibility,
        "Desktop & Input > Accessibility",
      ),
      (
        Page::AssistiveTools,
        "assistive-tools",
        InitialRoute::AssistiveTools,
        HomeDestination::AssistiveTools,
        "Tools & Diagnostics > Assistive Tools",
      ),
    ] {
      assert_eq!(page.breadcrumb(lang), breadcrumb);
      if route == "assistive-tools" && !argvus_config_core::keybindings::assistive_tools_available()
      {
        assert!(cli::parse(&[route.to_owned()]).is_err());
        continue;
      }
      assert_eq!(cli::parse(&[route.to_owned()]).unwrap(), Some(initial));
      assert!(
        registry
          .entries()
          .iter()
          .any(|entry| entry.id == route && entry.route == route)
      );
      assert!(!destination.glyph().is_empty());
    }
  }
}
