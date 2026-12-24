//! Terminal picker: state, actions and event loop.
mod view;

use crate::{CATEGORIES, catalog, state::History, wayland};
use argvus_i18n::{I18n, Lang};
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use catalog::Emoji;
use crossterm::event::{
  self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
  MouseEventKind,
};
use ratatui::layout::Position;
use std::{
  io::{self, IsTerminal},
  thread,
  time::Duration,
};
use view::{Regions, Target};

const SKIN_TONES: [char; 5] = ['🏻', '🏼', '🏽', '🏾', '🏿'];
/// Entries the selection moves per step of the mouse wheel.
const WHEEL_STEP: isize = 3;

struct Delivery {
  sequence: String,
  job: thread::JoinHandle<Result<(), &'static str>>,
}

/// Where the keyboard focus is: the list, or one of the buttons of the details.
/// The arrows change the category from the list and the skin tone from a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
  List,
  Insert,
  Copy,
  Favorite,
}

impl Focus {
  /// Order in which Tab goes around.
  const STOPS: [Self; 4] = [Self::List, Self::Insert, Self::Copy, Self::Favorite];

  /// The button that Enter runs; from the list it inserts.
  fn enter_target(self) -> Target {
    match self {
      Self::List | Self::Insert => Target::Insert,
      Self::Copy => Target::Copy,
      Self::Favorite => Target::Favorite,
    }
  }
}

struct State {
  items: Vec<Emoji>,
  history: History,
  /// False when the history could not be read, so it is never overwritten.
  writable: bool,
  category: usize,
  query: String,
  /// Catalog indices that match the category and the query.
  results: Vec<usize>,
  /// Position of the selection in `results`.
  index: usize,
  /// Catalog indices of the selected emoji and its skin tones.
  variants: Vec<usize>,
  variant: usize,
  focus: Focus,
  /// Catalog key of the message shown, or an empty string.
  status: &'static str,
  /// First result shown by the list.
  scroll: usize,
  delivery: Option<Delivery>,
}

impl State {
  fn new(items: Vec<Emoji>, history: io::Result<History>) -> Self {
    let writable = history.is_ok();
    let mut state = Self {
      items,
      history: history.unwrap_or_default(),
      writable,
      category: crate::ALL_CATEGORY,
      query: String::new(),
      results: Vec::new(),
      index: 0,
      variants: Vec::new(),
      variant: 0,
      focus: Focus::List,
      status: if writable { "" } else { "state_error" },
      scroll: 0,
      delivery: None,
    };
    state.refresh();
    state
  }

  /// Matches the catalog again, keeping the selected emoji when it remains.
  fn refresh(&mut self) {
    let selected = self.results.get(self.index).copied();
    self.results = catalog::matching(&self.items, &self.history, self.category, &self.query);
    let position = self.results.iter().position(|id| Some(*id) == selected);
    self.index = position.unwrap_or(0);
    self.find_variants();
    // The buttons are only shown for a selected emoji.
    if self.results.is_empty() {
      self.focus = Focus::List;
    }
  }

  fn find_variants(&mut self) {
    self.variants.clear();
    let Some(&id) = self.results.get(self.index) else {
      return;
    };
    let base = &self.items[id].sequence;
    let toned = self.items.iter().enumerate().filter(|(_, other)| {
      other.sequence != *base && other.sequence.replace(SKIN_TONES, "") == *base
    });
    self.variants.push(id);
    self.variants.extend(toned.map(|(index, _)| index));
  }

  /// The selected emoji in the chosen skin tone.
  fn choice(&self) -> Option<&Emoji> {
    let id = self
      .variants
      .get(self.variant)
      .or_else(|| self.variants.first())?;
    self.items.get(*id)
  }

  fn is_favorite(&self, emoji: &Emoji) -> bool {
    self.history.favorites.contains(&emoji.sequence)
  }

  fn select(&mut self, index: usize) {
    self.index = index.min(self.results.len().saturating_sub(1));
    self.variant = 0;
    self.find_variants();
  }

  fn move_selection(&mut self, step: isize) {
    self.select(self.index.saturating_add_signed(step));
  }

  fn open_category(&mut self, category: usize) {
    self.category = category;
    self.query.clear();
    self.variant = 0;
    self.refresh();
  }

