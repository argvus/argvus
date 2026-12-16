//! Mouse handling of the frame for a command that does not request mouse
//! reporting. The frame keeps the mouse captured, as a terminal emulator
//! would: the wheel scrolls the frame's history or, in a full-screen
//! command, is sent as arrow keys, and a left-button drag selects text that
//! is copied to the clipboard when the button is released.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};
use std::io::{self, Write};
use std::process::{Command, Stdio};
use unicode_width::UnicodeWidthStr;

/// Lines of output the frame keeps above the live screen.
pub const HISTORY_LINES: usize = 10_000;

/// Lines one wheel step moves, as arrow keys or through the history.
const WHEEL_LINES: usize = 3;

/// What one wheel step does for a command without mouse reporting.
#[derive(Debug, PartialEq, Eq)]
pub enum Wheel {
  /// Bytes for the command: arrow keys, as a terminal sends them to a
  /// full-screen program.
  Input(Vec<u8>),
  /// The new history offset of the frame.
  History(usize),
}

/// One wheel step. A command on the alternate screen draws its own view and
/// gets arrow keys; on the main screen the frame scrolls its own history.
pub fn wheel(alternate_screen: bool, application_cursor: bool, history: usize, up: bool) -> Wheel {
  if alternate_screen {
    let key: &[u8] = match (application_cursor, up) {
      (true, true) => b"\x1bOA",
      (true, false) => b"\x1bOB",
      (false, true) => b"\x1b[A",
      (false, false) => b"\x1b[B",
    };
    return Wheel::Input(key.repeat(WHEEL_LINES));
  }
  Wheel::History(if up {
    history.saturating_add(WHEEL_LINES)
  } else {
    history.saturating_sub(WHEEL_LINES)
  })
}

/// Text selected with the mouse, as two screen cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
  anchor: Position,
  cursor: Position,
  /// The left button is still held.
  pub dragging: bool,
}

impl Selection {
  /// A selection started by a press at `at`.
  pub fn start(at: Position) -> Self {
    Self {
      anchor: at,
      cursor: at,
      dragging: true,
    }
  }

  /// Moves the free end of the selection to `to`, kept inside `area`.
  pub fn extend(&mut self, to: Position, area: Rect) {
    self.cursor = Position {
      x: to
        .x
        .clamp(area.left(), area.right().saturating_sub(1).max(area.left())),
      y: to
        .y
        .clamp(area.top(), area.bottom().saturating_sub(1).max(area.top())),
    };
  }

  /// A press released where it started selects nothing.
  pub fn is_empty(&self) -> bool {
    self.anchor == self.cursor
  }

  /// The two ends in reading order.
  fn ordered(&self) -> (Position, Position) {
    let key = |position: Position| (position.y, position.x);
    if key(self.anchor) <= key(self.cursor) {
      (self.anchor, self.cursor)
    } else {
      (self.cursor, self.anchor)
    }
  }
}

/// Shows `selection` reversed in `area` and returns its text: one line per
/// row, without the blanks that end a row.
pub fn highlight(buffer: &mut Buffer, area: Rect, selection: &Selection) -> String {
  if area.is_empty() {
    return String::new();
  }
  let (start, end) = selection.ordered();
  let (top, bottom) = (start.y.max(area.top()), end.y.min(area.bottom() - 1));
  let mut lines = Vec::new();
  for y in top..=bottom {
    let first = if y == start.y { start.x } else { area.left() };
    let last = if y == end.y { end.x } else { area.right() - 1 };
    let (first, last) = (first.max(area.left()), last.min(area.right() - 1));
    let mut line = String::new();
    let mut hidden = 0usize;
    for x in first..=last {
      let cell = &mut buffer[(x, y)];
      cell.set_style(Style::new().add_modifier(Modifier::REVERSED));
      // The cells after a wide character repeat no text.
      if hidden > 0 {
        hidden -= 1;
        continue;
      }
      let symbol = cell.symbol();
      line.push_str(symbol);
      hidden = symbol.width().saturating_sub(1);
    }
    lines.push(line.trim_end().to_owned());
  }
  lines.join("\n")
}

/// Copies `text` to the Wayland clipboard with `wl-copy`, a dependency of the
/// `argvus` package.
pub fn copy(text: &str) -> io::Result<()> {
  let mut process = Command::new("wl-copy")
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()?;
  if let Some(mut input) = process.stdin.take() {
    input.write_all(text.as_bytes())?;
  }
  if process.wait()?.success() {
    Ok(())
  } else {
    Err(io::Error::other("wl-copy failed"))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_wheel_scrolls_the_history_of_a_main_screen_command() {
    assert_eq!(wheel(false, false, 0, true), Wheel::History(3));
    assert_eq!(wheel(false, false, 5, false), Wheel::History(2));
    assert_eq!(wheel(false, false, 1, false), Wheel::History(0));
  }

  #[test]
  fn the_wheel_sends_arrow_keys_to_a_full_screen_command() {
    assert_eq!(
      wheel(true, false, 0, true),
      Wheel::Input(b"\x1b[A\x1b[A\x1b[A".to_vec())
    );
    assert_eq!(
      wheel(true, true, 0, false),
      Wheel::Input(b"\x1bOB\x1bOB\x1bOB".to_vec())
    );
  }

  #[test]
  fn a_drag_selects_text_in_reading_order_and_highlights_it() {
    let mut screen = Buffer::with_lines(["hello world ", "second line ", "third       "]);
    let area = screen.area;
    // Dragged backwards, from the end of "line" up to "world".
    let mut selection = Selection::start(Position::new(10, 1));
    selection.extend(Position::new(6, 0), area);
    assert_eq!(
      highlight(&mut screen, area, &selection),
      "world\nsecond line"
    );
    assert!(screen[(6, 0)].modifier.contains(Modifier::REVERSED));
    assert!(!screen[(5, 0)].modifier.contains(Modifier::REVERSED));
  }

  #[test]
  fn a_selection_stays_inside_the_content_area() {
    let mut screen = Buffer::with_lines(["header      ", "inside text ", "footer      "]);
    let area = Rect::new(0, 1, 12, 1);
    let mut selection = Selection::start(Position::new(0, 1));
    selection.extend(Position::new(40, 9), area);
    assert_eq!(highlight(&mut screen, area, &selection), "inside text");
    assert!(!screen[(0, 2)].modifier.contains(Modifier::REVERSED));
  }

  #[test]
  fn a_wide_character_is_copied_once_and_a_click_selects_nothing() {
    let mut screen = Buffer::with_lines(["日本 ok"]);
    let area = screen.area;
    let mut selection = Selection::start(Position::new(0, 0));
    assert!(selection.is_empty());
    selection.extend(Position::new(6, 0), area);
    assert_eq!(highlight(&mut screen, area, &selection), "日本 ok");
  }
}
