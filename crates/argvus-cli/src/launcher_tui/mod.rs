//! Terminal frontend for the universal launcher engine.
mod clients;
mod engine;
mod frame;
mod icons;
mod view;

use argvus_i18n::{Lang, tr};
use argvus_launcher_core::{
  search::{Action, Entry},
  settings::{SOURCES, Settings},
};
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{
  self, Event as TerminalEvent, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use engine::{Engine, Event};
use ratatui::layout::Position;
use serde_json::json;
use std::{
  io,
  sync::mpsc::TryRecvError,
  thread,
  time::{Duration, Instant},
};

/// Time an answer may take before the frame of a request is drawn without it.
/// Most answers arrive sooner, so the old results do not flash.
const ANSWER_GRACE: Duration = Duration::from_millis(40);

/// What `Enter` acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
  List,
  Open,
  Favorite,
}

struct State {
  query: String,
  category: String,
  settings: Option<Box<Settings>>,
  sequence: u64,
  shown_sequence: u64,
  entries: Vec<Entry>,
  selected: Option<String>,
  submenu: bool,
  activating: bool,
  status: String,
  /// First entry shown by the list, kept so the view scrolls only when needed.
  scroll: usize,
  focus: Focus,
  /// When the oldest unanswered search was sent.
  asked_at: Instant,
}

impl State {
  fn new() -> Self {
    Self {
      query: String::new(),
      category: String::new(),
      settings: None,
      sequence: 0,
      shown_sequence: 0,
      entries: Vec::new(),
      selected: None,
      submenu: false,
      activating: false,
      status: String::new(),
      scroll: 0,
      focus: Focus::List,
      asked_at: Instant::now(),
    }
  }

  fn search(&mut self, engine: &Engine) {
    if self.shown_sequence == self.sequence {
      self.asked_at = Instant::now();
    }
    self.sequence += 1;
    engine.send(
      json!({"op":"query","sequence":self.sequence,"query":self.query,"category":self.category}),
    );
  }

  /// Category keys in tab order: `""` (all) followed by the enabled sources.
  fn categories(&self) -> Vec<&'static str> {
    let Some(settings) = &self.settings else {
      return vec![""];
    };
    std::iter::once("")
      .chain(
        SOURCES
          .into_iter()
          .filter(|source| settings.enabled(source)),
      )
      .collect()
  }

  /// The category beside the current one, going around at both ends.
  fn adjacent_category(&self, reverse: bool) -> &'static str {
    let categories = self.categories();
    let index = categories
      .iter()
      .position(|source| *source == self.category)
      .unwrap_or(0);
    let step = if reverse { categories.len() - 1 } else { 1 };
    categories[(index + step) % categories.len()]
  }

  /// Moves the focus through the list, Open and Favorite.
  fn move_focus(&mut self, reverse: bool, has_buttons: bool) {
    self.focus = match (self.focus, reverse) {
      _ if !has_buttons => Focus::List,
      (Focus::List, false) | (Focus::Favorite, true) => Focus::Open,
      (Focus::Open, false) | (Focus::List, true) => Focus::Favorite,
      (Focus::Favorite, false) | (Focus::Open, true) => Focus::List,
    };
  }

  fn open_category(&mut self, engine: &Engine, category: &str) {
    self.focus = Focus::List;
    self.category = category.to_owned();
    engine.send(json!({"op":"select_category","category":self.category}));
    self.search(engine);
  }

  fn receive_results(&mut self, sequence: u64, entries: Vec<Entry>) {
    if sequence != self.sequence {
      return;
    }
    if !entries
      .iter()
      .any(|entry| self.selected.as_deref() == Some(&entry.id))
    {
      self.selected = entries.first().map(|entry| entry.id.clone());
    }
    self.entries = entries;
    self.shown_sequence = sequence;
  }

  fn index(&self) -> Option<usize> {
    self
      .entries
      .iter()
      .position(|entry| self.selected.as_deref() == Some(&entry.id))
  }

  fn move_selection(&mut self, offset: isize) {
    self.focus = Focus::List;
    let index = self
      .index()
      .unwrap_or_default()
      .saturating_add_signed(offset)
      .min(self.entries.len().saturating_sub(1));
    self.selected = self.entries.get(index).map(|entry| entry.id.clone());
  }

  fn select_index(&mut self, index: usize) {
    self.focus = Focus::List;
    if let Some(entry) = self.entries.get(index) {
      self.selected = Some(entry.id.clone());
    }
  }

  /// Runs what the user clicked inside the panel.
  fn click(&mut self, engine: &Engine, target: view::Target) {
    match target {
      view::Target::Category(category) => self.open_category(engine, category),
      view::Target::Row(index) => self.select_index(index),
      view::Target::RowFavorite(index) => {
        self.select_index(index);
        self.select(engine, true);
      }
      view::Target::Open => self.select(engine, false),
      view::Target::Favorite => self.select(engine, true),
      view::Target::Panel | view::Target::Backdrop => {}
    }
  }

  fn select(&mut self, engine: &Engine, favorite: bool) {
    if self.shown_sequence != self.sequence {
      return;
    }
    if let Some(id) = &self.selected {
      let operation = if favorite { "favorite" } else { "activate" };
      self.activating = !favorite;
      engine.send(json!({"op":operation,"id":id,"sequence":self.sequence}));
    }
  }
}