  /// Moves the focus to the next or previous stop, wrapping around. Without a
  /// selected emoji there are no buttons, so it stays on the list.
  fn cycle_focus(&mut self, is_backwards: bool) {
    if self.choice().is_none() {
      return;
    }
    let stops = Focus::STOPS;
    let current = stops
      .iter()
      .position(|stop| *stop == self.focus)
      .unwrap_or(0);
    let step = if is_backwards { stops.len() - 1 } else { 1 };
    self.focus = stops[(current + step) % stops.len()];
  }

  /// Runs the button that Enter means on the focused stop.
  fn activate_focus(&mut self, target: Option<&str>) {
    match self.focus {
      Focus::List | Focus::Insert => self.deliver(true, target),
      Focus::Copy => self.deliver(false, target),
      Focus::Favorite => self.toggle_favorite(),
    }
  }

  /// Left and right go around the categories from the list, and pick the skin
  /// tone from the buttons.
  fn step(&mut self, direction: isize) {
    match self.focus {
      Focus::List => {
        let count = CATEGORIES.len() as isize;
        let category = (self.category as isize + direction).rem_euclid(count);
        self.open_category(category as usize);
      }
      Focus::Insert | Focus::Copy | Focus::Favorite => {
        let last = self.variants.len().saturating_sub(1);
        self.variant = self.variant.saturating_add_signed(direction).min(last);
      }
    }
  }

  fn edit_query(&mut self, edit: impl FnOnce(&mut String)) {
    edit(&mut self.query);
    self.focus = Focus::List;
    self.variant = 0;
    self.refresh();
  }

  fn toggle_favorite(&mut self) {
    if !self.writable {
      return;
    }
    let Some(sequence) = self.choice().map(|emoji| emoji.sequence.clone()) else {
      return;
    };
    let favorites = &mut self.history.favorites;
    let added = !favorites.contains(&sequence);
    if added {
      favorites.push(sequence);
    } else {
      favorites.retain(|favorite| *favorite != sequence);
    }
    self.status = if self.history.save().is_err() {
      "state_error"
    } else if added {
      "favorite_added"
    } else {
      "favorite_removed"
    };
    self.refresh();
  }

  /// Inserts or copies the chosen emoji in the background, one at a time.
  fn deliver(&mut self, insert: bool, target: Option<&str>) {
    if self.delivery.is_some() {
      return;
    }
    let Some(sequence) = self.choice().map(|emoji| emoji.sequence.clone()) else {
      return;
    };
    let target = target.map(str::to_owned);
    let sent = sequence.clone();
    let job = thread::spawn(move || {
      if insert {
        wayland::insert_from_terminal(&sent, target.as_deref())
      } else {
        wayland::deliver(&sent, false, None)
      }
    });
    self.delivery = Some(Delivery { sequence, job });
  }

  /// Handles a finished delivery. Returns true when the picker should close.
  fn finish_delivery(&mut self, delivery: Delivery) -> bool {
    match delivery.job.join().unwrap_or(Err("copy_error")) {
      Ok(()) => {
        self.history.record(delivery.sequence);
        if self.writable && self.history.save().is_ok() {
          return true;
        }
        self.status = "state_error";
        self.refresh();
      }
      Err(error) => self.status = error,
    }
    false
  }

  fn press(&mut self, key: KeyEvent, target: Option<&str>) {
    self.status = "";
    match (key.code, key.modifiers) {
      (KeyCode::Up, _) => self.move_selection(-1),
      (KeyCode::Down, _) => self.move_selection(1),
      (KeyCode::BackTab, _) => self.cycle_focus(true),
      (KeyCode::Tab, modifiers) => self.cycle_focus(modifiers.contains(KeyModifiers::SHIFT)),
      (KeyCode::Left, _) => self.step(-1),
      (KeyCode::Right, _) => self.step(1),
      (KeyCode::Char('d'), KeyModifiers::CONTROL) => self.toggle_favorite(),
      (KeyCode::Char('c'), KeyModifiers::CONTROL) => self.deliver(false, target),
      (KeyCode::Enter, _) => self.activate_focus(target),
      (KeyCode::Backspace, _) => self.edit_query(|query| {
        query.pop();
      }),
      (KeyCode::Char(character), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
        self.edit_query(|query| query.push(character));
      }
      _ => {}
    }
  }

