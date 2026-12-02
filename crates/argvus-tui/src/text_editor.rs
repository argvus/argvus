//! Text field opened in a popup over a page: one line (an address, a name)
//! or several (a configuration file, a public key).
//!
//! Keys: the arrows, Home/End, Backspace and Delete edit; Enter saves a
//! single line or breaks a line; `Ctrl+S` saves; Esc cancels. Pasted text
//! (bracketed paste) is inserted at the cursor. A masked editor (a password,
//! a private key) draws one `•` per character and never shows its text in
//! `Debug`.

use argvus_theme::Theme;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
  Frame,
  layout::Rect,
  style::Style,
  text::{Line, Span},
  widgets::{Block, Clear, Paragraph},
};

/// Printable text, including the Ctrl+Alt encoding used by some AltGr terminals.
/// Ctrl-only and Alt-only shortcuts are not text. The terminal protocol cannot
/// distinguish an AltGr character from the same Ctrl+Alt character chord.
pub fn text_character(key: KeyEvent) -> Option<char> {
  let modifiers = key.modifiers.difference(KeyModifiers::SHIFT);
  match key.code {
    KeyCode::Char(character)
      if !character.is_control()
        && (modifiers.is_empty() || modifiers == (KeyModifiers::CONTROL | KeyModifiers::ALT)) =>
    {
      Some(character)
    }
    _ => None,
  }
}

/// Longest text accepted, in characters, as the largest privileged argument.
const MAX_CHARS: usize = 256 * 1024;

/// Result of a key press while the editor is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorOutcome {
  /// Still open; the text or the cursor may have changed.
  Pending,
  Saved(String),
  Cancelled,
}

/// Glyph drawn for each character of a masked editor.
const MASK: char = '•';

/// The text being edited and its cursor, counted in characters.
#[derive(Clone, PartialEq, Eq)]
pub struct TextEditor {
  title: String,
  value: Vec<char>,
  cursor: usize,
  multiline: bool,
  masked: bool,
}

impl std::fmt::Debug for TextEditor {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let value = if self.masked {
      format!("<{} masked characters>", self.value.len())
    } else {
      self.text()
    };
    formatter
      .debug_struct("TextEditor")
      .field("title", &self.title)
      .field("value", &value)
      .field("cursor", &self.cursor)
      .field("multiline", &self.multiline)
      .field("masked", &self.masked)
      .finish()
  }
}

impl TextEditor {
  /// An editor for one line, with the cursor after `value`.
  pub fn single_line(title: impl Into<String>, value: &str) -> Self {
    Self::new(title.into(), value, false)
  }

  /// An editor for several lines, with the cursor after `value`.
  pub fn multi_line(title: impl Into<String>, value: &str) -> Self {
    Self::new(title.into(), value, true)
  }

  fn new(title: String, value: &str, multiline: bool) -> Self {
    let value: Vec<char> = value.chars().collect();
    Self {
      title,
      cursor: value.len(),
      value,
      multiline,
      masked: false,
    }
  }

  /// Draws `•` instead of each character, for passwords and private keys.
  pub fn masked(mut self) -> Self {
    self.masked = true;
    self
  }

  pub fn is_masked(&self) -> bool {
    self.masked
  }

  pub fn is_multiline(&self) -> bool {
    self.multiline
  }

  /// The text typed so far.
  pub fn text(&self) -> String {
    self.value.iter().collect()
  }

  /// Renders an inline value with a marker at the edit position.
  pub fn inline_value(&self) -> String {
    let mut text = self.shown(&self.value[..self.cursor]);
    text.push('▏');
    text.push_str(&self.shown(&self.value[self.cursor..]));
    text
  }

