use super::super::{Request, tests::agents};
use super::*;
use crate::Agent;
use argvus_tui::icons;
use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, style::Color};
use std::{fs, path::Path};

const LOCALES: [&str; 18] = [
  "ar", "bn-BD", "de-DE", "en-US", "es-ES", "fr-FR", "hi-IN", "id-ID", "it-IT", "ja-JP", "ko-KR",
  "pt-BR", "pt-PT", "ru-RU", "tr-TR", "ur-PK", "vi-VN", "zh-CN",
];
/// Grid close to the one of the default window.
const WINDOW: (u16, u16) = (100, 30);
/// The `ai` catalog belongs to another package, so the tests bring their own.
const CATALOG: &str = r#"{
  "title": "AI agents",
  "empty": "No AI agents available",
  "menu_error": "Could not open the menu",
  "no_managed_agents": "Nothing to uninstall",
  "uninstall_title": "Uninstall an agent",
  "confirm_uninstall": "Confirm uninstall",
  "cancel": "Cancel",
  "selector.search": "Search AI agents…",
  "selector.no_matches": "No agents match",
  "selector.count": "Results: {count}",
  "selector.agents.one": "{count} agent",
  "selector.agents.other": "{count} agents"
}"#;

fn catalog(locale: &str, content: &str) -> I18n {
  let root = tempfile::tempdir().unwrap();
  for name in ["en-US", locale] {
    let directory = root.path().join(name);
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("ai.json"), content).unwrap();
  }
  I18n::from_locale(Path::new(root.path()), locale, "ai").unwrap()
}

fn theme(name: &str) -> Theme {
  let mut theme = Theme::load_for_theme_name_and_accent(name, Some("#3070c0"));
  theme.rounded_corners = false;
  theme
}

fn render(theme: &Theme, state: &State, ai: &I18n, size: (u16, u16)) -> (Buffer, Regions) {
  let labels = Labels::new(ai, state.mode);
  let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
  let mut regions = Regions::default();
  terminal
    .draw(|frame| regions = draw(frame, theme, state, &labels))
    .unwrap();
  (terminal.backend().buffer().clone(), regions)
}

fn screen(state: &State, size: (u16, u16)) -> String {
  let ai = catalog("en-US", CATALOG);
  text_of(&render(&theme("argvus-dark"), state, &ai, size).0)
}

fn text_of(buffer: &Buffer) -> String {
  buffer
    .area
    .rows()
    .map(|row| {
      let cells = row.positions().map(|position| buffer[position].symbol());
      cells.collect::<String>() + "\n"
    })
    .collect()
}

fn assert_shows(screen: &str, expected: &[&str]) {
  for text in expected {
    assert!(screen.contains(text), "{text:?} in\n{screen}");
  }
}

fn mouse(kind: MouseEventKind, area: Rect) -> MouseEvent {
  MouseEvent {
    kind,
    column: area.x + area.width / 2,
    row: area.y + area.height / 2,
    modifiers: KeyModifiers::NONE,
  }
}

const CLICK: MouseEventKind = MouseEventKind::Down(MouseButton::Left);

#[test]
fn default_window_shows_every_section_and_agent() {
  let agents = agents();
  let screen = screen(&State::new(&agents, Mode::Launch), WINDOW);
  assert_shows(
    &screen,
    &[
      " ARGVUS   AI agents",
      "│ AI agents",
      "│ Details",
      "Search AI agents…",
      "▌",
      "│ About ARGVUS Ferret",
      "10 agents",
      " ↑↓  Navigate",
      " Enter  Run",
      " Esc  Close",
    ],
  );
  assert_shows(&screen, &[&format!(" › {}  ARGVUS Ferret", icons::PAW)]);
  // The tab bar of some terminals takes one row.
  let shorter = self::screen(&State::new(&agents, Mode::Launch), (WINDOW.0, WINDOW.1 - 1));
  for agent in &agents {
    let row = format!("{}  {}", agent.glyph, agent.name);
    assert_shows(&screen, &[&row]);
    assert_shows(&shorter, &[&row]);
  }
}

#[test]
fn rows_alternate_and_the_selection_fills_the_whole_row() {
  let agents = agents();
  let ai = catalog("en-US", CATALOG);
  for name in ["argvus-dark", "argvus-light"] {
    let theme = theme(name);
    let state = State::new(&agents, Mode::Launch);
    let (buffer, regions) = render(&theme, &state, &ai, WINDOW);
    let expected = [
      theme.selected_background,
      Color::Reset,
      theme.surface,
      Color::Reset,
    ];
    for (index, color) in expected.into_iter().enumerate() {
      let row = regions.area_of(Target::Row(index)).unwrap();
      assert_eq!(row.width, regions.list.width);
      assert!(
        row.positions().all(|cell| buffer[cell].bg == color),
        "row {index} of {name}"
      );
    }
    let run = regions.area_of(Target::Run).unwrap();
    let middle = Position::new(run.x, run.y + run.height / 2);
    assert_eq!(buffer[middle].bg, theme.selected_background);
  }
}

