use super::*;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, style::Color};

const LOCALES: [&str; 18] = [
  "ar", "bn-BD", "de-DE", "en-US", "es-ES", "fr-FR", "hi-IN", "id-ID", "it-IT", "ja-JP", "ko-KR",
  "pt-BR", "pt-PT", "ru-RU", "tr-TR", "ur-PK", "vi-VN", "zh-CN",
];
/// Grid close to the one of the 1060 by 700 window.
const WINDOW: (u16, u16) = (100, 30);

fn state(count: usize, has_target: bool) -> State {
  let snippets = (1..=count)
    .map(|number| Snippet {
      name: format!("Name {number}"),
      content: format!("first line {number}\n\tsecond line"),
    })
    .collect();
  let dedicated = has_target.then(|| ("0x1".to_owned(), "0x2".to_owned()));
  State::new(snippets, dedicated)
}

fn theme(name: &str) -> Theme {
  let mut theme = Theme::load_for_theme_name_and_accent(name, Some("#3070c0"));
  theme.rounded_corners = false;
  theme
}

fn render(theme: &Theme, state: &State, locale: &str, size: (u16, u16)) -> (Buffer, Regions) {
  let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
  let mut regions = Regions::default();
  terminal
    .draw(|frame| regions = draw(frame, theme, state, Labels::new(locale)))
    .unwrap();
  (terminal.backend().buffer().clone(), regions)
}

fn text_in(buffer: &Buffer, area: Rect) -> String {
  area
    .rows()
    .map(|row| {
      let cells = row.positions().map(|position| buffer[position].symbol());
      cells.collect::<String>() + "\n"
    })
    .collect()
}

fn screen(state: &State, size: (u16, u16)) -> String {
  let (buffer, _) = render(&theme("argvus-dark"), state, "en-US", size);
  text_in(&buffer, buffer.area)
}

fn target_area(regions: &Regions, target: Target) -> Rect {
  let found = regions.targets.iter().find(|(_, other)| *other == target);
  found.unwrap_or_else(|| panic!("{target:?} is missing")).0
}

#[test]
fn default_window_shows_every_section() {
  let screen = screen(&state(2, true), WINDOW);
  for expected in [
    " ARGVUS   Snippets",
    "│ Snippets",
    "│ Preview",
    "Name 2",
    "first line 1",
    "    second line",
    "2 snippets",
    "↵ Insert",
    " Tab  Buttons",
    " Enter  Insert",
    " Ctrl+C  Copy",
    " Esc  Close",
  ] {
    assert!(screen.contains(expected), "{expected:?} in\n{screen}");
  }
}

#[test]
fn search_hint_is_a_caption_above_the_field() {
  let mut state = state(1, true);
  state.edit_query(|query| query.push_str("name"));
  let screen = screen(&state, WINDOW);
  let row_of = |text: &str| screen.lines().position(|line| line.contains(text)).unwrap();
  let caption = row_of("Search snippets by name or content");
  assert_eq!(row_of(icons::SEARCH), caption + 2);
  assert!(screen.lines().nth(caption + 2).unwrap().contains("name▌"));
}

#[test]
fn long_lines_wrap_between_words_and_keep_the_spaces() {
  let mut state = state(1, true);
  state.snippets[0].content = format!("two  spaces\n{}ending", "word ".repeat(12));
  let screen = screen(&state, WINDOW);
  assert!(screen.contains("two  spaces"), "{screen}");
  assert!(screen.contains("ending"), "{screen}");
}

#[test]
fn counter_uses_the_singular_for_one_snippet() {
  let screen = screen(&state(1, true), WINDOW);
  assert!(screen.contains("1 snippet "), "{screen}");
}

#[test]
fn enter_button_is_filled_and_the_content_uses_the_surface() {
  for name in ["argvus-dark", "argvus-light"] {
    let theme = theme(name);
    let mut state = state(2, true);
    let background = |state: &State, target| {
      let (buffer, regions) = render(&theme, state, "en-US", WINDOW);
      let area = target_area(&regions, target);
      buffer[(area.x + 1, area.y + area.height / 2)].bg
    };
    let insert = Target::Button(Action::Insert);
    let copy = Target::Button(Action::Copy);
    assert_eq!(
      background(&state, Target::Row(0)),
      theme.selected_background
    );
    assert_eq!(background(&state, Target::Row(1)), Color::Reset);
    assert_eq!(background(&state, insert), theme.selected_background);
    assert_eq!(background(&state, copy), Color::Reset);
    state.focus = Focus::Button(Action::Copy);
    assert_eq!(background(&state, insert), Color::Reset);
    assert_eq!(background(&state, copy), theme.selected_background);

    let (buffer, _) = render(&theme, &state, "en-US", WINDOW);
    let content = buffer
      .area
      .positions()
      .find(|position| {
        let row = Rect::new(position.x, position.y, 10, 1).intersection(buffer.area);
        text_in(&buffer, row).starts_with("first line")
      })
      .unwrap();
    assert_eq!(buffer[content].bg, theme.surface);
  }
}

