//! Themed Snippets picker using the same configuration as the graphical picker.
mod view;

use argvus_config_core::ConfigStore;
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{
  self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
  MouseEventKind,
};
use ratatui::layout::Position;
use serde::Deserialize;
use std::{
  env, fs,
  io::{self, Write},
  path::PathBuf,
  process::{Command, Stdio},
  thread::{self, JoinHandle},
  time::{Duration, SystemTime, UNIX_EPOCH},
};
use view::Regions;

/// Entries the selection moves per step of the mouse wheel.
const WHEEL_STEP: isize = 3;

#[derive(Deserialize)]
struct Snippet {
  name: String,
  content: String,
}

#[derive(Deserialize)]
pub(crate) struct Window {
  address: String,
  #[serde(default, rename = "initialClass")]
  initial_class: String,
}

impl Window {
  pub(crate) fn valid_address(self) -> Option<String> {
    address_is_valid(&self.address).then_some(self.address)
  }
}

pub(crate) fn active_window() -> Option<Window> {
  let result = Command::new("hyprctl")
    .args(["-j", "activewindow"])
    .output()
    .ok()?;
  if result.status.success() {
    serde_json::from_slice(&result.stdout).ok()
  } else {
    None
  }
}

fn address_is_valid(address: &str) -> bool {
  address != "0x0"
    && address.strip_prefix("0x").is_some_and(|digits| {
      !digits.is_empty()
        && digits.len() <= 16
        && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
        && digits.bytes().any(|byte| byte != b'0')
    })
}

fn read_snippets() -> Result<Vec<Snippet>, Box<dyn std::error::Error>> {
  let document = ConfigStore::from_environment()?.load_effective()?;
  match document
    .get("/snippets/items")
    .filter(|value| !value.is_null())
  {
    Some(value) => Ok(serde_json::from_value(value.clone())?),
    None => Ok(Vec::new()),
  }
}

/// Indices of the snippets with every term of the query in the name or content.
fn search(snippets: &[Snippet], query: &str) -> Vec<usize> {
  let query = gtk::glib::casefold(query);
  snippets
    .iter()
    .enumerate()
    .filter_map(|(index, snippet)| {
      let name = gtk::glib::casefold(&snippet.name);
      let content = gtk::glib::casefold(&snippet.content);
      query
        .split_whitespace()
        .all(|term| name.contains(term) || content.contains(term))
        .then_some(index)
    })
    .collect()
}

fn send(mut command: Command, content: &str) -> io::Result<()> {
  let mut tool = command
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()?;
  let written = tool
    .stdin
    .take()
    .ok_or_else(|| io::Error::other("no subprocess stdin"))?
    .write_all(content.as_bytes());
  let status = tool.wait()?;
  written?;
  if status.success() {
    Ok(())
  } else {
    Err(io::Error::other(status.to_string()))
  }
}

fn insertion_stamp() -> Option<(PathBuf, String)> {
  let root = env::var_os("ARGVUS_CACHE_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .or_else(|| {
      env::var_os("XDG_CACHE_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".cache")))
        .map(|cache| cache.join("argvus"))
    })?;
  let directory = root.join("hypr");
  fs::create_dir_all(&directory).ok()?;
  let path = directory.join("keyboard-layout-notify.suppress");
  let stamp = format!(
    "{}\n",
    SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs()
  );
  fs::write(&path, &stamp).ok()?;
  Some((path, stamp))
}

