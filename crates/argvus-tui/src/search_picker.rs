//! Full-window picker: a search field, a list, and the details of the selected
//! entry with the actions it offers. The caller supplies translated texts and
//! runs the chosen action after the picker has closed.
mod view;

use crate::terminal::{TerminalGuard, install_panic_hook};
use argvus_i18n::{Lang, tr};
use crossterm::event::{
  self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
  MouseEventKind,
};
use ratatui::layout::Position;
use std::{io, time::Duration};
use view::{Regions, Target};

/// Entries the selection moves per step of the mouse wheel.
const WHEEL_STEP: isize = 3;
/// How often the theme is checked while no input arrives.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// One row of the list.
#[derive(Debug, Clone)]
pub struct Entry {
  pub title: String,
  /// Label and value pairs of the details panel. The values are searchable.
  pub details: Vec<(String, String)>,
}

/// A button of the details panel.
#[derive(Debug, Clone)]
pub struct Action {
  pub icon: &'static str,
  pub label: String,
}

/// Translated texts of the picker.
#[derive(Debug, Clone)]
pub struct Labels {
  /// Application name, shown in the header and above the list.
  pub title: String,
  pub search: String,
  pub details: String,
  /// Shown when there is nothing to list.
  pub empty: String,
  /// Shown when no entry matches the search.
  pub no_results: String,
  pub too_small: String,
  pub navigate: String,
  pub buttons: String,
  pub close: String,
}

impl Labels {
  /// The texts of one application with the shared ones taken from the catalogs
  /// of `locale`.
  pub fn localized(locale: &str, title: &str, search: &str, empty: &str, no_results: &str) -> Self {
    let text = |domain, key| tr(Lang::for_domain(locale, domain), key).to_owned();
    Self {
      title: title.to_owned(),
      search: search.to_owned(),
      empty: empty.to_owned(),
      no_results: no_results.to_owned(),
      details: text("control-center", "control_center.details"),
      too_small: text(
        "control-center",
        "control_center.terminal_window_is_too_small",
      ),
      navigate: text("clipboard", "navigate"),
      buttons: text("launcher", "universal.buttons"),
      close: text("clipboard", "close"),
    }
  }
}

/// What the picker shows.
#[derive(Debug, Clone)]
pub struct SearchPicker {
  pub labels: Labels,
  /// Glyph beside every entry of the list.
  pub icon: &'static str,
  pub entries: Vec<Entry>,
  /// Buttons in the order they are drawn. Enter runs the first one from the list.
  pub actions: Vec<Action>,
}

/// What the user chose, as positions in [`SearchPicker::entries`] and
/// [`SearchPicker::actions`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
  pub entry: usize,
  pub action: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
  List,
  Button(usize),
}

struct State {
  picker: SearchPicker,
  query: String,
  /// Positions of the entries that match the query.
  results: Vec<usize>,
  /// Position of the selection in `results`.
  index: usize,
  focus: Focus,
  /// First result shown by the list.
  scroll: usize,
}

impl State {
  fn new(picker: SearchPicker) -> Self {
    Self {
      results: (0..picker.entries.len()).collect(),
      picker,
      query: String::new(),
      index: 0,
      focus: Focus::List,
      scroll: 0,
    }
  }

  fn selected(&self) -> Option<&Entry> {
    self.picker.entries.get(*self.results.get(self.index)?)
  }

  /// The button that Enter runs: the focused one, or the first from the list.
  fn enter_action(&self) -> usize {
    match self.focus {
      Focus::Button(action) => action,
      Focus::List => 0,
    }
  }

  fn choice(&self, action: usize) -> Option<Choice> {
    let entry = *self.results.get(self.index)?;
    (action < self.picker.actions.len()).then_some(Choice { entry, action })
  }

  fn select(&mut self, index: usize) {
    self.index = index.min(self.results.len().saturating_sub(1));
  }

  fn move_selection(&mut self, step: isize) {
    self.select(self.index.saturating_add_signed(step));
  }

  /// Edits the query and searches again, keeping the selected entry when it
  /// still matches.
  fn edit_query(&mut self, edit: impl FnOnce(&mut String)) {
    edit(&mut self.query);
    self.focus = Focus::List;
    let selected = self.results.get(self.index).copied();
    self.results = search(&self.picker.entries, &self.query);
    self.index = self
      .results
      .iter()
      .position(|entry| Some(*entry) == selected)
      .unwrap_or(0);
  }

  fn paste(&mut self, text: &str) {
    self.edit_query(|query| {
      query.extend(text.chars().filter(|character| !character.is_control()));
    });
  }

