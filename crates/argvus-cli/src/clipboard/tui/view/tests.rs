use super::super::Focus;
use super::super::tests::state;
use super::*;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, style::Color};

const LOCALES: [&str; 18] = [
  "ar", "bn-BD", "de-DE", "en-US", "es-ES", "fr-FR", "hi-IN", "id-ID", "it-IT", "ja-JP", "ko-KR",
  "pt-BR", "pt-PT", "ru-RU", "tr-TR", "ur-PK", "vi-VN", "zh-CN",
];
/// Grid close to the one of the default window.
const WINDOW: (u16, u16) = (100, 30);
const HISTORY: [&str; 4] = [
  "4\t/home/user/Projects/github/organizations/argvus/misc/workflow/.tools",
  "3\thttps://example.org",
  "2\t[[ binary data 69 B png 5x6 ]]",
  "1\tlast entry",
];

fn theme(name: &str) -> Theme {
  let mut theme = Theme::load_for_theme_name_and_accent(name, Some("#3070c0"));
  theme.rounded_corners = false;
  theme
}

fn render(theme: &Theme, state: &State, size: (u16, u16)) -> (Buffer, Regions) {
  let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
  let mut regions = Regions::default();
  terminal
    .draw(|frame| regions = draw(frame, theme, state, Labels::new(state.lang)))
    .unwrap();
  (terminal.backend().buffer().clone(), regions)
}

