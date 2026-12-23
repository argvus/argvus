use super::*;
use crossterm::event::MouseButton;
use ratatui::layout::Rect;

fn records(lines: &[&str]) -> Vec<Record> {
  lines
    .iter()
    .map(|line| Record::parse(line.as_bytes()).unwrap())
    .collect()
}

pub(super) fn state(locale: &str, lines: &[&str]) -> State {
  let mut state = State::new(Lang::for_domain(locale, "clipboard"));
  state.replace_records(records(lines));
  state
}

fn sample() -> State {
  state("en-US", &["4\talpha", "3\tbeta", "2\tÇedilha", "1\tgamma"])
}

fn press(state: &mut State, code: KeyCode) -> bool {
  state.press(KeyEvent::new(code, KeyModifiers::NONE))
}

fn press_clear(state: &mut State) {
  state.press(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL));
}

/// A job that only ends when the test does.
fn idle_job() -> Job {
  thread::spawn(|| {
    thread::park_timeout(Duration::from_secs(60));
    Err("error.read")
  })
}

fn selected_id(state: &State) -> Option<u64> {
  state.selected().map(|record| record.id)
}

fn pointer(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
  MouseEvent {
    kind,
    column,
    row,
    modifiers: KeyModifiers::NONE,
  }
}

/// Regions whose list covers the first ten rows and columns.
fn list_regions() -> Regions {
  let mut regions = Regions::default();
  regions.list = Rect::new(0, 0, 10, 10);
  regions
}

#[test]
fn search_ignores_case_and_keeps_a_matching_selection() {
  let mut state = sample();
  press(&mut state, KeyCode::Down);
  press(&mut state, KeyCode::Char('B'));
  assert_eq!((state.results.len(), selected_id(&state)), (1, Some(3)));
  press(&mut state, KeyCode::Backspace);
  assert_eq!((state.results.len(), selected_id(&state)), (4, Some(3)));
  state.paste("çEDI\nlha ");
  assert_eq!(state.query, "çEDIlha ");
  assert_eq!(selected_id(&state), Some(2));
}

#[test]
fn search_matches_the_translated_kind_of_binary_entries() {
  let mut state = state("en-US", &["2\t[[ binary data 69 B png 5x6 ]]", "1\ttext"]);
  state.paste("image");
  assert_eq!((state.results.len(), selected_id(&state)), (1, Some(2)));
}

#[test]
fn selection_stays_inside_the_results() {
  let mut state = sample();
  press(&mut state, KeyCode::Up);
  assert_eq!(state.index, 0);
  state.move_selection(isize::MAX);
  assert_eq!(selected_id(&state), Some(1));
  state.paste("missing");
  press(&mut state, KeyCode::Down);
  assert!(state.selected().is_none());
  press(&mut state, KeyCode::Enter);
  assert!(state.job.is_none());
}

#[test]
fn selection_follows_the_entry_when_the_history_is_replaced() {
  let mut state = sample();
  press(&mut state, KeyCode::Down);
  let updated = records(&["5\tnew", "4\talpha", "3\tbeta"]);
  assert!(!state.finish(Ok(JobOutcome::Loaded(updated))));
  assert_eq!((state.index, selected_id(&state)), (2, Some(3)));
}

#[test]
fn clearing_needs_entries_and_no_running_job() {
  let mut empty = state("en-US", &[]);
  press_clear(&mut empty);
  assert!(empty.confirmation.is_none());

  let mut state = sample();
  state.job = Some(idle_job());
  press_clear(&mut state);
  assert!(state.confirmation.is_none());

  state.job = None;
  press_clear(&mut state);
  assert!(state.confirmation.is_some());
}

#[test]
fn enter_and_escape_on_a_fresh_confirmation_do_not_clear() {
  for code in [KeyCode::Enter, KeyCode::Esc] {
    let mut state = sample();
    press_clear(&mut state);
    assert!(!press(&mut state, code));
    assert!(state.confirmation.is_none() && state.job.is_none());
    assert_eq!(state.records.len(), 4);
  }
}

