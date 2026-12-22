use super::*;
use ratatui::layout::Rect;

pub(super) fn picker(titles: &[&str]) -> SearchPicker {
  let labels = Labels {
    title: "Servers".into(),
    search: "Search by name".into(),
    details: "Details".into(),
    empty: "Nothing configured".into(),
    no_results: "No matches".into(),
    too_small: "Too small".into(),
    navigate: "Navigate".into(),
    buttons: "Buttons".into(),
    close: "Close".into(),
  };
  let entries = titles
    .iter()
    .map(|title| Entry {
      title: (*title).into(),
      details: vec![("Address".into(), format!("{title}.example"))],
    })
    .collect();
  let action = |label: &str| Action {
    icon: "↵",
    label: label.into(),
  };
  SearchPicker {
    labels,
    icon: "*",
    entries,
    actions: vec![action("Connect"), action("Copy")],
  }
}

fn state() -> State {
  State::new(picker(&["alpha", "beta", "gamma"]))
}

fn press(state: &mut State, code: KeyCode) -> Option<Choice> {
  state.press(KeyEvent::new(code, KeyModifiers::NONE))
}

fn mouse(kind: MouseEventKind) -> MouseEvent {
  MouseEvent {
    kind,
    column: 1,
    row: 1,
    modifiers: KeyModifiers::NONE,
  }
}

#[test]
fn search_matches_titles_and_detail_values_but_not_labels() {
  let entries = picker(&["Café", "other"]).entries;
  assert_eq!(search(&entries, ""), [0, 1]);
  assert_eq!(search(&entries, "CAFÉ exam"), [0]);
  assert_eq!(search(&entries, "other.example"), [1]);
  assert!(search(&entries, "address").is_empty());
}

#[test]
fn tab_goes_around_the_list_and_the_buttons() {
  let mut state = state();
  for (code, expected) in [
    (KeyCode::Tab, Focus::Button(0)),
    (KeyCode::Tab, Focus::Button(1)),
    (KeyCode::Tab, Focus::List),
    (KeyCode::BackTab, Focus::Button(1)),
    (KeyCode::Right, Focus::Button(1)),
    (KeyCode::Left, Focus::Button(0)),
  ] {
    assert_eq!(press(&mut state, code), None);
    assert_eq!(state.focus, expected);
  }
}

#[test]
fn enter_returns_the_entry_position_in_the_whole_list() {
  let mut state = state();
  state.paste("gam\nma");
  assert_eq!(state.query, "gamma");
  let choice = |action| Some(Choice { entry: 2, action });
  assert_eq!(press(&mut state, KeyCode::Enter), choice(0));
  press(&mut state, KeyCode::BackTab);
  assert_eq!(press(&mut state, KeyCode::Enter), choice(1));
}

#[test]
fn without_results_nothing_can_be_chosen() {
  let mut state = state();
  state.paste("missing");
  press(&mut state, KeyCode::Tab);
  assert_eq!(state.focus, Focus::List);
  assert_eq!(press(&mut state, KeyCode::Enter), None);
  let mut empty = State::new(picker(&[]));
  press(&mut empty, KeyCode::Down);
  assert_eq!(press(&mut empty, KeyCode::Enter), None);
}

#[test]
fn typing_keeps_a_matching_selection_and_returns_to_the_list() {
  let mut state = state();
  press(&mut state, KeyCode::Down);
  press(&mut state, KeyCode::Tab);
  press(&mut state, KeyCode::Char('b'));
  assert_eq!(state.focus, Focus::List);
  assert_eq!(state.selected().unwrap().title, "beta");
  press(&mut state, KeyCode::Backspace);
  assert_eq!((state.index, state.results.len()), (1, 3));
}

#[test]
fn clicks_select_rows_and_run_buttons() {
  let area = Rect::new(0, 0, 5, 3);
  let click = mouse(MouseEventKind::Down(MouseButton::Left));
  let mut state = state();
  let row = Regions::with_target(area, Target::Row(1));
  assert_eq!(state.point(click, &row), None);
  assert_eq!(state.index, 1);
  let button = Regions::with_target(area, Target::Button(1));
  let expected = Choice {
    entry: 1,
    action: 1,
  };
  assert_eq!(state.point(click, &button), Some(expected));
  let mut list = Regions::default();
  list.list = area;
  state.point(mouse(MouseEventKind::ScrollDown), &list);
  assert_eq!(state.index, 2);
}