  /// Goes around the list and the buttons.
  fn cycle_focus(&mut self, is_backwards: bool) {
    if self.selected().is_none() {
      return;
    }
    // Stop 0 is the list; the buttons follow it.
    let stops = self.picker.actions.len() + 1;
    let current = match self.focus {
      Focus::List => 0,
      Focus::Button(action) => action + 1,
    };
    let step = if is_backwards { stops - 1 } else { 1 };
    self.focus = match (current + step) % stops {
      0 => Focus::List,
      stop => Focus::Button(stop - 1),
    };
  }

  /// Moves between the buttons once one of them has the focus.
  fn step_button(&mut self, step: isize) {
    if let Focus::Button(action) = self.focus {
      let last = self.picker.actions.len().saturating_sub(1);
      self.focus = Focus::Button(action.saturating_add_signed(step).min(last));
    }
  }

  /// Handles a key other than Esc. Returns the choice that ends the picker.
  fn press(&mut self, key: KeyEvent) -> Option<Choice> {
    match (key.code, key.modifiers) {
      (KeyCode::Up, _) => self.move_selection(-1),
      (KeyCode::Down, _) => self.move_selection(1),
      (KeyCode::BackTab, _) => self.cycle_focus(true),
      (KeyCode::Tab, modifiers) => self.cycle_focus(modifiers.contains(KeyModifiers::SHIFT)),
      (KeyCode::Left, _) => self.step_button(-1),
      (KeyCode::Right, _) => self.step_button(1),
      (KeyCode::Enter, _) => return self.choice(self.enter_action()),
      (KeyCode::Backspace, _) => self.edit_query(|query| {
        query.pop();
      }),
      (KeyCode::Char(character), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
        self.edit_query(|query| query.push(character));
      }
      _ => {}
    }
    None
  }

  /// Handles the pointer. A click selects a row or runs a button.
  fn point(&mut self, mouse: MouseEvent, regions: &Regions) -> Option<Choice> {
    let position = Position::new(mouse.column, mouse.row);
    match mouse.kind {
      MouseEventKind::ScrollUp if regions.list.contains(position) => {
        self.move_selection(-WHEEL_STEP);
      }
      MouseEventKind::ScrollDown if regions.list.contains(position) => {
        self.move_selection(WHEEL_STEP);
      }
      MouseEventKind::Down(MouseButton::Left) => match regions.target(position) {
        Some(Target::Row(index)) => {
          self.focus = Focus::List;
          self.select(index);
        }
        Some(Target::Button(action)) => return self.choice(action),
        None => {}
      },
      _ => {}
    }
    None
  }
}

/// Positions of the entries with every term of the query in the title or details.
fn search(entries: &[Entry], query: &str) -> Vec<usize> {
  let query = query.to_lowercase();
  entries
    .iter()
    .enumerate()
    .filter(|(_, entry)| {
      let title = entry.title.to_lowercase();
      query.split_whitespace().all(|term| {
        title.contains(term)
          || entry
            .details
            .iter()
            .any(|(_, value)| value.to_lowercase().contains(term))
      })
    })
    .map(|(position, _)| position)
    .collect()
}

/// Shows the picker on the current terminal until the user chooses an action or
/// closes it, which returns `None`. The terminal is restored before returning.
///
/// # Errors
///
/// Returns the I/O error of the terminal.
pub fn run(picker: SearchPicker) -> io::Result<Option<Choice>> {
  let mut state = State::new(picker);
  let mut theme = argvus_theme::LiveTheme::default();
  let mut regions = Regions::default();
  let mut is_dirty = true;
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    is_dirty |= theme.refresh();
    if is_dirty {
      terminal
        .terminal_mut()
        .draw(|frame| regions = view::draw(frame, &theme, &state))?;
      state.scroll = regions.scroll;
      is_dirty = false;
    }
    if !event::poll(POLL_INTERVAL)? {
      continue;
    }
    let choice = match event::read()? {
      Event::Key(key) if key.kind != KeyEventKind::Release => {
        if key.code == KeyCode::Esc {
          return Ok(None);
        }
        state.press(key)
      }
      Event::Mouse(mouse) if mouse.kind != MouseEventKind::Moved => state.point(mouse, &regions),
      Event::Paste(text) => {
        state.paste(&text);
        None
      }
      Event::Resize(_, _) => None,
      _ => continue,
    };
    if choice.is_some() {
      return Ok(choice);
    }
    is_dirty = true;
  }
}

#[cfg(test)]
mod tests;
