//! Themed terminal picker for the clipboard history.
mod view;

use super::{Record, copy, read_history, subprocess};
use argvus_i18n::Lang;
use argvus_tui::{
  confirm::{ConfirmOutcome, ConfirmState},
  terminal::{TerminalGuard, install_panic_hook},
};
use crossterm::event::{
  self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
  MouseEventKind,
};
use gtk::glib;
use ratatui::layout::Position;
use std::{
  io::{self, IsTerminal},
  thread::{self, JoinHandle},
  time::Duration,
};
use view::{Regions, Target};

/// Entries the selection moves per step of the mouse wheel.
const WHEEL_STEP: isize = 3;
/// How often the theme and the background job are checked without input.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// What a finished background job leaves to do.
enum JobOutcome {
  Loaded(Vec<Record>),
  Copied,
}

/// Failures carry the catalog key of their message.
type Job = JoinHandle<Result<JobOutcome, &'static str>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
  Idle,
  Loading,
  /// Catalog key of the error shown.
  Failed(&'static str),
}

struct State {
  lang: Lang,
  records: Vec<Record>,
  /// Case-folded text of each record, matched against the query.
  search_texts: Vec<glib::GString>,
  query: String,
  /// Positions in `records` that match the query.
  results: Vec<usize>,
  /// Position of the selection in `results`.
  index: usize,
  /// First result shown by the list.
  scroll: usize,
  status: Status,
  /// Loading, copying or clearing; they run one at a time.
  job: Option<Job>,
  confirmation: Option<ConfirmState>,
}

impl State {
  fn new(lang: Lang) -> Self {
    Self {
      lang,
      records: Vec::new(),
      search_texts: Vec::new(),
      query: String::new(),
      results: Vec::new(),
      index: 0,
      scroll: 0,
      status: Status::Idle,
      job: None,
      confirmation: None,
    }
  }

  fn selected(&self) -> Option<&Record> {
    self.records.get(*self.results.get(self.index)?)
  }

  fn can_copy(&self) -> bool {
    self.job.is_none() && self.selected().is_some()
  }

  fn can_clear(&self) -> bool {
    self.job.is_none() && !self.records.is_empty()
  }

  /// Searches again, keeping the entry `selected_id` when it still matches.
  fn refresh_results(&mut self, selected_id: Option<u64>) {
    let query = glib::casefold(self.query.trim());
    self.results = self
      .search_texts
      .iter()
      .enumerate()
      .filter(|(_, text)| text.contains(query.as_str()))
      .map(|(position, _)| position)
      .collect();
    self.index = self
      .results
      .iter()
      .position(|position| Some(self.records[*position].id) == selected_id)
      .unwrap_or(0);
  }

  fn replace_records(&mut self, records: Vec<Record>) {
    let selected_id = self.selected().map(|record| record.id);
    self.search_texts = records
      .iter()
      .map(|record| glib::casefold(record.display(self.lang)))
      .collect();
    self.records = records;
    self.refresh_results(selected_id);
  }

  fn edit_query(&mut self, edit: impl FnOnce(&mut String)) {
    let selected_id = self.selected().map(|record| record.id);
    edit(&mut self.query);
    self.refresh_results(selected_id);
  }

  fn paste(&mut self, text: &str) {
    if self.confirmation.is_some() {
      return;
    }
    self.edit_query(|query| {
      query.extend(text.chars().filter(|character| !character.is_control()));
    });
  }

  fn select(&mut self, index: usize) {
    self.index = index.min(self.results.len().saturating_sub(1));
  }

  fn move_selection(&mut self, step: isize) {
    self.select(self.index.saturating_add_signed(step));
  }

  fn load(&mut self) {
    self.status = Status::Loading;
    self.job = Some(thread::spawn(|| {
      read_history()
        .map(JobOutcome::Loaded)
        .map_err(|_| "error.read")
    }));
  }

  fn copy_selected(&mut self) {
    if !self.can_copy() {
      return;
    }
    let Some(line) = self.selected().map(|record| record.line.clone()) else {
      return;
    };
    self.status = Status::Idle;
    self.job = Some(thread::spawn(move || {
      copy(line)
        .map(|()| JobOutcome::Copied)
        .map_err(|_| "error.copy")
    }));
  }

