use super::*;
use crate::{catalog, state::History};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

const LOCALES: [&str; 18] = [
  "ar", "bn-BD", "de-DE", "en-US", "es-ES", "fr-FR", "hi-IN", "id-ID", "it-IT", "ja-JP", "ko-KR",
  "pt-BR", "pt-PT", "ru-RU", "tr-TR", "ur-PK", "vi-VN", "zh-CN",
];

fn state_in(locale: &str) -> State {
  State::new(catalog::load(locale).unwrap(), Ok(History::default()))
}

fn search(state: &mut State, query: &str) {
  state.query = query.into();
  state.refresh();
}

fn theme(name: &str) -> Theme {
  let mut theme = Theme::load_for_theme_name_and_accent(name, Some("#3070c0"));
  theme.rounded_corners = false;
  theme
}

fn labels(locale: &str) -> Labels {
  let [emoji, hints, launcher, settings] = ["emoji", "clipboard", "launcher", "control-center"]
    .map(|domain| Lang::for_domain(locale, domain));
  Labels {
    emoji,
    hints,
    launcher,
    settings,
  }
}

#[test]
fn only_the_button_that_enter_runs_is_filled_and_named() {
  let theme = theme("argvus-dark");
  let mut state = state_in("en-US");
  for (focus, filled, hint) in [
    (Focus::List, Target::Insert, " Enter  Insert"),
    (Focus::Insert, Target::Insert, " Enter  Insert"),
    (Focus::Copy, Target::Copy, " Enter  Copy"),
    (Focus::Favorite, Target::Favorite, " Enter  Favorite"),
  ] {
    state.focus = focus;
    let (buffer, regions) = render(&theme, &state, "en-US", (110, 28));
    for target in [Target::Insert, Target::Copy, Target::Favorite] {
      let area = target_area(&regions, target);
      let middle = Position::new(area.x + area.width / 2, area.y + 1);
      assert_eq!(
        buffer[middle].bg == theme.selected_background,
        target == filled,
        "{focus:?} {target:?}"
      );
    }
    let screen = text(&buffer);
    assert!(screen.contains(hint), "{screen}");
    assert!(screen.contains(" Tab  Buttons"), "{screen}");
  }
}