  /// Handles the pointer. Returns true when the screen has to be drawn again.
  fn point(&mut self, mouse: MouseEvent, regions: &Regions, target: Option<&str>) -> bool {
    let position = Position::new(mouse.column, mouse.row);
    let wheel = match mouse.kind {
      MouseEventKind::ScrollUp => -WHEEL_STEP,
      MouseEventKind::ScrollDown => WHEEL_STEP,
      MouseEventKind::Down(MouseButton::Left) => {
        let Some(clicked) = regions.target(position) else {
          return false;
        };
        self.status = "";
        self.click(clicked, target);
        return true;
      }
      _ => return false,
    };
    if !regions.list.contains(position) {
      return false;
    }
    self.status = "";
    self.move_selection(wheel);
    true
  }

  fn click(&mut self, clicked: Target, target: Option<&str>) {
    match clicked {
      Target::Category(category) => self.open_category(category),
      Target::Row(index) => self.select_clicked(index),
      Target::RowFavorite(index) => {
        self.select_clicked(index);
        self.toggle_favorite();
      }
      Target::Insert => self.click_button(Focus::Insert, target),
      Target::Copy => self.click_button(Focus::Copy, target),
      Target::Favorite => self.click_button(Focus::Favorite, target),
    }
  }

  fn click_button(&mut self, button: Focus, target: Option<&str>) {
    self.focus = button;
    self.activate_focus(target);
  }

  /// A click on the selected row keeps the chosen skin tone.
  fn select_clicked(&mut self, index: usize) {
    self.focus = Focus::List;
    if index != self.index {
      self.select(index);
    }
  }
}

