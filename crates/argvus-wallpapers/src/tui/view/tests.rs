use super::*;
use image::{Rgba, RgbaImage};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};
use std::path::PathBuf;

const RED: Rgba<u8> = Rgba([200, 10, 20, 255]);

fn theme() -> Theme {
  Theme::load_for_theme_name_and_accent("argvus-dark", Some("#3070c0"))
}

fn state(count: usize) -> State {
  let mut cards = vec![Card {
    label: "Choose file".into(),
    active: false,
    image: None,
    action: Action::ChooseFile,
  }];
  cards.extend((1..=count).map(|number| {
    let path = PathBuf::from(format!("/missing/{number}.png"));
    Card {
      label: format!("Theme {number}"),
      active: number == 1,
      image: Some(path.clone()),
      action: Action::Apply(path),
    }
  }));
  State {
    themes: Page::new(None, cards),
    collection: None,
    focus: Focus::Search,
    status: "",
    busy: false,
    right_to_left: false,
    default_label: "Default",
    active_wallpaper: None,
  }
}

fn render(state: &State, width: u16, height: u16) -> (Buffer, Regions) {
  let labels = Labels {
    appearance: Lang::for_domain("en-US", "appearance"),
    hints: Lang::for_domain("en-US", "clipboard"),
    settings: Lang::for_domain("en-US", "control-center"),
  };
  let mut thumbnails = Thumbnails::new();
  thumbnails.insert(
    "/missing/1.png".as_ref(),
    RgbaImage::from_pixel(64, 36, RED),
  );
  let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
  let mut regions = Regions::default();
  terminal
    .draw(|frame| regions = draw(frame, &theme(), state, &mut thumbnails, labels))
    .unwrap();
  (terminal.backend().buffer().clone(), regions)
}

fn text(buffer: &Buffer) -> String {
  buffer
    .content
    .chunks(usize::from(buffer.area.width))
    .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>() + "\n")
    .collect()
}

fn card(regions: &Regions, index: usize) -> Rect {
  let wanted = Target::Card(index);
  let found = regions.targets.iter().find(|(_, target)| *target == wanted);
  found.expect("card on the screen").0
}

#[test]
fn the_gallery_shows_three_columns_with_the_active_card_selected() {
  let (buffer, regions) = render(&state(5), 138, 42);
  assert_eq!((regions.columns, regions.rows), (3, 2));
  let screen = text(&buffer);
  for expected in [
    " ARGVUS   Wallpapers",
    "Search wallpapers…",
    "Choose file",
    "Theme 1",
    "● Active",
    "Theme 5",
    "Navigate",
    "Select",
    "Close",
  ] {
    assert!(screen.contains(expected), "{expected}\n{screen}");
  }
  let theme = theme();
  let selected = card(&regions, 1);
  assert_eq!(buffer[(selected.x, selected.y)].symbol(), "┏");
  assert_eq!(buffer[(selected.x, selected.y)].fg, theme.accent);
  let image = &buffer[(selected.x + 1, selected.y + 1)];
  assert_eq!(
    (image.symbol(), image.fg),
    ("▀", Color::Rgb(RED[0], RED[1], RED[2]))
  );
  let mark = (selected.x..selected.right())
    .find(|&x| buffer[(x, selected.bottom() - 2)].symbol() == "●")
    .expect("active mark");
  assert_eq!(buffer[(mark, selected.bottom() - 2)].fg, theme.success);
  let other = card(&regions, 2);
  assert_eq!(buffer[(other.x, other.y)].fg, theme.accent_alpha);
}

#[test]
fn cards_stay_inside_the_terminal_at_every_size() {
  for width in [32, 53, 60, 80, 81, 100, 138, 250] {
    for height in [16, 20, 24, 28, 42, 70] {
      let mut state = state(12);
      state.themes.select(usize::MAX);
      let (_, regions) = render(&state, width, height);
      let selected = card(&regions, 12);
      assert!(
        selected.height >= MIN_CARD_HEIGHT,
        "{width}x{height}: {selected:?}"
      );
      for (area, _) in &regions.targets {
        assert!(
          area.right() <= width && area.bottom() <= height,
          "{width}x{height}: {area:?}"
        );
      }
    }
  }
}

#[test]
fn narrow_terminals_drop_columns_and_tiny_ones_say_so() {
  for (width, columns) in [(138, 3), (60, 2), (40, 1)] {
    assert_eq!(render(&state(5), width, 40).1.columns, columns, "{width}");
  }
  let (buffer, regions) = render(&state(5), 30, 40);
  assert!(regions.targets.is_empty());
  assert!(text(&buffer).contains("too small"));
}

#[test]
fn right_to_left_languages_start_on_the_right() {
  let mut state = state(5);
  state.right_to_left = true;
  let (_, regions) = render(&state, 138, 42);
  assert!(card(&regions, 0).x > card(&regions, 1).x);
}

#[test]
fn an_empty_search_and_an_error_are_explained() {
  let mut state = state(3);
  state.status = "wallpapers.invalid";
  state.themes.search(|query| query.push_str("zzz"));
  let (buffer, _) = render(&state, 138, 42);
  let screen = text(&buffer);
  assert!(screen.contains("No wallpapers found."), "{screen}");
  assert!(screen.contains("Invalid wallpaper."), "{screen}");
  assert!(screen.contains("Choose file"), "{screen}");
}

#[test]
fn scrolling_moves_only_as_far_as_needed() {
  assert_eq!(scroll_to(0, 3, 2, 6), 0);
  assert_eq!(scroll_to(4, 3, 2, 6), 3);
  assert_eq!(scroll_to(5, 0, 2, 6), 4);
  // Fewer results than before pull the grid back.
  assert_eq!(scroll_to(0, 5, 2, 1), 0);
}

#[test]
fn a_click_selects_and_activates_a_card_and_focuses_the_search() {
  use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
  let mut state = state(5);
  let (_, regions) = render(&state, 138, 42);
  let mut click = |area: Rect| {
    let mouse = MouseEvent {
      kind: MouseEventKind::Down(MouseButton::Left),
      column: area.x + 2,
      row: area.y + 2,
      modifiers: KeyModifiers::NONE,
    };
    let outcome = state.point(mouse, &regions);
    (outcome, state.focus, state.themes.index)
  };
  assert_eq!(
    click(card(&regions, 4)),
    (
      super::super::Outcome::Apply(Some("/missing/4.png".into())),
      Focus::Grid,
      4
    )
  );
  let (search, _) = regions.targets.last().unwrap();
  assert_eq!(
    click(*search),
    (super::super::Outcome::Stay, Focus::Search, 4)
  );
}
