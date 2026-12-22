use super::*;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

const GB: u64 = 1_000_000_000;

fn mounted(name: &str) -> Device {
  Device {
    object_path: format!("/block/{name}"),
    block: "/dev/sdd3".into(),
    name: name.into(),
    mounted: true,
    mount_point: "/seagate".into(),
    capacity: 456 * GB,
    can_power_off: true,
    ejectable: true,
    ..Device::default()
  }
}

fn available(name: &str) -> Device {
  Device {
    mounted: false,
    mount_point: String::new(),
    capacity: 43 * GB,
    ..mounted(name)
  }
}

fn state(devices: Vec<Device>) -> State {
  let mut state = State::default();
  state.replace_devices(devices);
  state
}

fn theme(name: &str) -> Theme {
  let mut theme = Theme::load_for_theme_name_and_accent(name, Some("#3070c0"));
  theme.rounded_corners = false;
  theme
}

fn render(state: &State, size: (u16, u16)) -> (Buffer, Regions) {
  render_with(&theme("argvus-dark"), state, size)
}

fn render_with(theme: &Theme, state: &State, size: (u16, u16)) -> (Buffer, Regions) {
  let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
  let labels = Labels {
    hints: Lang::for_domain("en-US", "clipboard"),
    controls: Lang::for_domain("en-US", "control-center"),
  };
  let mut regions = Regions::default();
  terminal
    .draw(|frame| regions = draw(frame, theme, state, labels))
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

fn area_of(regions: &Regions, target: Target) -> Rect {
  let found = regions.targets.iter().find(|(_, other)| *other == target);
  found.unwrap_or_else(|| panic!("{target:?} is missing")).0
}

#[test]
fn default_window_shows_the_table_the_details_and_the_actions() {
  let state = state(vec![mounted("files"), available("Ventoy")]);
  let (buffer, _) = render(&state, (104, 30));
  let screen = text_in(&buffer, buffer.area);
  for expected in [
    " ARGVUS   Removable devices",
    "2 devices connected",
    "Refresh",
    "│  Devices",
    "│  Details",
    "456.0 GB  ● Mounted",
    "43.0 GB  ○ Available",
    "Device         /dev/sdd3",
    "Mount point    /seagate",
    "Open in the configured file manager",
    "Safely power off this drive",
    "Tab  Switch panel",
  ] {
    assert!(screen.contains(expected), "{expected:?} in\n{screen}");
  }
}

#[test]
fn only_the_panel_with_the_keyboard_fills_its_selection() {
  for name in ["argvus-dark", "argvus-light"] {
    let theme = theme(name);
    let mut state = state(vec![mounted("files")]);
    for pane in [Pane::Devices, Pane::Actions] {
      state.pane = pane;
      let (buffer, regions) = render_with(&theme, &state, (110, 30));
      let fill = |target| buffer[area_of(&regions, target).as_position()].bg;
      let (device, action) = (
        fill(Target::Device(0)),
        fill(Target::Action(ActionKind::Open)),
      );
      let (active, inactive) = match pane {
        Pane::Devices => (device, action),
        Pane::Actions => (action, device),
      };
      assert_eq!(active, theme.selected_background);
      assert_eq!(inactive, theme.surface);
    }
  }
}

#[test]
fn click_areas_match_the_drawn_labels_at_every_size() {
  let mut state = state(vec![mounted("files"), available("Ventoy")]);
  state.pane = Pane::Actions;
  for size in [(28, 12), (40, 14), (60, 20), (60, 40), (80, 14), (110, 30)] {
    state.confirmation = None;
    for kind in state.actions() {
      state.action = Some(kind);
      let (buffer, regions) = render(&state, size);
      let row = text_in(&buffer, area_of(&regions, Target::Action(kind)));
      assert!(
        row.contains(crate::gui::entries::action_label(kind)),
        "{size:?} {row}"
      );
    }
    state.confirmation = Some((mounted("files"), ActionKind::Eject));
    let (buffer, regions) = render(&state, size);
    let row = text_in(&buffer, area_of(&regions, Target::Confirm));
    assert!(row.contains("Confirm"), "{size:?} {row}");
    let row = text_in(&buffer, area_of(&regions, Target::Cancel));
    assert!(row.contains("Cancel"), "{size:?} {row}");
    let screen = text_in(&buffer, buffer.area);
    assert!(screen.contains("Unmount and eject"), "{size:?}\n{screen}");
  }
}

#[test]
fn long_lists_keep_the_selection_visible_and_long_names_are_cut() {
  let devices = (0..40)
    .map(|index| mounted(&format!("{index} {}", "long name ".repeat(20))))
    .collect();
  let mut state = state(devices);
  state.select_device(39);
  for size in [(28, 12), (60, 20), (110, 30)] {
    let (buffer, regions) = render(&state, size);
    let row = text_in(&buffer, area_of(&regions, Target::Device(39)));
    assert!(row.contains("› ") && row.contains('…'), "{size:?} {row}");
    assert!(row.contains("Mounted"), "{size:?} {row}");
  }
}

#[test]
fn empty_and_failed_states_explain_themselves() {
  let mut state = state(Vec::new());
  let (buffer, regions) = render(&state, (110, 30));
  assert!(text_in(&buffer, buffer.area).contains("No removable storage devices"));
  assert!(text_in(&buffer, area_of(&regions, Target::Refresh)).contains("Refresh"));
  state.offline = true;
  let (buffer, _) = render(&state, (110, 30));
  assert!(text_in(&buffer, buffer.area).contains("cannot connect to system bus"));
  state.status = Status::Error("target is busy ".repeat(40));
  let (buffer, _) = render(&state, (110, 30));
  let screen = text_in(&buffer, buffer.area);
  let rows = screen.lines().filter(|row| row.contains("target is busy"));
  assert_eq!(rows.count(), MAX_MESSAGE_ROWS);
}

#[test]
fn small_terminals_show_the_panel_with_the_keyboard() {
  let mut state = state(vec![mounted("files")]);
  let (_, regions) = render(&state, (28, 12));
  assert!(
    regions
      .targets
      .contains(&(area_of(&regions, Target::Device(0)), Target::Device(0)))
  );
  state.pane = Pane::Actions;
  let (buffer, _) = render(&state, (28, 12));
  assert!(text_in(&buffer, buffer.area).contains("files"));
  let (buffer, _) = render(&state, (27, 12));
  assert!(!text_in(&buffer, buffer.area).contains("files"));
}