  /// Handles one key press.
  pub fn handle(&mut self, key: KeyEvent) -> EditorOutcome {
    let control = key.modifiers.difference(KeyModifiers::SHIFT) == KeyModifiers::CONTROL;
    match key.code {
      KeyCode::Esc => return EditorOutcome::Cancelled,
      KeyCode::Char('s' | 'S') if control => return EditorOutcome::Saved(self.text()),
      KeyCode::Enter if !self.multiline => return EditorOutcome::Saved(self.text()),
      KeyCode::Enter => self.insert('\n'),
      KeyCode::Left => {
        self.cursor = crate::text::previous_grapheme_boundary(&self.value, self.cursor)
      }
      KeyCode::Right => self.cursor = crate::text::next_grapheme_boundary(&self.value, self.cursor),
      KeyCode::Home => self.cursor = self.line_start(self.cursor),
      KeyCode::End => self.cursor = self.line_end(self.cursor),
      KeyCode::Up => self.move_vertically(false),
      KeyCode::Down => self.move_vertically(true),
      KeyCode::Backspace if self.cursor > 0 => {
        let previous = crate::text::previous_grapheme_boundary(&self.value, self.cursor);
        self.value.drain(previous..self.cursor);
        self.cursor = previous;
      }
      KeyCode::Delete if self.cursor < self.value.len() => {
        let next = crate::text::next_grapheme_boundary(&self.value, self.cursor);
        self.value.drain(self.cursor..next);
      }
      KeyCode::Tab if self.multiline => self.insert('\t'),
      KeyCode::Char(character) if text_character(key).is_some() => self.insert(character),
      _ => {}
    }
    EditorOutcome::Pending
  }

  /// Inserts pasted `text` at the cursor. Carriage returns are dropped; a
  /// single-line editor also drops line breaks, so a copied address with a
  /// trailing newline still fits.
  pub fn paste(&mut self, text: &str) {
    for character in text.chars() {
      match character {
        '\r' => {}
        '\n' | '\t' if !self.multiline => {}
        _ => self.insert(character),
      }
    }
  }

  fn insert(&mut self, character: char) {
    let allowed = !character.is_control() || (self.multiline && matches!(character, '\n' | '\t'));
    if allowed && self.value.len() < MAX_CHARS {
      self.value.insert(self.cursor, character);
      self.cursor = crate::text::next_grapheme_boundary(&self.value, self.cursor);
    }
  }

  fn line_start(&self, position: usize) -> usize {
    self.value[..position]
      .iter()
      .rposition(|character| *character == '\n')
      .map_or(0, |index| index + 1)
  }

  fn line_end(&self, position: usize) -> usize {
    position
      + self.value[position..]
        .iter()
        .position(|character| *character == '\n')
        .unwrap_or(self.value.len() - position)
  }

  /// Moves to the line above or below, keeping the column when it fits.
  fn move_vertically(&mut self, down: bool) {
    let start = self.line_start(self.cursor);
    let column = Line::from(self.shown(&self.value[start..self.cursor])).width();
    if down {
      let end = self.line_end(self.cursor);
      if end < self.value.len() {
        let next = end + 1;
        self.cursor = self.position_at_column(next, self.line_end(next), column);
      }
    } else if start > 0 {
      let previous = self.line_start(start - 1);
      self.cursor = self.position_at_column(previous, start - 1, column);
    }
  }

  fn position_at_column(&self, start: usize, end: usize, column: usize) -> usize {
    let shown = Span::raw(self.shown(&self.value[start..end]));
    let mut position = start;
    let mut width = 0;
    for grapheme in shown.styled_graphemes(Style::default()) {
      // Ratatui omits controls such as tabs from unmasked spans. They still
      // occupy positions in the editable value, even though they use no cells.
      while !self.masked && position < end && self.value[position].is_control() {
        position += 1;
      }
      let next = width + crate::text::display_width(grapheme.symbol);
      if next > column {
        break;
      }
      width = next;
      position += grapheme.symbol.chars().count();
    }
    while !self.masked && position < end && self.value[position].is_control() {
      position += 1;
    }
    position
  }

  /// The characters as drawn: themselves, or one mask glyph each (line
  /// breaks kept, so the cursor lands on the same line).
  fn shown(&self, characters: &[char]) -> String {
    characters
      .iter()
      .map(|character| {
        if self.masked && *character != '\n' {
          MASK
        } else {
          *character
        }
      })
      .collect()
  }