fn screen(state: &State, size: (u16, u16)) -> String {
  text_of(&render(&theme("argvus-dark"), state, size).0)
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

fn area_of(regions: &Regions, target: Target) -> Option<Rect> {
  let found = regions.targets.iter().find(|(_, other)| *other == target);
  found.map(|(area, _)| *area)
}

#[test]
fn default_window_shows_every_section() {
  let screen = screen(&state("en-US", &HISTORY), WINDOW);
  for expected in [
    " ARGVUS   Clipboard",
    "Search clipboard history…",
    "▌",
    "│ Clipboard history",
    "│ Preview",
    "Type",
    "Content",
    " › Text",
    "https://example.org",
    "69 B png 5x6",
    "↵ Copy",
    "│  Clear history │",
    " Enter  Copy",
    " Ctrl+D  Clear history",
    " Esc  Close",
  ] {
    assert!(screen.contains(expected), "{expected:?} in\n{screen}");
  }
}

#[test]
fn rows_alternate_and_the_selection_fills_the_whole_row() {
  for name in ["argvus-dark", "argvus-light"] {
    let theme = theme(name);
    let (buffer, regions) = render(&theme, &state("en-US", &HISTORY), WINDOW);
    let row_background = |index| {
      let row = area_of(&regions, Target::Row(index)).unwrap();
      assert_eq!(row.width, regions.list.width);
      let colors: Vec<_> = row.positions().map(|cell| buffer[cell].bg).collect();
      assert!(
        colors.iter().all(|color| *color == colors[0]),
        "row {index}"
      );
      colors[0]
    };
    assert_eq!(row_background(0), theme.selected_background);
    assert_eq!(row_background(1), theme.surface);
    assert_eq!(row_background(2), Color::Reset);
    assert_eq!(row_background(3), theme.surface);
  }
}

#[test]
fn table_header_is_aligned_with_the_rows() {
  let (buffer, regions) = render(
    &theme("argvus-dark"),
    &state("en-US", &["1\tXentry"]),
    WINDOW,
  );
  let column_of = |row: u16, symbol: &str| {
    regions
      .list
      .columns()
      .map(|column| column.x)
      .find(|x| buffer[(*x, row)].symbol() == symbol)
  };
  let first = regions.list.y;
  assert_eq!(column_of(first - 1, "T"), column_of(first, "T"));
  assert_eq!(column_of(first - 1, "C"), column_of(first, "X"));
}

#[test]
fn buttons_fill_the_preview_and_the_clear_label_is_a_warning() {
  let theme = theme("argvus-dark");
  let (buffer, regions) = render(&theme, &state("en-US", &HISTORY), WINDOW);
  let copy = area_of(&regions, Target::Copy).unwrap();
  let clear = area_of(&regions, Target::Clear).unwrap();
  assert_eq!((copy.y, copy.height), (clear.y, 3));
  assert!(copy.width.abs_diff(clear.width) <= 1);
  assert_eq!(clear.x, copy.right() + BUTTON_GAP);
  assert_eq!(buffer[(copy.x, copy.y + 1)].bg, theme.selected_background);
  assert_eq!(buffer[(clear.x, clear.y)].fg, theme.accent);
  let label = clear
    .positions()
    .find(|cell| buffer[*cell].symbol() == "C")
    .unwrap();
  assert_eq!(buffer[label].fg, theme.warning);
}

#[test]
fn unavailable_buttons_cannot_be_clicked() {
  let (_, regions) = render(&theme("argvus-dark"), &state("en-US", &[]), WINDOW);
  assert!(regions.targets.is_empty());

  let mut filtered = state("en-US", &HISTORY);
  filtered.paste("missing");
  let (_, regions) = render(&theme("argvus-dark"), &filtered, WINDOW);
  assert_eq!(area_of(&regions, Target::Copy), None);
  assert!(area_of(&regions, Target::Clear).is_some());
}

#[test]
fn status_messages_follow_the_state() {
  let mut empty = state("en-US", &[]);
  assert!(screen(&empty, WINDOW).contains("Clipboard history is empty."));
  empty.status = Status::Loading;
  assert!(screen(&empty, WINDOW).contains("Loading history…"));
  empty.status = Status::Failed("error.read");
  let failed = screen(&empty, WINDOW);
  assert!(failed.contains("Could not read clipboard history."));
  assert!(!failed.contains("Clipboard history is empty."));

  let mut filled = state("en-US", &HISTORY);
  filled.status = Status::Failed("error.copy");
  assert!(screen(&filled, WINDOW).contains("Could not copy the selected entry."));
  filled.paste("missing");
  assert!(screen(&filled, WINDOW).contains("No matching entries."));
}

#[test]
fn scrolling_keeps_the_selection_visible() {
  let lines: Vec<_> = (1..=100)
    .rev()
    .map(|id| format!("{id}\tentry {id}"))
    .collect();
  let lines: Vec<_> = lines.iter().map(String::as_str).collect();
  let mut state = state("en-US", &lines);
  for step in [0, 40, 100, -1, -60, -100] {
    state.move_selection(step);
    let (_, regions) = render(&theme("argvus-dark"), &state, WINDOW);
    state.scroll = regions.scroll;
    assert!(area_of(&regions, Target::Row(state.index)).is_some());
  }
  assert_eq!(state.scroll, 0);
}

#[test]
fn every_locale_and_size_shows_the_selected_entry() {
  let theme = theme("argvus-dark");
  for locale in LOCALES {
    let mut state = state(locale, &HISTORY);
    state.select(3);
    for size in [
      (28, 12),
      (42, 16),
      (60, 18),
      (77, 19),
      (80, 24),
      WINDOW,
      (160, 50),
    ] {
      // The picker keeps the scroll position that the last frame reported.
      let (_, first_frame) = render(&theme, &state, size);
      state.scroll = first_frame.scroll;
      let (buffer, regions) = render(&theme, &state, size);
      let row = area_of(&regions, Target::Row(3));
      assert!(row.is_some(), "{locale} {size:?}");
      let clear = area_of(&regions, Target::Clear);
      assert!(size.1 < 18 || clear.is_some(), "{locale} {size:?}");
      let screen = text_of(&buffer);
      assert!(screen.contains("last"), "{locale} {size:?}\n{screen}");
      assert!(!screen.contains("control_center."), "{locale}\n{screen}");
    }
  }
}

#[test]
fn history_title_is_translated_in_every_locale() {
  for locale in LOCALES {
    let title = tr(Lang::for_domain(locale, "clipboard"), "history");
    assert_ne!(title, "history", "{locale}");
    assert_eq!(title == "Clipboard history", locale == "en-US", "{locale}");
  }
}

#[test]
fn tiny_terminals_show_a_message() {
  let screen = screen(&state("en-US", &HISTORY), (27, 11));
  assert!(!screen.contains("ARGVUS"), "{screen}");
}

#[test]
fn high_contrast_paints_the_background() {
  let mut theme = theme("argvus-dark");
  theme.high_contrast = true;
  let (buffer, _) = render(&theme, &state("en-US", &HISTORY), WINDOW);
  assert_eq!(buffer[(0, 0)].bg, theme.background);
}

#[test]
fn clear_confirmation_shows_both_choices_with_focus_on_cancel() {
  let mut state = state("en-US", &HISTORY);
  state.ask_to_clear();
  let screen = screen(&state, (70, 16));
  let cancel = screen
    .lines()
    .position(|line| line.contains("> Cancel"))
    .unwrap_or_else(|| panic!("Cancel is not focused:\n{screen}"));
  let above = screen.lines().nth(cancel - 1).unwrap();
  assert!(above.contains("Clear history"), "{screen}");
}

#[test]
fn focused_button_is_marked_and_named_by_enter() {
  let mut state = state("en-US", &HISTORY);
  press_tab(&mut state, 2);
  let (buffer, regions) = render(&theme("argvus-dark"), &state, WINDOW);
  let clear = area_of(&regions, Target::Clear).unwrap();
  let middle = (clear.x + clear.width / 2, clear.y + 1);
  assert_eq!(buffer[middle].bg, theme("argvus-dark").selected_background);
  let screen = screen(&state, WINDOW);
  assert!(screen.contains(" Tab  Buttons"), "{screen}");
  assert!(screen.contains(" Enter  Clear history"), "{screen}");
}

fn press_tab(state: &mut State, times: usize) {
  for _ in 0..times {
    state.focus = match state.focus {
      Focus::List => Focus::Copy,
      Focus::Copy => Focus::Clear,
      Focus::Clear => Focus::List,
    };
  }
}