#[test]
fn counter_follows_the_search_and_old_catalogs() {
  let agents = agents();
  let mut state = State::new(&agents, Mode::Launch);
  state.paste("cursor");
  assert_shows(&screen(&state, WINDOW), &["1 agent "]);
  state.paste("zzz");
  assert_shows(&screen(&state, WINDOW), &["0 agents", "No agents match"]);

  let old = catalog("en-US", r#"{"selector.count": "Results: {count}"}"#);
  let state = State::new(&agents, Mode::Launch);
  let (buffer, _) = render(&theme("argvus-dark"), &state, &old, WINDOW);
  assert_shows(&text_of(&buffer), &["Results: 10"]);
}

#[test]
fn empty_lists_explain_themselves_and_offer_no_button() {
  let ai = catalog("en-US", CATALOG);
  for (mode, message) in [
    (Mode::Launch, "No AI agents available"),
    (Mode::Uninstall, "Nothing to uninstall"),
  ] {
    let (buffer, regions) = render(&theme("argvus-dark"), &State::new(&[], mode), &ai, WINDOW);
    assert_shows(&text_of(&buffer), &[message]);
    assert!(regions.area_of(Target::Run).is_none());
  }
}

#[test]
fn status_is_shown_beside_the_agent() {
  let agents = agents();
  let mut state = State::new(&agents, Mode::Launch);
  state.status = Status::Failed;
  assert_shows(
    &screen(&state, WINDOW),
    &["Could not open the menu", "About ARGVUS Ferret"],
  );
  state.status = Status::Running;
  let ai = catalog("en-US", CATALOG);
  let (buffer, regions) = render(&theme("argvus-dark"), &state, &ai, WINDOW);
  let loading = tr(Lang::for_domain("en-US", "clipboard"), "loading");
  assert_shows(&text_of(&buffer), &[loading]);
  assert!(regions.area_of(Target::Run).is_none());
}

#[test]
fn clicks_select_and_run_and_the_wheel_moves() {
  let agents = agents();
  let ai = catalog("en-US", CATALOG);
  let theme = theme("argvus-dark");
  let mut state = State::new(&agents, Mode::Launch);
  let (_, regions) = render(&theme, &state, &ai, WINDOW);
  let row = regions.area_of(Target::Row(2)).unwrap();
  assert_eq!(state.point(mouse(CLICK, row), &regions), Request::None);
  assert_eq!(state.index, 2);
  state.point(mouse(MouseEventKind::ScrollDown, row), &regions);
  assert_eq!(state.index, 5);
  state.point(mouse(MouseEventKind::ScrollUp, row), &regions);
  assert_eq!(state.index, 2);
  let run = regions.area_of(Target::Run).unwrap();
  assert_eq!(
    state.point(mouse(CLICK, run), &regions),
    Request::Run("codex")
  );
}

#[test]
fn a_double_click_on_uninstall_cancels_the_confirmation() {
  let agents = agents();
  let ai = catalog("en-US", CATALOG);
  let theme = theme("argvus-dark");
  for size in (12..40).flat_map(|height| [(28, height), (100, height)]) {
    let mut state = State::new(&agents, Mode::Uninstall);
    let (_, regions) = render(&theme, &state, &ai, size);
    let Some(button) = regions.area_of(Target::Run) else {
      continue;
    };
    let click = mouse(CLICK, button);
    assert_eq!(state.point(click, &regions), Request::None);
    let (buffer, regions) = render(&theme, &state, &ai, size);
    assert_shows(&text_of(&buffer), &["Cancel"]);
    // The list does not react while the confirmation is open.
    if let Some(row) = regions.area_of(Target::Row(1)) {
      state.point(mouse(CLICK, row), &regions);
      assert_eq!((state.index, state.status), (0, Status::Confirming));
    }
    let confirm = mouse(CLICK, regions.area_of(Target::Run).unwrap());
    assert_eq!(state.point(click, &regions), Request::None, "{size:?}");
    assert_eq!(state.status, Status::Idle, "{size:?}");
    state.status = Status::Confirming;
    assert_eq!(state.point(confirm, &regions), Request::Run("ferret"));
  }
}

#[test]
fn every_size_locale_and_status_draws_the_selected_agent() {
  let agents: Vec<Agent> = agents();
  let theme = theme("argvus-dark");
  for locale in LOCALES {
    let ai = catalog(locale, CATALOG);
    for mode in [Mode::Launch, Mode::Uninstall] {
      for status in [
        Status::Idle,
        Status::Confirming,
        Status::Running,
        Status::Failed,
      ] {
        for size in [(1, 1), (28, 12), (40, 16), (76, 19), (80, 24), (200, 60)] {
          let mut state = State::new(&agents, mode);
          state.index = agents.len() - 1;
          state.status = status;
          let (buffer, regions) = render(&theme, &state, &ai, size);
          if size.0 >= MIN_FRAME.0 {
            assert_shows(&text_of(&buffer), &["Kimi Code"]);
            assert!(regions.area_of(Target::Row(state.index)).is_some());
          }
        }
      }
    }
  }
}