#[test]
fn confirmation_ignores_the_pointer_and_pasted_text() {
  let mut state = sample();
  press_clear(&mut state);
  let regions = list_regions();
  state.point(pointer(MouseEventKind::ScrollDown, 1, 1), &regions);
  state.paste("beta");
  assert_eq!((state.index, state.query.as_str()), (0, ""));
}

#[test]
fn wheel_moves_the_selection_only_over_the_list() {
  let mut state = sample();
  let regions = list_regions();
  state.point(pointer(MouseEventKind::ScrollDown, 20, 1), &regions);
  assert_eq!(state.index, 0);
  state.point(pointer(MouseEventKind::ScrollDown, 1, 1), &regions);
  assert_eq!(state.index, 3);
  state.point(pointer(MouseEventKind::ScrollUp, 1, 1), &regions);
  assert_eq!(state.index, 0);
}

#[test]
fn escape_closes_and_a_finished_copy_ends_the_picker() {
  let mut state = sample();
  assert!(press(&mut state, KeyCode::Esc));
  assert!(state.finish(Ok(JobOutcome::Copied)));
  assert!(!state.finish(Err("error.copy")));
  assert_eq!(state.status, Status::Failed("error.copy"));
}

#[test]
fn tab_goes_around_the_list_and_the_enabled_buttons() {
  let mut state = sample();
  let mut seen = Vec::new();
  for code in [KeyCode::Tab, KeyCode::Tab, KeyCode::Tab, KeyCode::BackTab] {
    press(&mut state, code);
    seen.push(state.focus);
  }
  assert_eq!(seen, [Focus::Copy, Focus::Clear, Focus::List, Focus::Clear]);
}

#[test]
fn tab_skips_buttons_that_are_unavailable() {
  let mut empty = state("en-US", &[]);
  press(&mut empty, KeyCode::Tab);
  assert_eq!(empty.focus, Focus::List);

  let mut busy = sample();
  busy.job = Some(idle_job());
  press(&mut busy, KeyCode::Tab);
  assert_eq!(busy.focus, Focus::List);
  busy.settle_focus();
  assert_eq!(busy.focus, Focus::List);
}

#[test]
fn arrows_move_between_the_buttons_only_when_one_has_the_focus() {
  let mut state = sample();
  press(&mut state, KeyCode::Right);
  assert_eq!(state.focus, Focus::List);
  press(&mut state, KeyCode::Tab);
  press(&mut state, KeyCode::Right);
  assert_eq!(state.focus, Focus::Clear);
  press(&mut state, KeyCode::Right);
  assert_eq!(state.focus, Focus::Clear);
  press(&mut state, KeyCode::Left);
  assert_eq!(state.focus, Focus::Copy);
}

#[test]
fn enter_runs_the_focused_button() {
  let mut state = sample();
  press(&mut state, KeyCode::Tab);
  press(&mut state, KeyCode::Tab);
  press(&mut state, KeyCode::Enter);
  assert!(state.confirmation.is_some());
  assert!(state.job.is_none());
  assert_eq!(state.records.len(), 4);

  // The fresh confirmation focuses Cancel, so Enter does not clear.
  press(&mut state, KeyCode::Enter);
  assert!(state.confirmation.is_none() && state.job.is_none());
}

#[test]
fn typing_returns_the_focus_to_the_list() {
  let mut state = sample();
  press(&mut state, KeyCode::Tab);
  press(&mut state, KeyCode::Char('a'));
  assert_eq!(state.focus, Focus::List);
}

#[test]
fn clicking_a_button_focuses_it() {
  let mut state = sample();
  let regions = Regions::with_target(Rect::new(0, 0, 5, 1), Target::Clear);
  state.point(
    pointer(MouseEventKind::Down(MouseButton::Left), 1, 0),
    &regions,
  );
  assert_eq!(state.focus, Focus::Clear);
  assert!(state.confirmation.is_some());
}
