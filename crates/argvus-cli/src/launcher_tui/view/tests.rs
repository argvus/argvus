use super::*;
use argvus_launcher_core::{search::Entry, settings::Settings};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};
use serde_json::json;

fn entries(count: usize) -> Vec<Entry> {
  (1..=count)
    .map(|number| {
      serde_json::from_value(json!({
        "id":format!("app:{number}"),"title":format!("App {number}"),
        "description":"Analyze disk usage","category":"applications","icon":"google-chrome",
        "action":{"kind":"application","value":format!("{number}.desktop")}
      }))
      .unwrap()
    })
    .collect()
}

fn state(count: usize) -> State {
  let mut state = State::new();
  state.settings = Some(Box::new(Settings::default()));
  state.category = "applications".into();
  state.receive_results(0, entries(count));
  state
}

fn theme() -> Theme {
  let mut theme = Theme::load_for_theme_name_and_accent("argvus-dark", Some("#3070c0"));
  theme.rounded_corners = false;
  theme
}

fn render(theme: &Theme, state: &State, width: u16, height: u16) -> (Buffer, Regions) {
  render_frames(theme, state, (width, height), false)
}

fn render_frames(
  theme: &Theme,
  state: &State,
  (width, height): (u16, u16),
  pixel_frames: bool,
) -> (Buffer, Regions) {
  let [lang, hints, settings] =
    ["launcher", "clipboard", "control-center"].map(|domain| Lang::for_domain("en-US", domain));
  let labels = Labels {
    lang,
    hints,
    settings,
  };
  let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
  let mut regions = Regions::default();
  terminal
    .draw(|frame| regions = draw(frame, theme, state, labels, pixel_frames))
    .unwrap();
  (terminal.backend().buffer().clone(), regions)
}

fn text(buffer: &Buffer) -> String {
  let width = usize::from(buffer.area.width);
  buffer
    .content
    .chunks(width)
    .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>() + "\n")
    .collect()
}

fn target_area(regions: &Regions, target: Target) -> Rect {
  let found = regions.targets.iter().find(|(_, other)| *other == target);
  found.unwrap_or_else(|| panic!("{target:?} is missing")).0
}

#[test]
fn panel_is_centered_with_a_third_of_the_free_height_above() {
  let panel = panel_area(Rect::new(0, 0, 240, 70));
  assert_eq!((panel.width, panel.height), (115, 27));
  assert_eq!(panel.x, (240 - 115) / 2);
  assert_eq!(panel.y, (70 - 27) / 3);
}

#[test]
fn panel_shrinks_with_the_frame_and_fills_a_tiny_one() {
  let panel = panel_area(Rect::new(0, 0, 60, 20));
  assert_eq!(
    (panel.x, panel.y, panel.width, panel.height),
    (1, 0, 58, 18)
  );
  let tiny = Rect::new(0, 0, 20, 8);
  assert_eq!(panel_area(tiny), tiny);
}

#[test]
fn full_panel_shows_eight_entries_and_their_range() {
  let (buffer, regions) = render(&theme(), &state(100), 160, 46);
  let screen = text(&buffer);
  assert!(screen.contains("App 8 "), "{screen}");
  assert!(!screen.contains("App 9 "), "{screen}");
  assert!(screen.contains("1–8 / 100"), "{screen}");
  assert_eq!(regions.scroll, 0);
}

#[test]
fn empty_rows_separate_the_search_field_the_tabs_and_the_results() {
  let sections = sections(Rect::new(0, 0, 113, 25), 90);
  assert_eq!(sections.search.height, 3);
  assert_eq!(sections.tabs.y, sections.search.bottom() + 1);
  assert_eq!(sections.results.y, sections.tabs.bottom() + 1);
  assert_eq!(sections.footer.y, sections.results.bottom() + 1);
}

#[test]
fn selection_beyond_the_list_scrolls_it() {
  let mut state = state(100);
  state.select_index(20);
  let (buffer, regions) = render(&theme(), &state, 160, 46);
  assert!(text(&buffer).contains("14–21 / 100"));
  assert_eq!(regions.scroll, 13);
}

#[test]
fn rows_are_striped_and_the_selected_one_is_highlighted() {
  let theme = theme();
  let (buffer, regions) = render(&theme, &state(4), 160, 46);
  let background = |index| {
    let row = target_area(&regions, Target::Row(index));
    buffer[(row.x, row.y)].bg
  };
  assert_eq!(background(0), theme.selected_background);
  assert_eq!(background(1), picker::floating_panel_fill(&theme));
  assert_eq!(background(2), theme.surface);
}

#[test]
fn favorites_have_a_filled_star_in_the_list_and_on_the_button() {
  let mut state = state(2);
  let settings = state.settings.as_mut().unwrap();
  settings.favorites.push("app:1".into());
  let (buffer, regions) = render(&theme(), &state, 160, 46);
  let symbols = |target| {
    let area = target_area(&regions, target);
    let cells = area.positions().map(|position| buffer[position].symbol());
    cells.collect::<String>()
  };
  assert!(symbols(Target::RowFavorite(0)).contains(icons::STAR));
  assert!(symbols(Target::Favorite).contains(icons::STAR));
  assert!(symbols(Target::RowFavorite(1)).contains(icons::STAR_OUTLINE));
}

#[test]
fn icons_follow_the_launcher_setting() {
  let mut state = state(1);
  let (shown, _) = render(&theme(), &state, 160, 46);
  assert!(text(&shown).contains(icons::CHROME));
  state.settings.as_mut().unwrap().show_icons = false;
  let (hidden, _) = render(&theme(), &state, 160, 46);
  assert!(!text(&hidden).contains(icons::CHROME));
  assert!(text(&hidden).contains("› App 1"));
}

