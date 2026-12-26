//! The history in the terminal.

use std::io;
use std::time::{Duration, Instant};

use argvus_capture_core::output::Kind;
use argvus_theme::{LiveTheme, Theme};
use argvus_tui::confirm::{ConfirmDialog, ConfirmOutcome, ConfirmState, draw_confirm};
use argvus_tui::picker;
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::Frame;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::{History, Operation, hints, operation_for};
use crate::text::tr;

const POLL: Duration = Duration::from_millis(250);
/// How often new captures are looked for.
const RELOAD: Duration = Duration::from_secs(2);
const PAGE: isize = 10;

pub(super) fn run() -> io::Result<()> {
  install_panic_hook();
  let mut history = History::load().map_err(io::Error::other)?;
  let mut terminal = TerminalGuard::new()?;
  let mut theme = LiveTheme::default();
  let mut confirmation: Option<ConfirmState> = None;
  let mut reloaded = Instant::now();
  loop {
    theme.refresh();
    terminal
      .terminal_mut()
      .draw(|frame| draw(frame, &theme, &history, confirmation.as_ref()))?;
    if !event::poll(POLL)? {
      // Never under an open confirmation: it is about the selected file.
      if confirmation.is_none() && reloaded.elapsed() >= RELOAD {
        history.reload();
        reloaded = Instant::now();
      }
      continue;
    }
    let Event::Key(key) = event::read()? else {
      continue;
    };
    if key.kind == KeyEventKind::Release {
      continue;
    }
    if let Some(state) = &mut confirmation {
      match state.handle(key.code) {
        ConfirmOutcome::Confirmed => {
          confirmation = None;
          history.trash();
        }
        ConfirmOutcome::Cancelled => confirmation = None,
        ConfirmOutcome::Pending => {}
      }
      continue;
    }
    let closes = match key.code {
      KeyCode::Esc => true,
      KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => true,
      KeyCode::Up => step(&mut history, -1),
      KeyCode::Down => step(&mut history, 1),
      KeyCode::PageUp => step(&mut history, -PAGE),
      KeyCode::PageDown => step(&mut history, PAGE),
      KeyCode::Home => step(&mut history, isize::MIN),
      KeyCode::End => step(&mut history, isize::MAX),
      KeyCode::Enter => history.run(Operation::Open),
      KeyCode::Delete if history.current().is_some() => {
        confirmation = Some(ConfirmState::new());
        false
      }
      KeyCode::Char(character) => {
        operation_for(character).is_some_and(|operation| history.run(operation))
      }
      _ => false,
    };
    if closes {
      return Ok(());
    }
  }
}

/// Moves the selection, which never closes the window.
fn step(history: &mut History, distance: isize) -> bool {
  history.select(distance);
  false
}

fn draw(frame: &mut Frame, theme: &Theme, history: &History, confirmation: Option<&ConfirmState>) {
  let Some(layout) = picker::layout(
    frame,
    theme,
    tr("history.title"),
    1,
    tr("history.too_small"),
  ) else {
    return;
  };
  let status = if history.entries.is_empty() {
    tr("history.empty")
  } else {
    &history.status
  };
  frame.render_widget(
    Paragraph::new(status).style(Style::new().fg(theme.foreground)),
    layout.controls,
  );
  let rows = history.entries.iter().map(|entry| {
    let mark = match entry.kind {
      Kind::Image => "\u{f03e}  ",
      Kind::Video => "\u{f03d}  ",
    };
    Line::from(vec![
      Span::styled(mark, picker::accent(theme)),
      Span::raw(printable(&entry.name())),
    ])
  });
  let counter = if history.entries.is_empty() {
    String::new()
  } else {
    format!(" {} / {} ", history.selected + 1, history.entries.len())
  };
  let selected = history.current().map(|_| history.selected);
  picker::results_titled(frame, layout.results, theme, rows, selected, counter);
  let details = history.current().map_or_else(Vec::new, |entry| {
    let folder = entry
      .path
      .parent()
      .map(|folder| folder.to_string_lossy().into_owned())
      .unwrap_or_default();
    [
      printable(&entry.name()),
      entry.date(),
      entry.readable_size(),
      printable(&folder),
    ]
    .map(Line::from)
    .to_vec()
  });
  picker::preview(frame, layout.preview, theme, details);
  picker::footer(frame, layout.footer, theme, &hints(history.current()));
  if let Some(state) = confirmation {
    draw_confirm(
      frame,
      frame.area(),
      theme,
      ConfirmDialog {
        title: tr("history.trash"),
        message: tr("history.confirm_trash"),
        confirm: tr("history.trash"),
        cancel: tr("cancel"),
        danger: true,
        deadline: None,
      },
      state,
    );
  }
}

/// A file name can hold control characters, which must not reach the terminal.
fn printable(text: &str) -> String {
  text
    .chars()
    .map(|character| {
      if character.is_control() {
        '\u{fffd}'
      } else {
        character
      }
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;
  use argvus_capture_core::history::Entry;
  use argvus_capture_core::settings::Settings;
  use ratatui::{Terminal, backend::TestBackend};
  use std::time::SystemTime;

  fn screen(width: u16, height: u16, entries: Vec<Entry>, confirms: bool) -> String {
    let history = History {
      settings: Settings::default(),
      entries,
      selected: 0,
      status: String::new(),
    };
    let theme = Theme::load_for_theme_name("argvus-dark");
    let state = confirms.then(ConfirmState::new);
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
      .draw(|frame| draw(frame, &theme, &history, state.as_ref()))
      .unwrap();
    terminal
      .backend()
      .buffer()
      .content()
      .iter()
      .map(|cell| cell.symbol())
      .collect()
  }

  fn image() -> Entry {
    Entry {
      path: "/tmp/captures/Shot\u{1b}[31m.png".into(),
      kind: Kind::Image,
      modified: SystemTime::UNIX_EPOCH,
      size: 2048,
    }
  }

  #[test]
  fn shows_the_entry_its_details_and_no_escape_sequences() {
    for (width, height) in [(100, 24), (60, 16)] {
      let text = screen(width, height, vec![image()], false);
      assert!(text.contains("Shot\u{fffd}[31m.png"), "{width}x{height}");
      assert!(text.contains("1 / 1"));
      assert!(!text.contains('\u{1b}'));
    }
    assert!(screen(100, 24, vec![image()], false).contains("2.0 KiB"));
  }

  #[test]
  fn an_empty_history_and_the_confirmation_are_explained() {
    assert!(screen(100, 24, vec![], false).contains(tr("history.empty")));
    assert!(screen(100, 24, vec![image()], true).contains(tr("cancel")));
  }
}