#[test]
fn only_the_focused_button_is_marked() {
  let mut state = state(1, true);
  assert!(!screen(&state, WINDOW).contains("Insert ‹"));
  state.focus = Focus::Button(Action::Insert);
  assert!(screen(&state, WINDOW).contains("› ↵ Insert ‹"));
}

#[test]
fn without_a_target_window_only_copy_is_offered() {
  let screen = screen(&state(1, false), WINDOW);
  assert!(!screen.contains("Insert"), "{screen}");
  assert!(!screen.contains("Ctrl+C"), "{screen}");
  assert!(screen.contains(" Enter  Copy"), "{screen}");
}

#[test]
fn clicks_reach_what_is_drawn() {
  let (buffer, regions) = render(&theme("argvus-dark"), &state(3, true), "en-US", WINDOW);
  for (target, label) in [
    (Target::Row(2), "Name 3"),
    (Target::Button(Action::Insert), "Insert"),
    (Target::Button(Action::Copy), "Copy"),
  ] {
    let area = target_area(&regions, target);
    assert!(text_in(&buffer, area).contains(label), "{target:?}");
    assert_eq!(regions.target(area.as_position()), Some(target));
  }
}

#[test]
fn empty_lists_explain_why_and_have_no_buttons() {
  assert!(screen(&state(0, true), WINDOW).contains("No snippets saved yet."));
  let mut state = state(2, true);
  state.edit_query(|query| query.push_str("missing"));
  let (buffer, regions) = render(&theme("argvus-dark"), &state, "en-US", WINDOW);
  assert!(text_in(&buffer, buffer.area).contains("No matching entries."));
  assert!(regions.targets.is_empty());
}

#[test]
fn errors_are_shown_in_the_preview() {
  let mut state = state(1, true);
  for (key, message) in [
    ("error.copy", "Could not copy"),
    ("insert_error", "Insertion failed"),
    ("error.snippet_focus", "The original window"),
  ] {
    state.status = Some(key);
    assert!(screen(&state, WINDOW).contains(message), "{key}");
  }
}

#[test]
fn corners_follow_the_desktop_rounding() {
  for (rounded_corners, corner) in [(false, "┌"), (true, "╭")] {
    let mut theme = theme("argvus-dark");
    theme.rounded_corners = rounded_corners;
    let (buffer, _) = render(&theme, &state(1, true), "en-US", WINDOW);
    assert!(text_in(&buffer, buffer.area).contains(corner));
  }
}

#[test]
fn every_size_draws_and_keeps_the_selection_visible() {
  let mut state = state(40, true);
  state.move_selection(25);
  let theme = theme("argvus-dark");
  for width in [1, 27, 28, 42, 60, 77, 78, 79, 100, 160] {
    for height in 1..=40 {
      let (_, regions) = render(&theme, &state, "en-US", (width, height));
      if width >= MIN_FRAME.0 && height >= MIN_FRAME.1 {
        target_area(&regions, Target::Row(25));
      }
    }
  }
}

#[test]
fn every_locale_fits_the_window() {
  for locale in LOCALES {
    let labels = Labels::new(locale);
    let (buffer, regions) = render(&theme("argvus-dark"), &state(2, true), locale, WINDOW);
    for action in [Action::Insert, Action::Copy] {
      let area = target_area(&regions, Target::Button(action));
      assert!(!text_in(&buffer, area).contains('…'), "{locale} {action:?}");
      assert!(!labels.action(action).is_empty());
    }
    assert!(labels.count(7).contains('7'), "{locale}");
    for key in ["snippets.search", "universal.buttons"] {
      assert_ne!(tr(labels.launcher, key), key, "{locale}");
    }
    let hints = hints_width(&key_hints(&state(1, true), labels));
    assert!(hints <= usize::from(WINDOW.0) - 4, "{locale}: {hints}");
  }
}

#[test]
fn list_scrolls_only_when_the_selection_leaves_it() {
  assert_eq!(first_visible(0, 7, 8, 100), 0);
  assert_eq!(first_visible(0, 8, 8, 100), 1);
  assert_eq!(first_visible(5, 2, 8, 100), 2);
  assert_eq!(first_visible(90, 0, 8, 3), 0);
}