#[test]
fn every_frame_follows_the_sticky_and_spaced_corners() {
  for (rounded_corners, used, unused) in [(false, "┌", "╭"), (true, "╭", "┌")] {
    let mut theme = theme();
    theme.rounded_corners = rounded_corners;
    let (buffer, _) = render(&theme, &state(3), 160, 46);
    let screen = text(&buffer);
    // The panel, the search field, both boxes and the Favorite button.
    assert_eq!(screen.matches(used).count(), 5, "{screen}");
    assert!(!screen.contains(unused), "{screen}");
  }
}

#[test]
fn panel_is_opaque_and_the_backdrop_keeps_the_default_background() {
  let mut theme = theme();
  // The worst case: a theme whose surface equals the terminal background.
  theme.surface = theme.background;
  for (width, height) in [(160, 46), (60, 20), (29, 13), (20, 8)] {
    let (buffer, regions) = render(&theme, &state(3), width, height);
    for position in buffer.area.positions() {
      let background = buffer[position].bg;
      if regions.panel.contains(position) {
        assert_ne!(background, theme.background, "{width}x{height} {position}");
        assert_ne!(background, Color::Reset, "{width}x{height} {position}");
      } else {
        assert_eq!(background, Color::Reset, "{width}x{height} {position}");
      }
    }
  }
}

#[test]
fn pixel_frames_leave_their_border_cells_empty() {
  let theme = theme();
  let (buffer, regions) = render_frames(&theme, &state(3), (160, 46), true);
  let areas: Vec<_> = regions
    .pixel_frames
    .iter()
    .map(|frame| frame.area)
    .collect();
  assert_eq!(areas.len(), 2);
  assert_eq!(areas[0], regions.panel);
  assert_eq!(areas[1].height, 3);
  for area in areas {
    let interior = area.inner(Margin::new(1, 1));
    for position in area.positions().filter(|cell| !interior.contains(*cell)) {
      let cell = &buffer[position];
      assert_eq!((cell.symbol(), cell.bg), (" ", Color::Reset), "{position}");
    }
    assert_ne!(buffer[interior.as_position()].bg, Color::Reset);
  }
}

#[test]
fn characters_draw_the_frames_without_images_or_room() {
  let (_, without_images) = render(&theme(), &state(3), 160, 46);
  assert!(without_images.pixel_frames.is_empty());
  let (_, tiny) = render_frames(&theme(), &state(3), (29, 13), true);
  assert_eq!(tiny.pixel_frames.len(), 1);
}

#[test]
fn the_marker_shows_what_has_the_focus() {
  let theme = theme();
  let mut state = state(3);
  for (focus, marked, filled) in [
    (Focus::List, None, Target::Open),
    (Focus::Open, Some(Target::Open), Target::Open),
    (Focus::Favorite, Some(Target::Favorite), Target::Favorite),
  ] {
    state.focus = focus;
    let (buffer, regions) = render(&theme, &state, 160, 46);
    assert_eq!(text(&buffer).matches('›').count(), 1);
    let has_marker = |target| {
      let mut cells = target_area(&regions, target).positions();
      cells.any(|position| buffer[position].symbol() == "›")
    };
    for target in [Target::Open, Target::Favorite] {
      assert_eq!(has_marker(target), marked == Some(target));
      let area = target_area(&regions, target);
      let is_filled = buffer[(area.x, area.y + 1)].bg == theme.accent;
      assert_eq!(is_filled, target == filled, "{focus:?}");
    }
    assert!(regions.has_buttons());
  }
}

#[test]
fn an_empty_search_field_shows_only_the_icon_and_the_cursor() {
  let (buffer, _) = render(&theme(), &state(3), 160, 46);
  let screen = text(&buffer);
  let row = screen.lines().find(|row| row.contains(icons::SEARCH));
  let field = row.unwrap().trim_matches([' ', '│']);
  assert_eq!(field, format!("{}  ▏", icons::SEARCH));
}

#[test]
fn clicks_reach_what_is_drawn_under_the_pointer() {
  let (_, regions) = render(&theme(), &state(3), 160, 46);
  for target in [
    Target::Category("windows"),
    Target::Row(1),
    Target::RowFavorite(2),
    Target::Open,
    Target::Favorite,
  ] {
    let area = target_area(&regions, target);
    assert_eq!(regions.target(area.as_position()), target);
  }
  assert_eq!(regions.target(Position::new(0, 0)), Target::Backdrop);
  assert_eq!(regions.target(regions.panel.as_position()), Target::Panel);
}

#[test]
fn small_panels_keep_results_and_drop_the_buttons() {
  for (width, height) in [(92, 24), (60, 20), (42, 16), (32, 17)] {
    let (buffer, regions) = render(&theme(), &state(3), width, height);
    let screen = text(&buffer);
    assert!(screen.contains("App 1"), "{width}x{height}\n{screen}");
    if width < SIDE_BY_SIDE_WIDTH {
      assert!(!regions.targets.iter().any(|(_, t)| *t == Target::Open));
    }
  }
}

#[test]
fn submenu_replaces_the_categories() {
  let mut state = state(2);
  state.submenu = true;
  let (_, regions) = render(&theme(), &state, 160, 46);
  let is_category = |target: &Target| matches!(target, Target::Category(_));
  assert!(!regions.targets.iter().any(|(_, t)| is_category(t)));
  assert_eq!(target_area(&regions, Target::Open).height, 3);
}

#[test]
fn an_empty_result_has_no_actions() {
  let (buffer, regions) = render(&theme(), &state(0), 160, 46);
  let is_action = |target: &Target| matches!(target, Target::Open | Target::Favorite);
  assert!(!regions.targets.iter().any(|(_, t)| is_action(t)));
  assert!(!text(&buffer).contains(" / 0"));
}
