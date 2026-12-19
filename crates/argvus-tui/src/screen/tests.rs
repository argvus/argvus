use super::*;
use crate::components::StatusKind;
use crate::menu::{Column, MenuState, MenuStyle, Row, TableHeader, draw_table};
use ratatui::{Terminal, backend::TestBackend};

const HINTS: &str = "↑/↓ Navigate   Enter Update   → Details   Tab Actions   ←/Esc Back   ? Help";
const PATH: &str = "System Administration > Packages > Official Repositories > Update";

fn render(
  width: u16,
  height: u16,
  draw: impl Fn(&mut Frame, Screen<'_>) -> ScreenAreas,
) -> (Vec<String>, ScreenAreas) {
  let theme = Theme::load();
  let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
  let mut areas = ScreenAreas::default();
  terminal
    .draw(|frame| {
      let screen = Screen::new(&theme, Lang::for_locale("en-US"), PATH, HINTS);
      areas = draw(frame, screen);
    })
    .unwrap();
  let lines = terminal
    .backend()
    .buffer()
    .content
    .chunks(usize::from(width))
    .map(|row| row.iter().map(|cell| cell.symbol()).collect())
    .collect();
  (lines, areas)
}

fn status(text: &str) -> StatusMessage {
  StatusMessage {
    kind: StatusKind::Success,
    text: text.into(),
  }
}

fn line_of(lines: &[String], text: &str) -> usize {
  lines
    .iter()
    .position(|line| line.contains(text))
    .unwrap_or_else(|| panic!("missing {text}: {lines:#?}"))
}

#[test]
fn strips_keep_their_order_inside_a_single_frame() {
  let buttons = [
    ActionButton::primary("", "Upgrade all", ""),
    ActionButton::primary("", "Refresh", ""),
  ];
  let message = status("Packages refreshed");
  let (lines, areas) = render(90, 24, |frame, screen| {
    let area = frame.area();
    screen
      .title("Package updates")
      .admin(true)
      .filter(Some(Filter {
        label: "Filter",
        query: "",
        focused: false,
        cursor: None,
      }))
      .actions(&buttons, None)
      .status(Some(&message))
      .draw(frame, area)
  });
  let order = [
    "Control Center",
    "Packages > Official",
    "Package updates",
    "[ Upgrade all ]  [ Refresh ]",
    "Esc Back",
  ]
  .map(|text| line_of(&lines, text));
  assert!(order.is_sorted(), "{lines:#?}");
  let title = &lines[order[2]];
  assert!(title.contains("Administrator") && title.contains("/ Filter"));
  assert!(lines[order[3]].contains("[OK] Packages refreshed"));
  assert_eq!(lines.concat().matches('┌').count(), 1, "one outer frame");
  assert!(areas.body.height >= COMFORTABLE_BODY_HEIGHT);
  assert!(!areas.filter.is_empty());
}

#[test]
fn smallest_terminal_keeps_a_usable_body_and_every_strip() {
  let buttons = [ActionButton::primary("", "Refresh", "")];
  let message = status("Done");
  let (lines, areas) = render(60, 18, |frame, screen| {
    let area = frame.area();
    screen
      .admin(true)
      .table_header(true)
      .actions(&buttons, Some(0))
      .status(Some(&message))
      .draw(frame, area)
  });
  assert!(areas.body.height >= 5, "{areas:?}");
  assert_eq!(areas.table_header.height, 1);
  for text in ["Administrator", "[ Refresh ]", "[OK] Done", "? Help"] {
    line_of(&lines, text);
  }
}

#[test]
fn a_long_message_is_wrapped_above_the_buttons_and_never_cut() {
  let buttons = [ActionButton::primary("", "Refresh", "")];
  let message = status(
    "The transaction could not be completed because another package manager holds the database lock",
  );
  let (lines, _) = render(60, 24, |frame, screen| {
    let area = frame.area();
    screen
      .actions(&buttons, None)
      .status(Some(&message))
      .draw(frame, area)
  });
  assert!(line_of(&lines, "The transaction") < line_of(&lines, "[ Refresh ]"));
  let message_end = line_of(&lines, "database lock");
  assert!(!lines[message_end].contains('…'), "{lines:#?}");
}

#[test]
fn notices_that_do_not_fit_move_below_the_title_whole() {
  let (lines, _) = render(60, 24, |frame, screen| {
    let area = frame.area();
    screen
      .context("Current boot, every service, priority from emergency to error")
      .admin(true)
      .draw(frame, area)
  });
  assert!(line_of(&lines, "Update") < line_of(&lines, "Current boot"));
  assert!(line_of(&lines, "Current boot") < line_of(&lines, "Administrator"));
}

#[test]
fn a_narrow_footer_drops_the_middle_shortcuts_first() {
  let (segments, _) = fit_segments(hint_segments(HINTS), None, 36);
  assert_eq!(
    segments,
    ["↑/↓ Navigate", "←/Esc Back", "? Help"],
    "Back and Help always stay"
  );
}

#[test]
fn footers_of_every_catalog_style_split_into_shortcuts() {
  for hints in [
    "a One   b Two",
    "a One · b Two",
    "a One | b Two",
    "a One  |  b Two",
  ] {
    assert_eq!(hint_segments(hints), ["a One", "b Two"]);
  }
}

#[test]
fn the_global_search_shortcut_reports_where_it_was_drawn() {
  begin_global_search("/ Search".into());
  let (lines, _) = render(100, 24, |frame, screen| {
    let area = frame.area();
    screen.draw(frame, area)
  });
  let area = end_global_search();
  let drawn: String = lines[usize::from(area.y)]
    .chars()
    .skip(usize::from(area.x))
    .take(usize::from(area.width))
    .collect();
  assert_eq!(drawn, "/ Search");
  assert!(!has_global_search());
}

#[test]
fn a_focused_filter_follows_the_cursor_of_a_long_query() {
  let query = "a very long query that cannot fit in the field";
  let filter = Filter {
    label: "Filter",
    query,
    focused: true,
    cursor: None,
  };
  let shown = visible_query(filter, 12);
  assert!(display_width(&shown) <= 12);
  assert!(shown.contains("field"));
  let at_start = Filter {
    cursor: Some(0),
    ..filter
  };
  assert!(visible_query(at_start, 12).ends_with("a very long"));
}

#[test]
fn a_long_path_keeps_the_current_page() {
  let fitted = fit_path(PATH, 40);
  assert!(display_width(&fitted) <= 40);
  assert!(fitted.starts_with('…') && fitted.ends_with("Update"));
  assert_eq!(fit_path("Settings", 40), "Settings");
}

#[test]
fn table_columns_line_up_with_their_titles() {
  let header = TableHeader::new(
    "Package",
    vec![
      Column::right("Installed"),
      Column::left(""),
      Column::left("Available"),
    ],
  );
  let cells = |old: &str, new: &str| vec![old.to_owned(), "→".to_owned(), new.to_owned()];
  let rows = vec![
    Row::action(0u8, "apache").cells(cells("2.4.71-1", "2.4.72-1")),
    Row::action(1, "aspnet-runtime").cells(cells("10.0.14.sdk114-2", "11.0.1.sdk101-1")),
  ];
  let theme = Theme::load();
  let (lines, areas) = render(80, 24, |frame, screen| {
    let area = frame.area();
    let areas = screen.table_header(true).draw(frame, area);
    draw_table(
      frame,
      areas.table_header,
      areas.body,
      &theme,
      &header,
      &rows,
      &mut MenuState::default(),
      MenuStyle { icons: false },
    );
    areas
  });
  let column = |line: &str, text: &str| {
    let at = line.find(text).unwrap_or_else(|| panic!("{text}: {line}"));
    display_width(&line[..at])
  };
  let titles = &lines[usize::from(areas.table_header.y)];
  let first = &lines[usize::from(areas.body.y)];
  let second = &lines[usize::from(areas.body.y) + 1];
  assert_eq!(column(first, "2.4.72-1"), column(second, "11.0.1"));
  assert_eq!(column(titles, "Available"), column(second, "11.0.1"));
  assert_eq!(column(first, "→"), column(second, "→"));
}