pub(crate) fn activate_application(arguments: &[std::ffi::OsString]) -> std::process::ExitCode {
  match arguments {
    [id] if id.to_str().is_some_and(clients::launch_desktop_entry) => {
      std::process::ExitCode::SUCCESS
    }
    [_] => std::process::ExitCode::FAILURE,
    _ => std::process::ExitCode::from(2),
  }
}

pub(crate) fn run() -> io::Result<()> {
  let mut locale = argvus_i18n::user_locale();
  let mut lang = Lang::for_domain(&locale, "launcher");
  let mut hints = Lang::for_domain(&locale, "clipboard");
  let mut settings_labels = Lang::for_domain(&locale, "control-center");
  let mut theme = argvus_theme::LiveTheme::default();
  let engine = Engine::start()?;
  let mut state = State::new();
  let mut client_refresh = engine.refresh_clients();
  let mut refreshed_at = Instant::now();
  let mut application = None::<thread::JoinHandle<bool>>;
  let mut initial_search_pending = false;
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  let mut dirty = true;
  let mut regions = view::Regions::default();
  let mut painter = frame::FramePainter::default();
  loop {
    dirty |= theme.refresh();
    if refreshed_at.elapsed() >= Duration::from_secs(2) && client_refresh.is_finished() {
      client_refresh = engine.refresh_clients();
      refreshed_at = Instant::now();
    }
    if application
      .as_ref()
      .is_some_and(thread::JoinHandle::is_finished)
      && let Some(job) = application.take()
    {
      if matches!(job.join(), Ok(true)) {
        return Ok(());
      }
      state.activating = false;
      state.status = tr(lang, "universal.action_error").into();
      dirty = true;
    }
    loop {
      let message = match engine.events.try_recv() {
        Ok(message) => message,
        Err(TryRecvError::Empty) => break,
        Err(TryRecvError::Disconnected) => {
          return Err(io::Error::other(tr(lang, "universal.engine_error")));
        }
      };
      match message {
        Event::Ready {
          settings,
          locale: next_locale,
        } => {
          let locale_changed = locale != next_locale;
          if locale_changed {
            locale = next_locale;
            lang = Lang::for_domain(&locale, "launcher");
            hints = Lang::for_domain(&locale, "clipboard");
            settings_labels = Lang::for_domain(&locale, "control-center");
            state.status.clear();
          }
          if state.settings.is_none() {
            state.category.clone_from(&settings.selected_category);
          }
          let initial = state.settings.is_none();
          state.settings = Some(settings);
          if initial && !client_refresh.is_finished() {
            // The first answer waits for the application list, so it is not
            // drawn once without applications and again with them.
            initial_search_pending = true;
          } else if initial || locale_changed {
            state.search(&engine);
          }
        }
        Event::Results { sequence, entries } => state.receive_results(sequence, entries),
        Event::Activate {
          action: Action::Application(id),
        } => {
          application = Some(thread::spawn(move || clients::launch(&id)));
        }
        Event::Submenu => {
          state.activating = false;
          state.submenu = true;
          state.focus = Focus::List;
          state.query.clear();
          state.selected = None;
          state.search(&engine);
        }
        Event::Close => return Ok(()),
        Event::Error { message, source } => {
          if source.as_deref().is_none_or(|source| source == "audio") && application.is_none() {
            state.activating = false;
          }
          state.status = message;
        }
        _ => {}
      }
      dirty = true;
    }
    if initial_search_pending && client_refresh.is_finished() {
      initial_search_pending = false;
      state.search(&engine);
    }
    // Engine answers are read between key polls: poll briefly while one is
    // expected, so results are drawn as soon as they arrive.
    let awaiting_engine =
      initial_search_pending || state.settings.is_none() || state.shown_sequence != state.sequence;
    let answer_is_due =
      state.shown_sequence != state.sequence && state.asked_at.elapsed() < ANSWER_GRACE;
    if dirty && !answer_is_due {
      let cell = frame::cell_size();
      let labels = view::Labels {
        lang,
        hints,
        settings: settings_labels,
      };
      terminal
        .terminal_mut()
        .draw(|frame| regions = view::draw(frame, &theme, &state, labels, cell.is_some()))?;
      if let Some(cell) = cell {
        let output = terminal.terminal_mut().backend_mut();
        painter.paint(output, cell, &regions.pixel_frames)?;
      }
      state.scroll = regions.scroll;
      if !regions.has_buttons() {
        state.focus = Focus::List;
      }
      dirty = false;
    }
    let poll_interval = Duration::from_millis(if answer_is_due {
      1
    } else if awaiting_engine {
      8
    } else {
      70
    });
    if !event::poll(poll_interval)? {
      continue;
    }
    let key = match event::read()? {
      TerminalEvent::Resize(_, _) => {
        painter.invalidate();
        dirty = true;
        continue;
      }
      TerminalEvent::Key(key) if key.kind != KeyEventKind::Release => key,
      // The window covers the monitor: a click on the backdrop closes it.
      TerminalEvent::Mouse(mouse) if mouse.kind == MouseEventKind::Down(MouseButton::Left) => {
        let target = regions.target(Position::new(mouse.column, mouse.row));
        if target == view::Target::Backdrop {
          return Ok(());
        }
        if state.settings.is_some() && !state.activating {
          state.status.clear();
          state.click(&engine, target);
          dirty = true;
        }
        continue;
      }
      _ => continue,
    };
    if key.code == KeyCode::Esc && !state.submenu {
      return Ok(());
    }
    if state.settings.is_none() || state.activating {
      continue;
    }

    state.status.clear();
    match (key.code, key.modifiers) {
      (KeyCode::Esc, _) => {
        state.submenu = false;
        state.focus = Focus::List;
        state.query.clear();
        state.selected = None;
        engine.send(json!({"op":"back"}));
        state.search(&engine);
      }
      (KeyCode::Up, _) => state.move_selection(-1),
      (KeyCode::Down, _) => state.move_selection(1),
      (KeyCode::PageUp, _) => state.move_selection(-8),
      (KeyCode::PageDown, _) => state.move_selection(8),
      (KeyCode::Left | KeyCode::Right, _) if !state.submenu => {
        let category = state.adjacent_category(key.code == KeyCode::Left);
        state.open_category(&engine, category);
      }
      (KeyCode::Tab | KeyCode::BackTab, _) => {
        state.move_focus(key.code == KeyCode::BackTab, regions.has_buttons());
      }
      (KeyCode::Enter, _) => state.select(&engine, state.focus == Focus::Favorite),
      (KeyCode::Char('f'), KeyModifiers::CONTROL) => state.select(&engine, true),
      (KeyCode::Char('s'), KeyModifiers::CONTROL) => {
        state.activating = true;
        engine.send(json!({"op":"configure"}));
      }
      (KeyCode::F(5), _) => {
        engine.send(json!({"op":"refresh"}));
        if client_refresh.is_finished() {
          client_refresh = engine.refresh_clients();
          refreshed_at = Instant::now();
        }
      }
      (KeyCode::Backspace, _) if state.query.pop().is_some() => {
        state.focus = Focus::List;
        state.search(&engine);
      }
      (KeyCode::Char(character), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
        state.focus = Focus::List;
        state.query.push(character);
        state.search(&engine);
      }
      _ => {}
    }
    dirty = true;
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn entry(id: &str) -> Entry {
    serde_json::from_value(json!({
      "id":id,"title":id,"category":"applications","action":{"kind":"application","value":id}
    }))
    .unwrap()
  }

  #[test]
  fn late_results_are_ignored_and_selection_survives_reordering() {
    let mut state = State::new();
    state.sequence = 2;
    state.receive_results(1, vec![entry("stale")]);
    assert!(state.entries.is_empty());
    state.receive_results(2, vec![entry("one"), entry("two")]);
    state.move_selection(1);
    state.receive_results(2, vec![entry("two"), entry("one")]);
    assert_eq!(state.index(), Some(0));
    assert_eq!(state.selected.as_deref(), Some("two"));
  }

  #[test]
  fn categories_go_around_in_both_directions() {
    let mut state = State::new();
    assert_eq!(state.adjacent_category(false), "");
    state.settings = Some(Box::new(Settings {
      sources: vec!["applications".into(), "files".into()],
      ..Settings::default()
    }));
    for (reverse, expected) in [
      (false, ["applications", "files", ""]),
      (true, ["files", "applications", ""]),
    ] {
      for category in expected {
        state.category = state.adjacent_category(reverse).to_owned();
        assert_eq!(state.category, category);
      }
    }
  }

  #[test]
  fn tab_visits_the_buttons_and_returns_to_the_list() {
    let mut state = State::new();
    for (reverse, expected) in [
      (false, [Focus::Open, Focus::Favorite, Focus::List]),
      (true, [Focus::Favorite, Focus::Open, Focus::List]),
    ] {
      for focus in expected {
        state.move_focus(reverse, true);
        assert_eq!(state.focus, focus);
      }
    }
    state.move_focus(false, false);
    assert_eq!(state.focus, Focus::List);
    state.move_focus(false, true);
    state.move_selection(1);
    assert_eq!(state.focus, Focus::List);
  }
}