  fn ask_to_clear(&mut self) {
    if self.can_clear() {
      self.confirmation = Some(ConfirmState::new());
    }
  }

  fn clear_history(&mut self) {
    self.edit_query(String::clear);
    self.status = Status::Loading;
    self.job = Some(thread::spawn(|| {
      subprocess("cliphist", &["wipe"], None, false).map_err(|_| "error.clear")?;
      read_history()
        .map(JobOutcome::Loaded)
        .map_err(|_| "error.read")
    }));
  }

  /// Applies the result of a background job. Returns true when the picker is done.
  fn finish(&mut self, result: Result<JobOutcome, &'static str>) -> bool {
    match result {
      Ok(JobOutcome::Loaded(records)) => {
        self.replace_records(records);
        self.status = Status::Idle;
      }
      Ok(JobOutcome::Copied) => return true,
      Err(error) => self.status = Status::Failed(error),
    }
    false
  }

  /// Handles a key. Returns true when the picker has to close.
  fn press(&mut self, key: KeyEvent) -> bool {
    if let Some(confirmation) = &mut self.confirmation {
      match confirmation.handle(key.code) {
        ConfirmOutcome::Confirmed => {
          self.confirmation = None;
          self.clear_history();
        }
        ConfirmOutcome::Cancelled => self.confirmation = None,
        ConfirmOutcome::Pending => {}
      }
      return false;
    }
    match (key.code, key.modifiers) {
      (KeyCode::Esc, _) => return true,
      (KeyCode::Up, _) => self.move_selection(-1),
      (KeyCode::Down, _) => self.move_selection(1),
      (KeyCode::Char('d'), KeyModifiers::CONTROL) => self.ask_to_clear(),
      (KeyCode::Enter, _) => self.copy_selected(),
      (KeyCode::Backspace, _) => self.edit_query(|query| {
        query.pop();
      }),
      (KeyCode::Char(character), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
        self.edit_query(|query| query.push(character));
      }
      _ => {}
    }
    false
  }

  /// Handles the pointer. A click selects a row or runs a button. The
  /// confirmation only answers to the keyboard.
  fn point(&mut self, mouse: MouseEvent, regions: &Regions) {
    if self.confirmation.is_some() {
      return;
    }
    let position = Position::new(mouse.column, mouse.row);
    match mouse.kind {
      MouseEventKind::ScrollUp if regions.list.contains(position) => {
        self.move_selection(-WHEEL_STEP);
      }
      MouseEventKind::ScrollDown if regions.list.contains(position) => {
        self.move_selection(WHEEL_STEP);
      }
      MouseEventKind::Down(MouseButton::Left) => match regions.target(position) {
        Some(Target::Row(index)) => self.select(index),
        Some(Target::Copy) => self.copy_selected(),
        Some(Target::Clear) => self.ask_to_clear(),
        None => {}
      },
      _ => {}
    }
  }
}

/// Shows the picker on the current terminal until an entry is copied or the
/// user closes it.
pub(super) fn run(lang: Lang) -> io::Result<()> {
  if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
    return Err(io::Error::other("TTY required"));
  }
  let labels = view::Labels::new(lang);
  let mut state = State::new(lang);
  state.load();
  let mut theme = argvus_theme::LiveTheme::default();
  let mut regions = Regions::default();
  let mut is_dirty = true;
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    is_dirty |= theme.refresh();
    if let Some(finished) = state.job.take_if(|job| job.is_finished()) {
      // A job that panicked never reported its own error.
      if state.finish(finished.join().unwrap_or(Err("error.read"))) {
        return Ok(());
      }
      is_dirty = true;
    }
    if is_dirty {
      terminal
        .terminal_mut()
        .draw(|frame| regions = view::draw(frame, &theme, &state, labels))?;
      state.scroll = regions.scroll;
      is_dirty = false;
    }
    if !event::poll(POLL_INTERVAL)? {
      continue;
    }
    match event::read()? {
      Event::Key(key) if key.kind != KeyEventKind::Release => {
        if state.press(key) {
          return Ok(());
        }
      }
      Event::Mouse(mouse) if mouse.kind != MouseEventKind::Moved => state.point(mouse, &regions),
      Event::Paste(text) => state.paste(&text),
      Event::Resize(_, _) => {}
      _ => continue,
    }
    is_dirty = true;
  }
}

#[cfg(test)]
mod tests;
