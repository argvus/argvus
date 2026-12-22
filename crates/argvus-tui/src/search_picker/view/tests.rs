use super::super::tests::picker;
use super::*;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

/// Grid close to the one of the 1060 by 700 window.
const WINDOW: (u16, u16) = (100, 30);

fn theme(name: &str) -> Theme {
  Theme::load_for_theme_name_and_accent(name, Some("#3070c0"))
}

fn render(theme: &Theme, state: &State, size: (u16, u16)) -> (Buffer, Regions) {
  let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
  let mut regions = Regions::default();
  terminal
    .draw(|frame| regions = draw(frame, theme, state))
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
  let (buffer, _) = render(&theme("argvus-dark"), state, size);
  text_in(&buffer, buffer.area)
}

fn target_area(regions: &Regions, target: Target) -> Rect {
  let found = regions.targets.iter().find(|(_, other)| *other == target);
  found.unwrap_or_else(|| panic!("{target:?} is missing")).0
}

#[test]
fn default_window_shows_every_section() {
  let screen = screen(&State::new(picker(&["alpha", "beta"])), WINDOW);
  for expected in [
    " ARGVUS   Servers",
    "Search by name",
    "Details",
    "beta",
    "Address",
    "alpha.example",
    "1/2",
    "Connect",
    "Copy",
    " Enter  Connect",
    " Esc  Close",
  ] {
    assert!(screen.contains(expected), "{expected:?} in\n{screen}");
  }
}

#[test]
fn empty_lists_explain_why_and_have_no_targets() {
  assert!(screen(&State::new(picker(&[])), WINDOW).contains("Nothing configured"));
  let mut state = State::new(picker(&["alpha"]));
  state.paste("missing");
  let (buffer, regions) = render(&theme("argvus-dark"), &state, WINDOW);
  assert!(text_in(&buffer, buffer.area).contains("No matches"));
  assert!(regions.targets.is_empty());
}

#[test]
fn the_enter_button_and_the_selected_row_use_the_selection_color() {
  for name in ["argvus-dark", "argvus-light"] {
    let theme = theme(name);
    let mut state = State::new(picker(&["alpha", "beta"]));
    state.focus = Focus::Button(1);
    let (buffer, regions) = render(&theme, &state, WINDOW);
    let background = |target| {
      let area = target_area(&regions, target);
      buffer[(area.x + 1, area.y + area.height / 2)].bg
    };
    assert_eq!(background(Target::Row(0)), theme.selected_background);
    assert_ne!(background(Target::Row(1)), theme.selected_background);
    assert_ne!(background(Target::Button(0)), theme.selected_background);
    assert_eq!(background(Target::Button(1)), theme.selected_background);
  }
}

#[test]
fn details_align_their_values_and_wrap_inside_the_column() {
  let detail = |label: &str, value: &str| (label.to_owned(), value.to_owned());
  let details = [detail("Path", "abcdefghijkl"), detail("Branch", "main")];
  let lines = detail_lines(&details, 16, &theme("argvus-dark"));
  let lines: Vec<_> = lines.iter().map(ToString::to_string).collect();
  assert_eq!(lines, ["Path    abcdefgh", "        ijkl", "Branch  main"]);
  assert!(detail_lines(&[], 0, &theme("argvus-dark")).is_empty());
}

#[test]
fn every_detail_fits_the_window() {
  let mut picker = picker(&["alpha"]);
  let labels = ["Address", "User", "Port", "Identity file"];
  picker.entries[0].details = labels
    .map(|label| (label.to_owned(), format!("value of {label}")))
    .into();
  let screen = screen(&State::new(picker), WINDOW);
  for label in labels {
    assert!(screen.contains(&format!("value of {label}")), "{screen}");
  }
}

#[test]
fn clicks_reach_what_is_drawn() {
  let state = State::new(picker(&["alpha", "beta"]));
  let (buffer, regions) = render(&theme("argvus-dark"), &state, WINDOW);
  for (target, label) in [
    (Target::Row(1), "beta"),
    (Target::Button(0), "Connect"),
    (Target::Button(1), "Copy"),
  ] {
    let area = target_area(&regions, target);
    assert!(text_in(&buffer, area).contains(label), "{target:?}");
    assert_eq!(regions.target(area.as_position()), Some(target));
  }
}

#[test]
fn every_size_draws_and_keeps_the_selection_visible() {
  let titles: Vec<_> = (0..40).map(|number| format!("host-{number}")).collect();
  let titles: Vec<_> = titles.iter().map(String::as_str).collect();
  let mut state = State::new(picker(&titles));
  state.move_selection(25);
  let theme = theme("argvus-dark");
  for width in [1, 27, 28, 42, 60, 77, 78, 79, 100, 160] {
    for height in 1..=40 {
      let (buffer, regions) = render(&theme, &state, (width, height));
      if width >= MIN_FRAME.0 && height >= MIN_FRAME.1 {
        target_area(&regions, Target::Row(25));
      } else if width >= 9 {
        assert!(text_in(&buffer, buffer.area).contains("Too small"));
      }
    }
  }
}