fn insert(content: &str, target: &str, picker: &str) -> Result<(), &'static str> {
  if !address_is_valid(target)
    || !address_is_valid(picker)
    || target == picker
    || active_window().is_none_or(|window| {
      window.address != picker || window.initial_class != "argvus-snippets-tui"
    })
  {
    return Err("error.snippet_focus");
  }
  crate::control_center::focus_window(target);
  for _ in 0..12 {
    if active_window().is_some_and(|window| window.address == target) {
      let stamp = insertion_stamp();
      let result = if active_window().is_some_and(|window| window.address == target) {
        let mut command = Command::new("wtype");
        command.arg("-");
        send(command, content).map_err(|_| "insert_error")
      } else {
        Err("error.snippet_focus")
      };
      if let Some((path, stamp)) = stamp {
        thread::sleep(Duration::from_secs(1));
        if fs::read_to_string(&path).ok().as_ref() == Some(&stamp) {
          let _ = fs::remove_file(path);
        }
      }
      if result.is_err() && active_window().is_some_and(|window| window.address == target) {
        crate::control_center::focus_window(picker);
      }
      return result;
    }
    thread::sleep(Duration::from_millis(25));
  }
  Err("error.snippet_focus")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
  Insert,
  Copy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
  List,
  Button(Action),
}

struct State {
  snippets: Vec<Snippet>,
  /// Addresses of the window that receives the text and of the picker. Without
  /// them the picker can only copy.
  dedicated: Option<(String, String)>,
  query: String,
  /// Snippet indices that match the query.
  results: Vec<usize>,
  /// Position of the selection in `results`.
  index: usize,
  focus: Focus,
  /// Catalog key of the error shown.
  status: Option<&'static str>,
  /// First result shown by the list.
  scroll: usize,
  delivery: Option<JoinHandle<Result<(), &'static str>>>,
}

impl State {
  fn new(snippets: Vec<Snippet>, dedicated: Option<(String, String)>) -> Self {
    Self {
      results: search(&snippets, ""),
      snippets,
      dedicated,
      query: String::new(),
      index: 0,
      focus: Focus::List,
      status: None,
      scroll: 0,
      delivery: None,
    }
  }

  fn selected(&self) -> Option<&Snippet> {
    let index = self.results.get(self.index)?;
    self.snippets.get(*index)
  }