fn render(theme: &Theme, state: &State, locale: &str, size: (u16, u16)) -> (Buffer, Regions) {
  let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
  let mut regions = Regions::default();
  terminal
    .draw(|frame| regions = draw(frame, theme, state, labels(locale)))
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

fn text(buffer: &Buffer) -> String {
  text_in(buffer, buffer.area)
}

fn target_area(regions: &Regions, target: Target) -> Rect {
  let found = regions.targets.iter().find(|(_, other)| *other == target);
  found.unwrap_or_else(|| panic!("{target:?} is missing")).0
}

#[test]
fn default_window_shows_every_section_of_the_picker() {
  let state = state_in("en-US");
  let (buffer, regions) = render(&theme("argvus-dark"), &state, "en-US", (110, 28));
  let screen = text(&buffer);
  for expected in [
    " ARGVUS   Emoji",
    "Search by name or keyword",
    " Animals & Nature ",
    "│ Emojis",
    "│ Details",
    " › 😀",
    "grinning face with big eyes",
    "Unicode",
    "U+1F600",
    "Category  Smileys",
    "Keywords  cheerful · cheery",
    "↵ Insert",
    "Copy",
    "Favorite",
    " Ctrl+D  Favorite",
    " Esc  Close",
  ] {
    assert!(screen.contains(expected), "{expected:?} in\n{screen}");
  }
  assert_eq!(screen.matches('├').count(), 2);
  assert_eq!(regions.list.height, 10);
}

#[test]
fn rows_are_striped_and_the_selection_is_highlighted() {
  for name in ["argvus-dark", "argvus-light"] {
    let theme = theme(name);
    let mut state = state_in("en-US");
    let favorite = state.items[state.results[3]].sequence.clone();
    state.history.favorites.push(favorite);
    let (buffer, regions) = render(&theme, &state, "en-US", (110, 28));
    let row = |index| target_area(&regions, Target::Row(index));
    let background = |index| buffer[row(index).as_position()].bg;
    assert_eq!(background(0), theme.selected_background);
    assert_eq!(background(1), Color::Reset);
    assert_eq!(background(2), theme.surface);
    let marked = |index| {
      let mark = text_in(&buffer, target_area(&regions, Target::RowFavorite(index)));
      (
        mark.contains(icons::STAR_OUTLINE),
        mark.contains(icons::STAR),
      )
    };
    assert_eq!(marked(0), (true, false));
    assert_eq!(marked(1), (false, false));
    assert_eq!(marked(3), (false, true));
  }
}

#[test]
fn corners_follow_the_desktop_rounding() {
  let state = state_in("en-US");
  for (rounded, corner, other) in [(false, '┌', '╭'), (true, '╭', '┌')] {
    let mut theme = theme("argvus-dark");
    theme.rounded_corners = rounded;
    let screen = text(&render(&theme, &state, "en-US", (110, 28)).0);
    assert!(screen.contains(corner) && !screen.contains(other));
  }
}

#[test]
fn active_category_is_visible_in_every_locale_and_size() {
  let theme = theme("argvus-dark");
  for locale in LOCALES {
    let mut state = state_in(locale);
    for (category, key) in CATEGORIES.into_iter().enumerate() {
      state.open_category(category);
      for size in [(110, 28), (100, 25), (60, 30), (42, 16), (28, 12)] {
        let (buffer, regions) = render(&theme, &state, locale, size);
        let tab = target_area(&regions, Target::Category(category));
        let label = tr(labels(locale).emoji, key);
        let shown = display_width(label) + 2;
        assert_eq!(usize::from(tab.width), shown, "{locale} {label} {size:?}");
        assert_eq!(buffer[tab.as_position()].bg, theme.selected_background);
      }
    }
  }
}

#[test]
fn default_window_has_all_categories_in_portuguese_and_english() {
  let theme = theme("argvus-dark");
  for locale in ["pt-BR", "pt-PT", "en-US"] {
    // Kitty may round the grid down by one row and one column.
    for size in [(110, 28), (109, 27)] {
      let (_, regions) = render(&theme, &state_in(locale), locale, size);
      for category in 0..CATEGORIES.len() {
        target_area(&regions, Target::Category(category));
      }
    }
  }
}

#[test]
fn buttons_show_whole_labels_in_every_locale() {
  let theme = theme("argvus-dark");
  for locale in LOCALES {
    let (buffer, regions) = render(&theme, &state_in(locale), locale, (110, 28));
    for (target, key) in [
      (Target::Insert, "insert"),
      (Target::Copy, "copy"),
      (Target::Favorite, "favorite"),
    ] {
      let button = text_in(&buffer, target_area(&regions, target));
      assert!(!button.contains('…'), "{locale} {key}: {button}");
    }
  }
}

#[test]
fn clicks_reach_what_is_drawn() {
  let mut state = state_in("en-US");
  state.select(40);
  let (buffer, regions) = render(&theme("argvus-dark"), &state, "en-US", (110, 28));
  assert_eq!(regions.scroll, 31);
  for index in 31..41 {
    let row = target_area(&regions, Target::Row(index));
    let name = &state.items[state.results[index]].name;
    assert!(text_in(&buffer, row).contains(name.as_str()));
    let left = Position::new(row.x + 5, row.y);
    let right = Position::new(row.right() - 2, row.y);
    assert_eq!(regions.target(left), Some(Target::Row(index)));
    assert_eq!(regions.target(right), Some(Target::RowFavorite(index)));
  }
  let copy = target_area(&regions, Target::Copy);
  assert!(text_in(&buffer, copy).contains("Copy"));
  assert_eq!(regions.target(Position::new(0, 0)), None);
}

#[test]
fn small_terminals_keep_the_list_and_the_selection() {
  let theme = theme("argvus-dark");
  let state = state_in("en-US");
  for size in [(100, 25), (80, 19), (60, 40), (42, 16), (28, 12)] {
    let (buffer, regions) = render(&theme, &state, "en-US", size);
    let screen = text(&buffer);
    assert!(regions.list.height >= 1, "{size:?}\n{screen}");
    assert!(screen.contains(" › 😀"), "{size:?}\n{screen}");
    assert!(screen.contains("Navigate"), "{size:?}\n{screen}");
  }
  let (buffer, regions) = render(&theme, &state, "en-US", (27, 12));
  assert!(regions.targets.is_empty());
  assert!(!text(&buffer).contains("ARGVUS"));
}

#[test]
fn empty_results_have_a_message_and_no_actions() {
  let mut state = state_in("en-US");
  search(&mut state, "zzzzzz");
  let (buffer, regions) = render(&theme("argvus-dark"), &state, "en-US", (110, 28));
  let screen = text(&buffer);
  assert!(screen.contains("No emojis found"));
  assert!(screen.contains("zzzzzz▌"));
  assert!(!screen.contains("↵ Insert"));
  assert!(
    regions
      .targets
      .iter()
      .all(|(_, target)| matches!(target, Target::Category(_)))
  );
}

#[test]
fn long_queries_show_their_end() {
  let mut state = state_in("en-US");
  search(&mut state, &format!("{}end", "x".repeat(200)));
  let screen = text(&render(&theme("argvus-dark"), &state, "en-US", (110, 28)).0);
  assert!(screen.contains("xend▌"));
}

#[test]
fn details_show_the_skin_tone_and_the_status() {
  let mut state = state_in("en-US");
  search(&mut state, "thumbs up");
  state.variant = 2;
  state.status = "focus_error";
  let screen = text(&render(&theme("argvus-dark"), &state, "en-US", (110, 28)).0);
  assert!(screen.contains("3/6"), "{screen}");
  assert!(screen.contains("U+1F44D U+1F3FC"), "{screen}");
  assert!(screen.contains("Original window unavailable."), "{screen}");
}

#[test]
fn every_emoji_keeps_its_fields_inside_the_details() {
  let theme = theme("argvus-dark");
  let mut state = state_in("pt-BR");
  let mut shortened = 0;
  for index in (0..state.results.len()).step_by(25) {
    state.select(index);
    let screen = text(&render(&theme, &state, "pt-BR", (110, 28)).0);
    assert!(screen.contains("Palavras-chave"), "{screen}");
    assert!(screen.contains("↵ Inserir"), "{screen}");
    shortened += usize::from(screen.contains('…'));
  }
  assert!(shortened > 0);
}