  /// Draws the editor in a popup over `area`, with `hint` (the translated
  /// keys) on the bottom border, and places the terminal cursor.
  pub fn draw(&self, frame: &mut Frame, area: Rect, theme: &Theme, hint: &str) {
    let height = if self.multiline {
      area.height.saturating_sub(4)
    } else {
      3
    };
    let popup = crate::chrome::centered(area, area.width.saturating_sub(6), height);
    frame.render_widget(Clear, popup);
    let block = Block::bordered()
      .title(format!(" {} ", self.title))
      .title_bottom(Line::from(hint.to_owned()))
      .border_style(Style::new().fg(theme.border_active))
      .style(Style::new().fg(theme.foreground).bg(theme.background));
    let inner = block.inner(popup);
    frame.render_widget(block, popup);

    // Scroll so the cursor stays visible in both directions.
    let before = self.shown(&self.value[..self.cursor]);
    let line = before.matches('\n').count();
    let column = Line::from(before.rsplit('\n').next().unwrap_or_default()).width();
    let vertical = line.saturating_sub(usize::from(inner.height.saturating_sub(1)));
    let requested = column.saturating_sub(usize::from(inner.width.saturating_sub(1)));
    // Paragraph scrolls in cells but keeps an entire wide grapheme when the
    // offset lands inside it. Align to the next boundary on the cursor's line.
    let current_line = Span::raw(before.rsplit('\n').next().unwrap_or_default());
    let mut horizontal = 0;
    for grapheme in current_line.styled_graphemes(Style::default()) {
      if horizontal >= requested {
        break;
      }
      horizontal += crate::text::display_width(grapheme.symbol);
    }
    let scroll = (
      u16::try_from(vertical).unwrap_or(u16::MAX),
      u16::try_from(horizontal).unwrap_or(u16::MAX),
    );
    frame.render_widget(
      Paragraph::new(self.shown(&self.value)).scroll(scroll),
      inner,
    );
    let cursor_x = u16::try_from(column - horizontal).unwrap_or(u16::MAX);
    let cursor_y = u16::try_from(line - vertical).unwrap_or(u16::MAX);
    frame.set_cursor_position((
      inner.x.saturating_add(cursor_x),
      inner.y.saturating_add(cursor_y),
    ));
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn editing_moves_and_deletes_complete_graphemes() {
    let mut editor = TextEditor::single_line("Unicode", "日e\u{301}👩‍💻한");
    editor.handle(key(KeyCode::Left));
    editor.handle(key(KeyCode::Backspace));
    assert_eq!(editor.text(), "日e\u{301}한");
    editor.handle(key(KeyCode::Left));
    editor.handle(key(KeyCode::Delete));
    assert_eq!(editor.text(), "日한");
    editor.handle(key(KeyCode::Backspace));
    assert_eq!(editor.text(), "한");
  }
  use ratatui::{Terminal, backend::TestBackend};

  fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
  }

  fn type_text(editor: &mut TextEditor, text: &str) {
    for character in text.chars() {
      editor.handle(key(KeyCode::Char(character)));
    }
  }

  #[test]
  fn single_line_saves_with_enter_and_ignores_line_breaks() {
    let mut editor = TextEditor::single_line("URL", "https://");
    type_text(&mut editor, "a.org");
    editor.paste("/x.conf\r\n");
    assert_eq!(
      editor.handle(key(KeyCode::Enter)),
      EditorOutcome::Saved("https://a.org/x.conf".into())
    );
    assert_eq!(editor.handle(key(KeyCode::Esc)), EditorOutcome::Cancelled);
  }