  /// Buttons offered, in the order they are drawn.
  fn actions(&self) -> &'static [Action] {
    if self.dedicated.is_some() {
      &[Action::Insert, Action::Copy]
    } else {
      &[Action::Copy]
    }
  }

  /// What Enter runs: the focused button, or the first one from the list.
  fn enter_action(&self) -> Action {
    match self.focus {
      Focus::Button(action) => action,
      Focus::List => self.actions()[0],
    }
  }

  fn select(&mut self, index: usize) {
    self.index = index.min(self.results.len().saturating_sub(1));
  }

  fn move_selection(&mut self, step: isize) {
    self.select(self.index.saturating_add_signed(step));
  }

  /// Edits the query and searches again, keeping the selected snippet when it
  /// still matches.
  fn edit_query(&mut self, edit: impl FnOnce(&mut String)) {
    edit(&mut self.query);
    self.focus = Focus::List;
    let selected = self.results.get(self.index).copied();
    self.results = search(&self.snippets, &self.query);
    let position = self
      .results
      .iter()
      .position(|index| Some(*index) == selected);
    self.index = position.unwrap_or(0);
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
    let mut stops = vec![Focus::List];
    stops.extend(self.actions().iter().copied().map(Focus::Button));
    let current = stops
      .iter()
      .position(|stop| *stop == self.focus)
      .unwrap_or(0);
    let step = if is_backwards { stops.len() - 1 } else { 1 };
    self.focus = stops[(current + step) % stops.len()];
  }

  /// Moves between the buttons once one of them has the focus.
  fn step_button(&mut self, step: isize) {
    let Focus::Button(focused) = self.focus else {
      return;
    };
    let actions = self.actions();
    let current = actions
      .iter()
      .position(|action| *action == focused)
      .unwrap_or(0);
    let next = current.saturating_add_signed(step).min(actions.len() - 1);
    self.focus = Focus::Button(actions[next]);
  }

  /// Inserts or copies the selected snippet in the background, one at a time.
  fn deliver(&mut self, action: Action) {
    if self.delivery.is_some() {
      return;
    }
    let Some(content) = self.selected().map(|snippet| snippet.content.clone()) else {
      return;
    };
    let target = self.dedicated.clone().filter(|_| action == Action::Insert);
    self.delivery = Some(thread::spawn(move || {
      if let Some((target, picker)) = target {
        insert(&content, &target, &picker)
      } else {
        send(Command::new("wl-copy"), &content).map_err(|_| "error.copy")
      }
    }));
  }

  fn press(&mut self, key: KeyEvent) {
    self.status = None;
    match (key.code, key.modifiers) {
      (KeyCode::Up, _) => self.move_selection(-1),
      (KeyCode::Down, _) => self.move_selection(1),
      (KeyCode::BackTab, _) => self.cycle_focus(true),
      (KeyCode::Tab, modifiers) => self.cycle_focus(modifiers.contains(KeyModifiers::SHIFT)),
      (KeyCode::Left, _) => self.step_button(-1),
      (KeyCode::Right, _) => self.step_button(1),
      (KeyCode::Enter, _) => self.deliver(self.enter_action()),
      (KeyCode::Char('c'), KeyModifiers::CONTROL) => self.deliver(Action::Copy),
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
  fn point(&mut self, mouse: MouseEvent, regions: &Regions) -> bool {
    let position = Position::new(mouse.column, mouse.row);
    match mouse.kind {
      MouseEventKind::ScrollUp if regions.list.contains(position) => {
        self.move_selection(-WHEEL_STEP);
      }
      MouseEventKind::ScrollDown if regions.list.contains(position) => {
        self.move_selection(WHEEL_STEP);
      }
      MouseEventKind::Down(MouseButton::Left) => match regions.target(position) {
        Some(view::Target::Row(index)) => {
          self.focus = Focus::List;
          self.select(index);
        }
        Some(view::Target::Button(action)) => {
          self.focus = Focus::Button(action);
          self.deliver(action);
        }
        None => return false,
      },
      _ => return false,
    }
    self.status = None;
    true
  }
}

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
  let labels = view::Labels::new(&argvus_i18n::user_locale());
  let snippets = read_snippets()?;
  let dedicated = env::var("ARGVUS_SNIPPETS_TARGET")
    .ok()
    .filter(|target| address_is_valid(target))
    .zip(
      active_window()
        .filter(|window| window.initial_class == "argvus-snippets-tui")
        .and_then(Window::valid_address),
    );
  let mut state = State::new(snippets, dedicated);
  let mut theme = argvus_theme::LiveTheme::default();
  let mut regions = Regions::default();
  let mut is_dirty = true;
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    is_dirty |= theme.refresh();
    if let Some(finished) = state.delivery.take_if(|delivery| delivery.is_finished()) {
      match finished.join().unwrap_or(Err("error.copy")) {
        Ok(()) => return Ok(()),
        Err(error) => state.status = Some(error),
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
    if !event::poll(Duration::from_millis(100))? {
      continue;
    }
    // Input that arrives during a delivery is dropped, so it runs only once.
    let is_idle = state.delivery.is_none();
    match event::read()? {
      Event::Paste(text) if is_idle => {
        state.paste(&text);
        is_dirty = true;
      }
      Event::Key(key) if key.kind != KeyEventKind::Release && is_idle => {
        if key.code == KeyCode::Esc {
          return Ok(());
        }
        state.press(key);
        is_dirty = true;
      }
      Event::Mouse(mouse) if is_idle => is_dirty |= state.point(mouse, &regions),
      Event::Resize(_, _) => is_dirty = true,
      _ => {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn state(has_target: bool) -> State {
    let snippets = ["alpha", "beta", "gamma"]
      .map(|name| Snippet {
        name: name.into(),
        content: format!("{name} text"),
      })
      .into();
    State::new(
      snippets,
      has_target.then(|| ("0x1".to_owned(), "0x2".to_owned())),
    )
  }

  fn press(state: &mut State, code: KeyCode) {
    state.press(KeyEvent::new(code, KeyModifiers::NONE));
  }

  #[test]
  fn search_matches_names_and_content() {
    let snippets = [
      Snippet {
        name: "Café de teste".into(),
        content: "Olá, mundo".into(),
      },
      Snippet {
        name: "Other".into(),
        content: "text".into(),
      },
    ];
    assert_eq!(search(&snippets, ""), [0, 1]);
    assert_eq!(search(&snippets, "CAFÉ TESTE"), [0]);
    assert_eq!(search(&snippets, "OLÁ"), [0]);
    assert_eq!(search(&snippets, "café mundo"), [0]);
    assert!(search(&snippets, "café text").is_empty());
  }

  #[test]
  fn tab_goes_around_the_list_and_the_buttons() {
    let mut state = state(true);
    for (code, expected) in [
      (KeyCode::Tab, Focus::Button(Action::Insert)),
      (KeyCode::Tab, Focus::Button(Action::Copy)),
      (KeyCode::Tab, Focus::List),
      (KeyCode::BackTab, Focus::Button(Action::Copy)),
      (KeyCode::BackTab, Focus::Button(Action::Insert)),
      (KeyCode::BackTab, Focus::List),
    ] {
      press(&mut state, code);
      assert_eq!(state.focus, expected);
    }
  }

  #[test]
  fn enter_runs_the_focused_button_and_inserts_from_the_list() {
    let mut state = state(true);
    assert_eq!(state.enter_action(), Action::Insert);
    press(&mut state, KeyCode::Tab);
    press(&mut state, KeyCode::Right);
    assert_eq!(state.enter_action(), Action::Copy);
    press(&mut state, KeyCode::Right);
    assert_eq!(state.enter_action(), Action::Copy);
    press(&mut state, KeyCode::Left);
    assert_eq!(state.enter_action(), Action::Insert);
  }

  #[test]
  fn without_a_target_window_only_copy_is_reachable() {
    let mut state = state(false);
    assert_eq!(state.enter_action(), Action::Copy);
    press(&mut state, KeyCode::Tab);
    assert_eq!(state.focus, Focus::Button(Action::Copy));
    press(&mut state, KeyCode::Tab);
    assert_eq!(state.focus, Focus::List);
  }

  #[test]
  fn typing_returns_to_the_list_and_keeps_a_matching_selection() {
    let mut state = state(true);
    press(&mut state, KeyCode::Down);
    press(&mut state, KeyCode::Tab);
    press(&mut state, KeyCode::Char('b'));
    assert_eq!(state.focus, Focus::List);
    assert_eq!(state.selected().unwrap().name, "beta");
    press(&mut state, KeyCode::Backspace);
    assert_eq!((state.index, state.results.len()), (1, 3));
    state.paste("ga\nmma");
    assert_eq!(state.query, "gamma");
    assert_eq!(state.selected().unwrap().name, "gamma");
  }

  #[test]
  fn selection_stays_inside_the_results() {
    let mut state = state(true);
    press(&mut state, KeyCode::Up);
    assert_eq!(state.index, 0);
    state.move_selection(isize::MAX);
    assert_eq!(state.index, 2);
    state.paste("missing");
    press(&mut state, KeyCode::Down);
    press(&mut state, KeyCode::Tab);
    assert!(state.selected().is_none());
    assert_eq!(state.focus, Focus::List);
    press(&mut state, KeyCode::Enter);
    assert!(state.delivery.is_none());
  }

  #[test]
  fn invalid_focus_addresses_cannot_be_dispatched() {
    for value in ["", "0x0", "0x000", "0x1\"}", "0x00123456789abcdef1"] {
      assert!(!address_is_valid(value));
    }
    assert!(address_is_valid("0xAbCd1234"));
  }
}
