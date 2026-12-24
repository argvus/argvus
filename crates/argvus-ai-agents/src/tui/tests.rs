use super::*;
use crate::{CATALOG, glyph, search_key};
use std::path::PathBuf;

/// The agents the menu offers on a complete installation.
pub(super) fn agents() -> Vec<Agent> {
  CATALOG
    .into_iter()
    .filter(|(id, ..)| !matches!(*id, "mind" | "prompt"))
    .map(|(id, name, _)| {
      let description = format!("About {name}");
      Agent {
        id,
        name,
        searchable: search_key(&format!("{name} {description} automação")),
        description,
        icon: PathBuf::new(),
        glyph: glyph(id),
      }
    })
    .collect()
}

fn press(state: &mut State, code: KeyCode) -> Request {
  state.press(KeyEvent::new(code, KeyModifiers::NONE))
}

fn type_text(state: &mut State, text: &str) {
  for character in text.chars() {
    assert_eq!(press(state, KeyCode::Char(character)), Request::None);
  }
}

fn selected_id(state: &State) -> Option<&'static str> {
  state.selected().map(|agent| agent.id)
}

#[test]
fn arrows_stay_inside_the_list_and_enter_launches_the_selection() {
  let agents = agents();
  let mut state = State::new(&agents, Mode::Launch);
  press(&mut state, KeyCode::Up);
  assert_eq!(selected_id(&state), Some("ferret"));
  for _ in 0..20 {
    press(&mut state, KeyCode::Down);
  }
  assert_eq!(selected_id(&state), Some("kimi"));
  assert_eq!(press(&mut state, KeyCode::Enter), Request::Run("kimi"));
  assert_eq!(state.status, Status::Running);
}

#[test]
fn input_is_ignored_while_an_agent_starts() {
  let agents = agents();
  let mut state = State::new(&agents, Mode::Launch);
  press(&mut state, KeyCode::Enter);
  for code in [KeyCode::Enter, KeyCode::Esc, KeyCode::Down] {
    assert_eq!(press(&mut state, code), Request::None);
  }
  state.paste("codex");
  assert!(state.query.is_empty());
  assert_eq!(selected_id(&state), Some("ferret"));
}

#[test]
fn search_covers_keywords_without_accents_and_keeps_the_selection() {
  let agents = agents();
  let mut state = State::new(&agents, Mode::Launch);
  press(&mut state, KeyCode::Down);
  press(&mut state, KeyCode::Down);
  assert_eq!(selected_id(&state), Some("codex"));
  type_text(&mut state, "AUTOMACAO open");
  assert_eq!(state.results.len(), 2);
  assert_eq!(selected_id(&state), Some("codex"));
  type_text(&mut state, "zzz");
  assert_eq!(selected_id(&state), None);
  assert_eq!(press(&mut state, KeyCode::Enter), Request::None);
  assert_eq!(state.status, Status::Idle);
  press(&mut state, KeyCode::Backspace);
  assert_eq!(state.query, "AUTOMACAO openzz");
  assert_eq!(press(&mut state, KeyCode::Esc), Request::Close);
}

#[test]
fn pasted_text_joins_the_query_without_control_characters() {
  let agents = agents();
  let mut state = State::new(&agents, Mode::Launch);
  state.paste("cur\nsor\t");
  assert_eq!(state.query, "cursor");
  assert_eq!(selected_id(&state), Some("cursor"));
}

#[test]
fn a_removal_runs_only_after_its_confirmation() {
  let agents = agents();
  let mut state = State::new(&agents, Mode::Uninstall);
  assert_eq!(press(&mut state, KeyCode::Enter), Request::None);
  assert_eq!(state.status, Status::Confirming);
  type_text(&mut state, "y");
  press(&mut state, KeyCode::Down);
  assert_eq!(
    (state.query.as_str(), selected_id(&state)),
    ("", Some("ferret"))
  );
  assert_eq!(press(&mut state, KeyCode::Esc), Request::None);
  assert_eq!(state.status, Status::Idle);
  press(&mut state, KeyCode::Enter);
  assert_eq!(press(&mut state, KeyCode::Enter), Request::Run("ferret"));
}

#[test]
fn the_next_key_dismisses_an_error() {
  let agents = agents();
  let mut state = State::new(&agents, Mode::Launch);
  state.status = Status::Failed;
  press(&mut state, KeyCode::Down);
  assert_eq!(state.status, Status::Idle);
  assert_eq!(selected_id(&state), Some("opencode"));
}

#[test]
fn every_agent_has_its_own_glyph() {
  let agents = agents();
  let glyphs: std::collections::HashSet<_> = agents.iter().map(|agent| agent.glyph).collect();
  assert_eq!(glyphs.len(), agents.len());
  assert!(!glyphs.contains(argvus_tui::icons::ROBOT));
}