pub(crate) fn run(target: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
  if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
    return Err(io::Error::other("TTY required").into());
  }
  let i18n = I18n::new("emoji")?;
  let locale = i18n.locale();
  let labels = view::Labels {
    emoji: Lang::for_domain(locale, "emoji"),
    hints: Lang::for_domain(locale, "clipboard"),
    launcher: Lang::for_domain(locale, "launcher"),
    settings: Lang::for_domain(locale, "control-center"),
  };
  let mut state = State::new(catalog::load(locale)?, History::load());
  let mut theme = argvus_theme::LiveTheme::default();
  let mut regions = Regions::default();
  let mut dirty = true;
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    dirty |= theme.refresh();
    if let Some(delivery) = state
      .delivery
      .take_if(|delivery| delivery.job.is_finished())
    {
      if state.finish_delivery(delivery) {
        return Ok(());
      }
      dirty = true;
    }
    if dirty {
      terminal
        .terminal_mut()
        .draw(|frame| regions = view::draw(frame, &theme, &state, labels))?;
      state.scroll = regions.scroll;
      dirty = false;
    }
    if !event::poll(Duration::from_millis(100))? {
      continue;
    }
    match event::read()? {
      Event::Key(key) if key.kind != KeyEventKind::Release => {
        if key.code == KeyCode::Esc {
          return Ok(());
        }
        state.press(key, target);
        dirty = true;
      }
      Event::Mouse(mouse) => dirty |= state.point(mouse, &regions, target),
      Event::Resize(_, _) => dirty = true,
      _ => {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn state() -> State {
    State::new(catalog::load("en-US").unwrap(), Ok(History::default()))
  }

  fn press(state: &mut State, code: KeyCode) {
    state.press(KeyEvent::new(code, KeyModifiers::NONE), None);
  }

  fn choice(state: &State) -> &str {
    &state.choice().unwrap().sequence
  }

  #[test]
  fn arrows_choose_the_emoji_and_its_skin_tone() {
    let mut state = state();
    "thumbs up"
      .chars()
      .for_each(|character| press(&mut state, KeyCode::Char(character)));
    assert_eq!(choice(&state), "👍");
    assert_eq!(state.variants.len(), 6);
    press(&mut state, KeyCode::Tab);
    press(&mut state, KeyCode::Left);
    assert_eq!(choice(&state), "👍");
    for expected in ["👍🏻", "👍🏼", "👍🏽", "👍🏾", "👍🏿", "👍🏿"] {
      press(&mut state, KeyCode::Right);
      assert_eq!(choice(&state), expected);
    }
    press(&mut state, KeyCode::Backspace);
    assert_eq!(state.query, "thumbs u");
    assert_eq!(state.variant, 0);
  }

  #[test]
  fn selection_stays_inside_the_results() {
    let mut state = state();
    press(&mut state, KeyCode::Up);
    assert_eq!(state.index, 0);
    state.move_selection(isize::MAX);
    assert_eq!(state.index, state.results.len() - 1);
    press(&mut state, KeyCode::Down);
    assert_eq!(state.index, state.results.len() - 1);
  }

  #[test]
  fn arrows_go_around_the_categories_and_clear_the_search() {
    let mut state = state();
    press(&mut state, KeyCode::Char('x'));
    press(&mut state, KeyCode::Left);
    assert_eq!((state.category, state.query.as_str()), (1, ""));
    press(&mut state, KeyCode::Left);
    press(&mut state, KeyCode::Left);
    assert_eq!(state.category, CATEGORIES.len() - 1);
    press(&mut state, KeyCode::Right);
    assert_eq!(state.category, 0);
    assert!(state.choice().is_none());
    press(&mut state, KeyCode::Down);
    press(&mut state, KeyCode::Right);
    assert_eq!(state.category, 1);
  }

  #[test]
  fn tab_goes_around_the_list_and_the_buttons() {
    let mut state = state();
    assert_eq!(state.focus, Focus::List);
    for (code, expected) in [
      (
        KeyCode::Tab,
        [Focus::Insert, Focus::Copy, Focus::Favorite, Focus::List],
      ),
      (
        KeyCode::BackTab,
        [Focus::Favorite, Focus::Copy, Focus::Insert, Focus::List],
      ),
    ] {
      let seen = [(); 4].map(|()| {
        press(&mut state, code);
        state.focus
      });
      assert_eq!(seen, expected);
    }
  }

  #[test]
  fn tab_stays_on_the_list_without_a_selected_emoji() {
    let mut state = state();
    state.edit_query(|query| query.push_str("zzzzzz"));
    press(&mut state, KeyCode::Tab);
    assert_eq!(state.focus, Focus::List);
  }

  #[test]
  fn typing_returns_the_focus_to_the_list() {
    let mut state = state();
    press(&mut state, KeyCode::Tab);
    press(&mut state, KeyCode::Char('a'));
    assert_eq!(state.focus, Focus::List);
  }

  #[test]
  fn enter_on_favorite_changes_the_favorites_without_inserting() {
    let mut state = state();
    let sequence = choice(&state).to_owned();
    press(&mut state, KeyCode::BackTab);
    press(&mut state, KeyCode::Enter);
    assert_eq!(state.history.favorites, [sequence]);
    assert_eq!(state.focus, Focus::Favorite);
    press(&mut state, KeyCode::Enter);
    assert!(state.history.favorites.is_empty());
    assert!(state.delivery.is_none());
  }

  #[test]
  fn removing_the_last_favorite_returns_the_focus_to_the_list() {
    let mut state = state();
    state.click(Target::Favorite, None);
    assert_eq!(state.focus, Focus::Favorite);
    state.open_category(1);
    assert_eq!(state.focus, Focus::Favorite);
    press(&mut state, KeyCode::Enter);
    assert!(state.choice().is_none());
    assert_eq!(state.focus, Focus::List);
  }

  #[test]
  fn arrows_pick_the_skin_tone_only_from_the_buttons() {
    let mut state = state();
    state.query = "thumbs up".into();
    state.refresh();
    let category = state.category;
    for variant in 1..=3 {
      press(&mut state, KeyCode::Tab);
      press(&mut state, KeyCode::Right);
      assert_eq!((state.variant, state.category), (variant, category));
    }
    press(&mut state, KeyCode::Tab);
    press(&mut state, KeyCode::Right);
    assert_eq!(state.category, (category + 1) % CATEGORIES.len());
    assert_eq!(state.variant, 0);
  }

  #[test]
  fn unreadable_history_is_reported_and_never_changed() {
    let items = catalog::load("en-US").unwrap();
    let mut state = State::new(items, Err(io::Error::other("unreadable")));
    assert_eq!(state.status, "state_error");
    state.click(Target::RowFavorite(2), None);
    assert_eq!(state.index, 2);
    assert!(state.history.favorites.is_empty());
  }

  #[test]
  fn clicking_the_selected_row_keeps_the_skin_tone() {
    let mut state = state();
    state.query = "thumbs up".into();
    state.refresh();
    press(&mut state, KeyCode::Tab);
    press(&mut state, KeyCode::Right);
    state.click(Target::Row(0), None);
    assert_eq!(choice(&state), "👍🏻");
    state.click(Target::Category(4), None);
    assert_eq!((state.category, state.query.as_str()), (4, ""));
    state.click(Target::Row(3), None);
    assert_eq!((state.index, state.variant), (3, 0));
  }
}