  #[test]
  fn multi_line_breaks_lines_with_enter_and_saves_with_ctrl_s() {
    let mut editor = TextEditor::multi_line("Configuration", "");
    type_text(&mut editor, "[x]");
    assert_eq!(editor.handle(key(KeyCode::Enter)), EditorOutcome::Pending);
    editor.paste("Server = https://a\r\n");
    assert_eq!(
      editor.handle(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)),
      EditorOutcome::Saved("[x]\nServer = https://a\n".into())
    );
  }

  #[test]
  fn arrows_move_between_lines_and_keep_the_column() {
    let mut editor = TextEditor::multi_line("Key", "abcd\nef\nghij");
    editor.handle(key(KeyCode::Up));
    assert_eq!(editor.cursor, 7, "end of the shorter line above");
    editor.handle(key(KeyCode::Up));
    assert_eq!(editor.cursor, 2);
    editor.handle(key(KeyCode::Home));
    assert_eq!(editor.cursor, 0);
    editor.handle(key(KeyCode::End));
    editor.handle(key(KeyCode::Down));
    editor.handle(key(KeyCode::Down));
    assert_eq!(editor.cursor, 10, "column 2, kept from the short line");
    editor.handle(key(KeyCode::Backspace));
    editor.handle(key(KeyCode::Left));
    editor.handle(key(KeyCode::Delete));
    assert_eq!(editor.text(), "abcd\nef\nij");
  }

  #[test]
  fn masked_editor_hides_the_text_on_screen_and_in_debug() {
    let mut editor = TextEditor::single_line("Password", "").masked();
    type_text(&mut editor, "hunter2");
    assert!(!format!("{editor:?}").contains("hunter2"));
    let mut terminal = Terminal::new(TestBackend::new(40, 8)).unwrap();
    terminal
      .draw(|frame| editor.draw(frame, frame.area(), &Theme::load(), "Enter"))
      .unwrap();
    let screen: String = terminal
      .backend()
      .buffer()
      .content
      .iter()
      .map(|cell| cell.symbol())
      .collect();
    assert!(!screen.contains("hunter2"));
    assert!(screen.contains("•••••••"));
    assert_eq!(
      editor.handle(key(KeyCode::Enter)),
      EditorOutcome::Saved("hunter2".into())
    );
  }

  #[test]
  fn draws_the_title_hint_and_text() {
    let editor = TextEditor::multi_line("Configuration", "[argvus]\nServer = https://a");
    let mut terminal = Terminal::new(TestBackend::new(60, 16)).unwrap();
    terminal
      .draw(|frame| editor.draw(frame, frame.area(), &Theme::load(), "Ctrl+S save"))
      .unwrap();
    let screen: String = terminal
      .backend()
      .buffer()
      .content
      .iter()
      .map(|cell| cell.symbol())
      .collect();
    for expected in [
      "Configuration",
      "Ctrl+S save",
      "[argvus]",
      "Server = https://a",
    ] {
      assert!(screen.contains(expected), "{expected}");
    }
  }
  #[test]
  fn c11_altgr_inserts_printable_text_without_triggering_save() {
    let mut editor = TextEditor::single_line("Input", "");
    for character in ['@', 'é', 's'] {
      assert_eq!(
        editor.handle(KeyEvent::new(
          KeyCode::Char(character),
          KeyModifiers::CONTROL | KeyModifiers::ALT
        )),
        EditorOutcome::Pending
      );
    }
    assert_eq!(editor.text(), "@és");
    editor.handle(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL));
    editor.handle(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::ALT));
    assert_eq!(editor.text(), "@és");
  }

  #[test]
  fn c11_vertical_movement_keeps_display_columns() {
    for (text, expected) in [
      ("abcd\n界x", 3),
      ("abcd\na\u{301}x", 2),
      ("a\tb\nzz", 3),
      ("abcd\n👩‍💻x", 3),
    ] {
      let mut editor = TextEditor::multi_line("Input", text);
      editor.handle(key(KeyCode::Up));
      assert_eq!(editor.cursor, expected, "{text}");
    }
  }

  #[test]
  fn c11_horizontal_scroll_does_not_put_cursor_on_the_last_character() {
    let editor = TextEditor::single_line("Input", "界界界x");
    let mut terminal = Terminal::new(TestBackend::new(15, 8)).unwrap();
    terminal
      .draw(|frame| editor.draw(frame, frame.area(), &Theme::load(), ""))
      .unwrap();
    let cursor = terminal.get_cursor_position().unwrap();
    assert_eq!(
      terminal.backend().buffer()[(cursor.x - 1, cursor.y)].symbol(),
      "x"
    );
  }
}
