//! The history in the terminal.

use std::io;
use std::time::{Duration, Instant};

use argvus_capture_core::desktop;
use argvus_capture_core::output::Kind;
use argvus_theme::{LiveTheme, Theme};
use argvus_tui::confirm::{ConfirmDialog, ConfirmOutcome, ConfirmState, draw_confirm};
use argvus_tui::picker;
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use argvus_tui::text::display_width;
use crossterm::event::{
  self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::{
  After, FILTERS, Filter, History, NEW_KEY, Operation, SEARCH_KEY, hints, operation_for,
};
use crate::text::tr;

const POLL: Duration = Duration::from_millis(250);
/// How often new captures are looked for.
const RELOAD: Duration = Duration::from_secs(2);
const PAGE: isize = 10;
const WHEEL_STEP: isize = 3;
/// The filters, the search and the status, one row each.
const CONTROL_ROWS: u16 = 3;
/// Shorter windows keep their rows for the list instead of spacing the keys.
const SPACED_FOOTER_ROWS: u16 = 24;

pub(super) fn run() -> io::Result<()> {
  install_panic_hook();
  // This floating window stays open, so what it opens has to float above it.
  let history = History::load(desktop::open_in_front).map_err(io::Error::other)?;
  let mut view = View::new(history);
  let mut terminal = TerminalGuard::new()?;
  let mut theme = LiveTheme::default();
  let mut reloaded = Instant::now();
  loop {
    theme.refresh();
    terminal
      .terminal_mut()
      .draw(|frame| view.draw(frame, &theme))?;
    if !event::poll(POLL)? {
      // Never under an open confirmation: it is about the selected file.
      if view.confirmation.is_none() && reloaded.elapsed() >= RELOAD {
        view.history.reload();
        reloaded = Instant::now();
      }
      continue;
    }
    let after = match event::read()? {
      Event::Key(key) if key.kind != KeyEventKind::Release => view.key(key.code, key.modifiers),
      Event::Mouse(mouse) => view.mouse(mouse),
      Event::Paste(text) => view.paste(&text),
      _ => After::Stay,
    };
    if after == After::Close {
      return Ok(());
    }
  }
}

/// Where the parts were drawn, for the mouse.
#[derive(Default)]
struct Areas {
  filters: Vec<(Rect, Filter)>,
  search: Rect,
  rows: Rect,
  /// The entry of the first row.
  first: usize,
  hints: Vec<(Rect, &'static str)>,
}

struct View {
  history: History,
  /// Letters go to the search instead of running operations.
  is_searching: bool,
  confirmation: Option<ConfirmState>,
  areas: Areas,
}

impl View {
  fn new(history: History) -> Self {
    Self {
      history,
      is_searching: false,
      confirmation: None,
      areas: Areas::default(),
    }
  }

  fn key(&mut self, key: KeyCode, modifiers: KeyModifiers) -> After {
    if let Some(state) = &mut self.confirmation {
      match state.handle(key) {
        ConfirmOutcome::Confirmed => {
          self.confirmation = None;
          self.history.trash();
        }
        ConfirmOutcome::Cancelled => self.confirmation = None,
        ConfirmOutcome::Pending => {}
      }
      return After::Stay;
    }
    if modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) {
      return match key {
        KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => After::Close,
        _ => After::Stay,
      };
    }
    match key {
      // Leaves one thing at a time: the search first, then the history.
      KeyCode::Esc if self.is_searching || !self.history.query.is_empty() => {
        self.is_searching = false;
        self.history.set_query("");
      }
      KeyCode::Esc => return After::Close,
      KeyCode::Up => self.step(-1),
      KeyCode::Down => self.step(1),
      KeyCode::PageUp => self.step(-PAGE),
      KeyCode::PageDown => self.step(PAGE),
      KeyCode::Home => self.step(isize::MIN),
      KeyCode::End => self.step(isize::MAX),
      KeyCode::Enter => return self.history.run(Operation::Open),
      KeyCode::Backspace if self.is_searching => {
        let mut query = self.history.query.clone();
        query.pop();
        self.history.set_query(&query);
      }
      KeyCode::Char(character) if self.is_searching => {
        let query = format!("{}{character}", self.history.query);
        self.history.set_query(&query);
      }
      KeyCode::Delete if self.history.current().is_some() => {
        self.confirmation = Some(ConfirmState::new());
      }
      KeyCode::Char(character) => return self.command(character),
      _ => {}
    }
    After::Stay
  }

  fn command(&mut self, character: char) -> After {
    if let Some(filter) = Filter::from_key(character) {
      self.history.set_filter(filter);
      return After::Stay;
    }
    let typed = character.to_ascii_uppercase().to_string();
    if typed == SEARCH_KEY {
      self.is_searching = true;
      return After::Stay;
    }
    if typed == NEW_KEY {
      return self.history.start_capture();
    }
    operation_for(character).map_or(After::Stay, |operation| self.history.run(operation))
  }

  /// Moves the selection. The keys then act on the list, not on the search.
  fn step(&mut self, distance: isize) {
    self.is_searching = false;
    self.history.select(distance);
  }

  fn paste(&mut self, text: &str) -> After {
    if self.is_searching {
      let text: String = text
        .chars()
        .filter(|character| !character.is_control())
        .collect();
      let query = format!("{}{text}", self.history.query);
      self.history.set_query(&query);
    }
    After::Stay
  }

  fn mouse(&mut self, mouse: MouseEvent) -> After {
    if self.confirmation.is_some() {
      return After::Stay;
    }
    match mouse.kind {
      MouseEventKind::ScrollUp => self.step(-WHEEL_STEP),
      MouseEventKind::ScrollDown => self.step(WHEEL_STEP),
      MouseEventKind::Down(MouseButton::Left) => {
        return self.click(Position::new(mouse.column, mouse.row));
      }
      _ => {}
    }
    After::Stay
  }

  fn click(&mut self, position: Position) -> After {
    let find_filter = |(area, filter): &(Rect, Filter)| area.contains(position).then_some(*filter);
    let find_hint = |(area, key): &(Rect, &'static str)| area.contains(position).then_some(*key);
    if let Some(filter) = self.areas.filters.iter().find_map(find_filter) {
      self.history.set_filter(filter);
    } else if self.areas.search.contains(position) {
      self.is_searching = true;
    } else if let Some(key) = self.areas.hints.iter().find_map(find_hint) {
      return self.click_hint(key);
    } else if self.areas.rows.contains(position) {
      let entry = self.areas.first + usize::from(position.y - self.areas.rows.y);
      // The first click selects, so the other keys can be used on the row.
      if entry == self.history.selected && self.history.current().is_some() {
        return self.history.run(Operation::Open);
      }
      if entry < self.history.entries.len() {
        self.is_searching = false;
        self.history.selected = entry;
        self.history.status.clear();
      }
    }
    After::Stay
  }

  /// A click on a key hint is the same as the key.
  fn click_hint(&mut self, key: &str) -> After {
    let code = match key {
      "Enter" => KeyCode::Enter,
      "Del" => KeyCode::Delete,
      "Esc" => KeyCode::Esc,
      key => match (key.chars().next(), key.chars().count()) {
        (Some(character), 1) => KeyCode::Char(character),
        _ => return After::Stay,
      },
    };
    self.key(code, KeyModifiers::NONE)
  }

  fn draw(&mut self, frame: &mut Frame, theme: &Theme) {
    self.areas = Areas::default();
    let area = frame.area();
    let hints = if self.is_searching {
      vec![
        ("↑ ↓", ""),
        ("Enter", tr("notice.open")),
        ("Esc", tr("back")),
      ]
    } else {
      hints(self.history.current().map(|entry| entry.kind))
    };
    let footer_height = if area.height >= SPACED_FOOTER_ROWS {
      // An image has the most keys. The list would move if the height followed
      // the selected file.
      picker::spaced_footer_height(
        &super::hints(Some(Kind::Image)),
        area.width.saturating_sub(2),
      )
    } else {
      2
    };
    let Some(layout) = picker::layout_with_footer(
      frame,
      area,
      theme,
      tr("history.title"),
      CONTROL_ROWS,
      footer_height,
      tr("history.too_small"),
    ) else {
      return;
    };
    self.draw_controls(frame, layout.controls, theme);
    self.draw_entries(frame, layout.results, theme);
    self.draw_details(frame, layout.preview, theme);
    let places = picker::spaced_footer(frame, layout.footer, theme, &hints);
    self.areas.hints = places
      .into_iter()
      .zip(hints.iter().map(|(key, _)| *key))
      .collect();
    if let Some(state) = &self.confirmation {
      draw_confirm(
        frame,
        area,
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

  fn draw_controls(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
    let [filters, search, status] = Layout::vertical([Constraint::Length(1); 3]).areas(area);
    let labels = FILTERS.map(|(key, _, label)| format!("{key} {}", tr(label)));
    let active = FILTERS
      .iter()
      .position(|(_, filter, _)| *filter == self.history.filter)
      .unwrap_or_default();
    let mut column = filters.x;
    for ((_, filter, _), label) in FILTERS.iter().zip(&labels) {
      // `picker::tabs` pads a label with a space on each side and leaves two
      // columns between labels.
      let width = u16::try_from(display_width(label) + 2).unwrap_or(u16::MAX);
      let tab = Rect::new(column, filters.y, width, 1).intersection(filters);
      self.areas.filters.push((tab, *filter));
      column = column.saturating_add(width).saturating_add(2);
    }
    frame.render_widget(picker::tabs(theme, labels, active), filters);
    self.areas.search = search;
    let query = &self.history.query;
    let line = if self.is_searching {
      picker::search(theme, tr("history.search_hint"), query)
    } else if query.is_empty() {
      let text = format!("› {}", tr("history.search_hint"));
      Line::styled(text, Style::new().fg(theme.muted))
    } else {
      Line::from(format!("› {query}"))
    };
    frame.render_widget(line, search);
    let message = if self.history.entries.is_empty() {
      self.history.empty_message()
    } else {
      &self.history.status
    };
    frame.render_widget(
      Paragraph::new(printable(message)).style(Style::new().fg(theme.foreground)),
      status,
    );
  }

  fn draw_entries(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
    let history = &self.history;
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
    picker::results_titled(frame, area, theme, rows, selected, counter);
    let rows = area.inner(ratatui::layout::Margin::new(1, 1));
    // The list scrolls only as far as the selected row needs.
    self.areas.first = (history.selected + 1).saturating_sub(usize::from(rows.height));
    self.areas.rows = rows;
  }

  fn draw_details(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
    let details = self.history.current().map_or_else(Vec::new, |entry| {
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
    picker::preview(frame, area, theme, details);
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

  fn view(entries: Vec<Entry>) -> View {
    View::new(History::new(Settings::default(), entries, |_| Ok(())))
  }

  fn screen(view: &mut View, width: u16, height: u16) -> String {
    let theme = Theme::load_for_theme_name("argvus-dark");
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view.draw(frame, &theme)).unwrap();
    terminal
      .backend()
      .buffer()
      .content()
      .iter()
      .map(|cell| cell.symbol())
      .collect()
  }

  fn entry(name: &str, kind: Kind) -> Entry {
    Entry {
      path: format!("/tmp/captures/{name}").into(),
      kind,
      modified: SystemTime::UNIX_EPOCH,
      size: 2048,
    }
  }

  fn image() -> Entry {
    entry("Shot\u{1b}[31m.png", Kind::Image)
  }

  fn mixed() -> View {
    view(vec![
      entry("one.png", Kind::Image),
      entry("two.mkv", Kind::Video),
      entry("nine.png", Kind::Image),
    ])
  }

  fn press(view: &mut View, keys: &[KeyCode]) -> After {
    let mut after = After::Stay;
    for key in keys {
      after = view.key(*key, KeyModifiers::NONE);
    }
    after
  }

  #[test]
  fn shows_the_entry_its_details_and_no_escape_sequences() {
    for (width, height) in [(100, 28), (60, 16), (30, 12)] {
      let text = screen(&mut view(vec![image()]), width, height);
      assert!(text.contains("Shot\u{fffd}[31m.png"), "{width}x{height}");
      assert!(text.contains("1 / 1"), "{width}x{height}");
      assert!(!text.contains('\u{1b}'));
    }
    assert!(screen(&mut view(vec![image()]), 100, 28).contains("2.0 KiB"));
  }

  #[test]
  fn an_empty_history_and_the_confirmation_are_explained() {
    assert!(screen(&mut view(vec![]), 100, 28).contains(tr("history.empty")));
    let mut view = view(vec![image()]);
    press(&mut view, &[KeyCode::Delete]);
    assert!(screen(&mut view, 100, 28).contains(tr("cancel")));
  }

  #[test]
  fn letters_search_until_an_arrow_returns_to_the_list() {
    let mut view = mixed();
    let search = [KeyCode::Char('/'), KeyCode::Char('n'), KeyCode::Char('e')];
    assert_eq!(press(&mut view, &search), After::Stay);
    assert_eq!(view.history.query, "ne");
    assert_eq!(view.history.entries.len(), 2);
    press(&mut view, &[KeyCode::Down, KeyCode::Char('2')]);
    assert_eq!(view.history.query, "ne");
    assert_eq!(view.history.filter, Filter::Images);
    assert_eq!(press(&mut view, &[KeyCode::Enter]), After::Opened);
    // The first Esc ends the search, the second one the history.
    assert_eq!(press(&mut view, &[KeyCode::Esc]), After::Stay);
    assert!(view.history.query.is_empty());
    assert_eq!(press(&mut view, &[KeyCode::Esc]), After::Close);
  }

  #[test]
  fn the_mouse_does_what_the_keys_do() {
    let mut view = mixed();
    screen(&mut view, 100, 28);
    let (videos, _) = view.areas.filters[2];
    view.click(videos.as_position());
    assert_eq!(view.history.entries.len(), 1);
    let (every, _) = view.areas.filters[0];
    view.click(every.as_position());
    let rows = view.areas.rows;
    let third = Position::new(rows.x + 3, rows.y + 2);
    assert_eq!(view.click(third), After::Stay);
    assert_eq!(view.history.selected, 2);
    assert_eq!(view.click(third), After::Opened);
    let hint = |view: &View, wanted| {
      let (area, _) = view
        .areas
        .hints
        .iter()
        .find(|(_, key)| *key == wanted)
        .unwrap();
      area.as_position()
    };
    view.click(hint(&view, "Del"));
    assert!(view.confirmation.take().is_some());
    assert_eq!(view.click(hint(&view, "Esc")), After::Close);
  }

  #[test]
  fn a_click_finds_the_row_of_a_scrolled_list() {
    let entries = (0..60)
      .map(|index| entry(&format!("{index}.png"), Kind::Image))
      .collect();
    let mut view = view(entries);
    press(&mut view, &[KeyCode::End]);
    screen(&mut view, 100, 28);
    let rows = view.areas.rows;
    view.click(Position::new(rows.x, rows.y));
    assert_eq!(view.history.selected, 60 - usize::from(rows.height));
  }

  #[test]
  fn the_rows_of_the_footer_do_not_touch() {
    let mut view = mixed();
    screen(&mut view, 90, 30);
    let mut rows: Vec<u16> = view.areas.hints.iter().map(|(area, _)| area.y).collect();
    rows.dedup();
    assert!(rows.len() > 1);
    assert!(rows.windows(2).all(|pair| pair[1] - pair[0] == 2));
  }
}
