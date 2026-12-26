//! The state of the overlay and what each key and click does to it. There is no
//! GTK here, so every flow can be tested.

use argvus_capture_core::geometry::{MIN_REGION, Rect};
use argvus_capture_core::settings::{DELAYS, RegionAction, Settings};
use argvus_capture_core::targets::{Monitor, Targets, Window};

use crate::keys::{Action, Command, Mode, Scope, Toggle};

/// How far the arrows move, and with CTRL.
const STEP: i32 = 10;
const FINE_STEP: i32 = 1;
/// How close to an edge a click must be to resize the selection.
const HANDLE_REACH: i32 = 10;

/// Text recognition as it is on this system.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextSupport {
  /// Installed language models. Empty when recognition is not available.
  pub languages: Vec<String>,
  /// The index of the selected model.
  pub selected: usize,
}

impl TextSupport {
  pub fn language(&self) -> Option<&str> {
    self.languages.get(self.selected).map(String::as_str)
  }
}

/// What was chosen to be captured.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
  Region(Rect),
  Window(Window),
  Monitor(Monitor),
  All,
}

/// The confirmed choice.
#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
  pub target: Target,
  pub task: Task,
  pub delay: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Task {
  Image {
    action: Action,
    show_cursor: bool,
  },
  Record {
    system_audio: bool,
    /// `None` keeps the preference, which can depend on the mute state.
    microphone: Option<bool>,
  },
  Text {
    language: Option<String>,
  },
}

/// What the overlay does after an input.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
  /// Draw again.
  Update,
  Close,
  OpenHistory,
  Confirm(Selection),
}

/// A message below the controls, by its translation key.
pub type Hint = &'static str;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
  Left,
  Right,
  Up,
  Down,
}

impl Direction {
  const fn vector(self) -> (i32, i32) {
    match self {
      Self::Left => (-1, 0),
      Self::Right => (1, 0),
      Self::Up => (0, -1),
      Self::Down => (0, 1),
    }
  }
}

/// What a drag with the pointer changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drag {
  /// A new selection from this corner.
  Create((i32, i32)),
  Move {
    from: (i32, i32),
    original: Rect,
  },
  /// Which edges follow the pointer: left, top, right, bottom.
  Resize {
    edges: [bool; 4],
    original: Rect,
  },
}

#[derive(Clone, Debug)]
pub struct Model {
  pub mode: Mode,
  pub scope: Scope,
  first_scope: Scope,
  targets: Targets,
  bounds: Rect,
  /// The crosshair, moved by the arrows or by the pointer.
  pub crosshair: (i32, i32),
  /// The first corner, while the second one is being chosen.
  anchor: Option<(i32, i32)>,
  region: Option<Rect>,
  drag: Option<Drag>,
  window: usize,
  monitor: usize,
  pub delay: u64,
  pub show_cursor: bool,
  pub system_audio: bool,
  /// The state shown for the microphone, and whether the user changed it here.
  pub microphone: bool,
  microphone_changed: bool,
  region_action: RegionAction,
  pub text: TextSupport,
  text_is_known: bool,
  pub help: bool,
  pub hint: Option<Hint>,
}

impl Model {
  /// Returns `None` when there is no monitor.
  pub fn new(
    targets: Targets,
    settings: &Settings,
    pointer: Option<(i32, i32)>,
    mode: Mode,
    scope: Scope,
  ) -> Option<Self> {
    let bounds = targets.layout_area()?;
    let focused = targets.focused_monitor()?;
    let monitor = targets
      .monitors
      .iter()
      .position(|monitor| monitor.name == focused.name)?;
    let center = (
      focused.area.x + focused.area.width / 2,
      focused.area.y + focused.area.height / 2,
    );
    let window = targets
      .windows
      .iter()
      .position(|window| window.focused)
      .unwrap_or_default();
    Some(Self {
      mode,
      scope,
      first_scope: scope,
      bounds,
      crosshair: pointer
        .filter(|point| bounds.contains(*point))
        .unwrap_or(center),
      anchor: None,
      region: None,
      drag: None,
      window,
      monitor,
      delay: settings.delay,
      show_cursor: settings.show_cursor,
      system_audio: settings.system_audio,
      microphone: false,
      microphone_changed: false,
      region_action: settings.region_action,
      text: TextSupport::default(),
      text_is_known: false,
      help: false,
      hint: None,
      targets,
    })
  }

  /// The area that is highlighted and would be captured.
  pub fn highlighted(&self) -> Option<Rect> {
    match self.scope {
      Scope::Region => self.region.or_else(|| {
        self
          .anchor
          .map(|anchor| Rect::from_corners(anchor, self.crosshair))
      }),
      Scope::Window => self.targets.windows.get(self.window).map(|w| w.area),
      Scope::Monitor => self.targets.monitors.get(self.monitor).map(|m| m.area),
      Scope::All => Some(self.bounds),
    }
  }

  /// The name of the highlighted window or monitor.
  pub fn target_name(&self) -> Option<&str> {
    match self.scope {
      Scope::Window => {
        let window = self.targets.windows.get(self.window)?;
        Some(if window.title.is_empty() {
          &window.class
        } else {
          &window.title
        })
      }
      Scope::Monitor => Some(&self.targets.monitors.get(self.monitor)?.name),
      Scope::Region | Scope::All => None,
    }
  }

  /// Whether the selected region reaches the bottom of the focused monitor, where
  /// the controls normally are.
  pub fn selection_is_low(&self) -> bool {
    let Some(monitor) = self.targets.focused_monitor() else {
      return false;
    };
    let quarter = monitor.area.height / 4;
    let bottom = Rect::new(
      monitor.area.x,
      monitor.area.bottom() - quarter,
      monitor.area.width,
      quarter,
    );
    self.region.is_some_and(|region| {
      region.intersection(bottom).is_some() && region.y > monitor.area.y + quarter
    })
  }

  /// Whether the crosshair is shown: only while a region has no fixed size.
  pub fn shows_crosshair(&self) -> bool {
    self.scope == Scope::Region && self.region.is_none()
  }

  /// Whether the pointer is changing the selection.
  pub fn is_dragging(&self) -> bool {
    self.drag.is_some()
  }

  /// The state the microphone has by itself, which arrives after the overlay
  /// opens because asking the sound server takes longer.
  pub fn set_detected_microphone(&mut self, usable: bool) {
    if !self.microphone_changed {
      self.microphone = usable;
    }
  }

  /// The installed languages, which also arrive after the overlay opens.
  pub fn set_text_support(&mut self, support: TextSupport) {
    self.text = support;
    self.text_is_known = true;
    if self.mode == Mode::Text && self.lacks_text() {
      self.hint = Some("hint.text_unavailable");
    }
  }

  /// Whether text recognition is known to be missing on this system.
  pub fn lacks_text(&self) -> bool {
    self.text_is_known && self.text.languages.is_empty()
  }

  pub fn run(&mut self, command: Command) -> Outcome {
    self.hint = None;
    match command {
      Command::Mode(mode) => self.set_mode(mode),
      Command::Scope(scope) => self.set_scope(scope),
      Command::Toggle(toggle) => self.toggle(toggle),
      Command::Action(action) => return self.confirm(Some(action)),
      Command::Confirm => return self.confirm(None),
      Command::History => return Outcome::OpenHistory,
      Command::Help => self.help = !self.help,
      Command::Back => return self.back(),
    }
    Outcome::Update
  }

  fn set_mode(&mut self, mode: Mode) {
    if mode == Mode::Text && self.lacks_text() {
      self.hint = Some("hint.text_unavailable");
      return;
    }
    self.mode = mode;
    // Recording and reading need one area; all monitors is only for images.
    if mode != Mode::Image && self.scope == Scope::All {
      self.scope = Scope::Region;
    }
    self.explain_window_recording();
  }

  fn set_scope(&mut self, scope: Scope) {
    if scope == Scope::Window && self.targets.windows.is_empty() {
      self.hint = Some("hint.no_window");
      return;
    }
    self.scope = scope;
    self.anchor = None;
    self.region = None;
    self.explain_window_recording();
  }

  fn explain_window_recording(&mut self) {
    if self.mode == Mode::Video && self.scope == Scope::Window {
      self.hint = Some("hint.window_recording");
    }
  }

  fn toggle(&mut self, toggle: Toggle) {
    match toggle {
      Toggle::Delay => {
        let current = DELAYS.iter().position(|delay| *delay == self.delay);
        self.delay = DELAYS[current.map_or(0, |index| (index + 1) % DELAYS.len())];
      }
      Toggle::Cursor => self.show_cursor = !self.show_cursor,
      Toggle::SystemAudio => self.system_audio = !self.system_audio,
      Toggle::Microphone => {
        self.microphone = !self.microphone;
        self.microphone_changed = true;
      }
      Toggle::Language if self.text.languages.is_empty() => {
        self.hint = Some("hint.text_unavailable");
      }
      Toggle::Language => {
        self.text.selected = (self.text.selected + 1) % self.text.languages.len();
      }
    }
  }

  /// Goes back one step, and closes from the first one.
  fn back(&mut self) -> Outcome {
    if self.help {
      self.help = false;
    } else if self.anchor.is_some() || self.region.is_some() {
      self.anchor = None;
      self.region = None;
      self.drag = None;
    } else if self.scope != self.first_scope {
      self.scope = self.first_scope;
    } else {
      return Outcome::Close;
    }
    Outcome::Update
  }

  /// `Space`: sets the first corner and then the second.
  pub fn mark_corner(&mut self) -> Outcome {
    self.hint = None;
    if self.scope == Scope::Region {
      match self.anchor.take() {
        None => {
          self.region = None;
          self.anchor = Some(self.crosshair);
        }
        Some(anchor) => self.finish_region(anchor),
      }
    }
    Outcome::Update
  }

  fn finish_region(&mut self, anchor: (i32, i32)) {
    let region = Rect::from_corners(anchor, self.crosshair);
    if region.is_capturable() {
      self.region = Some(region);
    } else {
      self.anchor = Some(anchor);
      self.hint = Some("hint.region_too_small");
    }
  }

  /// An arrow key.
  pub fn arrow(&mut self, direction: Direction, fine: bool, resize: bool) -> Outcome {
    self.hint = None;
    let (x, y) = direction.vector();
    match self.scope {
      Scope::Region => {
        let step = if fine { FINE_STEP } else { STEP };
        self.move_region(x * step, y * step, resize);
      }
      Scope::Window => {
        let areas: Vec<Rect> = self.targets.windows.iter().map(|w| w.area).collect();
        self.window = neighbour(&areas, self.window, direction);
      }
      Scope::Monitor => {
        let areas: Vec<Rect> = self.targets.monitors.iter().map(|m| m.area).collect();
        self.monitor = neighbour(&areas, self.monitor, direction);
      }
      Scope::All => {}
    }
    Outcome::Update
  }

  fn move_region(&mut self, dx: i32, dy: i32, resize: bool) {
    match self.region {
      Some(region) if resize => self.region = Some(region.resized_within(dx, dy, self.bounds)),
      Some(region) => self.region = Some(region.moved_within(dx, dy, self.bounds)),
      None => {
        // SHIFT before the first corner starts a selection at the crosshair.
        if resize && self.anchor.is_none() {
          self.anchor = Some(self.crosshair);
        }
        self.crosshair = self.clamp((self.crosshair.0 + dx, self.crosshair.1 + dy));
      }
    }
  }

  /// `Tab`: the next or previous window or monitor. Returns `false` in the other
  /// scopes, where `Tab` moves between the controls.
  pub fn cycle(&mut self, backwards: bool) -> bool {
    self.hint = None;
    let (index, count) = match self.scope {
      Scope::Window => (&mut self.window, self.targets.windows.len()),
      Scope::Monitor => (&mut self.monitor, self.targets.monitors.len()),
      Scope::Region | Scope::All => return false,
    };
    if count > 0 {
      *index = (*index + if backwards { count - 1 } else { 1 }) % count;
    }
    true
  }

  /// The pointer moved without a button.
  pub fn hover(&mut self, point: (i32, i32)) {
    if self.scope == Scope::Region && self.region.is_none() {
      self.crosshair = self.clamp(point);
    }
  }

  pub fn press(&mut self, point: (i32, i32)) {
    self.hint = None;
    let point = self.clamp(point);
    match self.scope {
      Scope::Region => {
        self.drag = Some(match self.region {
          Some(region) => drag_on(region, point),
          None => Drag::Create(self.anchor.unwrap_or(point)),
        });
        if self.region.is_none() || matches!(self.drag, Some(Drag::Create(_))) {
          self.crosshair = point;
        }
      }
      Scope::Window => {
        let found = self
          .targets
          .windows
          .iter()
          .position(|w| w.area.contains(point));
        self.window = found.unwrap_or(self.window);
      }
      Scope::Monitor => {
        let found = self
          .targets
          .monitors
          .iter()
          .position(|m| m.area.contains(point));
        self.monitor = found.unwrap_or(self.monitor);
      }
      Scope::All => {}
    }
  }

  pub fn drag_to(&mut self, point: (i32, i32)) {
    let point = self.clamp(point);
    match self.drag {
      Some(Drag::Create(corner)) => {
        let region = Rect::from_corners(corner, point);
        // A click that barely moves must not replace the selection.
        if region.is_capturable() {
          self.anchor = None;
          self.region = Some(region);
        }
        self.crosshair = point;
      }
      Some(Drag::Move { from, original }) => {
        self.region = Some(original.moved_within(point.0 - from.0, point.1 - from.1, self.bounds));
      }
      Some(Drag::Resize { edges, original }) => {
        self.region = Some(resize_edges(original, edges, point));
      }
      None => {}
    }
  }

  pub fn release(&mut self) {
    self.drag = None;
  }

  /// A double click confirms what is already selected.
  pub fn double_click(&mut self) -> Outcome {
    if self.highlighted().is_some_and(Rect::is_capturable) {
      self.confirm(None)
    } else {
      Outcome::Update
    }
  }

  fn confirm(&mut self, action: Option<Action>) -> Outcome {
    if self.scope == Scope::Region
      && self.region.is_none()
      && let Some(anchor) = self.anchor.take()
    {
      self.finish_region(anchor);
      if self.region.is_none() {
        return Outcome::Update;
      }
    }
    let Some(target) = self.target() else {
      self.hint = Some("hint.select_region");
      return Outcome::Update;
    };
    let Some(task) = self.task(action) else {
      return Outcome::Update;
    };
    Outcome::Confirm(Selection {
      target,
      task,
      delay: self.delay,
    })
  }

  fn target(&self) -> Option<Target> {
    match self.scope {
      Scope::Region => self.region.map(Target::Region),
      Scope::Window => self
        .targets
        .windows
        .get(self.window)
        .cloned()
        .map(Target::Window),
      Scope::Monitor => self
        .targets
        .monitors
        .get(self.monitor)
        .cloned()
        .map(Target::Monitor),
      Scope::All => Some(Target::All),
    }
  }

  /// The task of an action key, or the default one of the mode. `None` leaves a
  /// hint with the reason.
  fn task(&mut self, action: Option<Action>) -> Option<Task> {
    let reads_text = match action {
      Some(action) => action == Action::Text,
      None => self.mode == Mode::Text,
    };
    if reads_text {
      if self.text.languages.is_empty() {
        self.hint = Some("hint.text_unavailable");
        return None;
      }
      return Some(Task::Text {
        language: self.text.language().map(str::to_owned),
      });
    }
    if self.mode == Mode::Video {
      return Some(Task::Record {
        system_audio: self.system_audio,
        microphone: self.microphone_changed.then_some(self.microphone),
      });
    }
    let action = action.or(match (self.scope, self.region_action) {
      (Scope::Region, RegionAction::Annotate) => Some(Action::Annotate),
      (Scope::Region, RegionAction::Copy) => Some(Action::Copy),
      (Scope::Region, RegionAction::Ask) => None,
      _ => Some(Action::Save),
    });
    if action.is_none() {
      self.hint = Some("hint.choose_action");
    }
    action.map(|action| Task::Image {
      action,
      show_cursor: self.show_cursor,
    })
  }

  /// Keeps a point where a corner can be: the last row and column are included.
  fn clamp(&self, point: (i32, i32)) -> (i32, i32) {
    (
      point.0.clamp(self.bounds.x, self.bounds.right()),
      point.1.clamp(self.bounds.y, self.bounds.bottom()),
    )
  }
}

/// What dragging from `point` does to an existing selection.
fn drag_on(region: Rect, point: (i32, i32)) -> Drag {
  let near = |position: i32, edge: i32| (position - edge).abs() <= HANDLE_REACH;
  let reach = Rect::new(
    region.x - HANDLE_REACH,
    region.y - HANDLE_REACH,
    region.width + 2 * HANDLE_REACH,
    region.height + 2 * HANDLE_REACH,
  );
  let edges = [
    near(point.0, region.x),
    near(point.1, region.y),
    near(point.0, region.right()),
    near(point.1, region.bottom()),
  ];
  if reach.contains(point) && edges.contains(&true) {
    Drag::Resize {
      edges,
      original: region,
    }
  } else if region.contains(point) {
    Drag::Move {
      from: point,
      original: region,
    }
  } else {
    Drag::Create(point)
  }
}

fn resize_edges(original: Rect, edges: [bool; 4], point: (i32, i32)) -> Rect {
  let [left, top, right, bottom] = edges;
  // Near both opposite edges of a small selection, the far one follows.
  let first = |moves: bool, start: i32, end: i32, position: i32| {
    if moves {
      position.min(end - MIN_REGION)
    } else {
      start
    }
  };
  let last = |moves: bool, start: i32, end: i32, position: i32| {
    if moves {
      position.max(start + MIN_REGION)
    } else {
      end
    }
  };
  let x = first(left && !right, original.x, original.right(), point.0);
  let y = first(top && !bottom, original.y, original.bottom(), point.1);
  Rect::new(
    x,
    y,
    last(right, x, original.right(), point.0) - x,
    last(bottom, y, original.bottom(), point.1) - y,
  )
}

/// The closest area whose centre is in `direction`, or the current one.
fn neighbour(areas: &[Rect], current: usize, direction: Direction) -> usize {
  let center = |area: &Rect| (area.x + area.width / 2, area.y + area.height / 2);
  let Some(origin) = areas.get(current).map(center) else {
    return 0;
  };
  let (x, y) = direction.vector();
  areas
    .iter()
    .enumerate()
    .filter(|(index, _)| *index != current)
    .filter_map(|(index, area)| {
      let position = center(area);
      let (dx, dy) = (position.0 - origin.0, position.1 - origin.1);
      let ahead = dx * x + dy * y;
      let aside = (dx * y).abs() + (dy * x).abs();
      // Sideways distance counts double, so the arrow keeps its direction.
      (ahead > 0).then_some((ahead + 2 * aside, index))
    })
    .min()
    .map_or(current, |(_, index)| index)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn targets() -> Targets {
    let monitor = |name: &str, x: i32, focused| Monitor {
      name: name.into(),
      area: Rect::new(x, 0, 1000, 800),
      scale: 1.0,
      focused,
    };
    let window = |title: &str, x: i32, focused| Window {
      toplevel_id: None,
      title: title.into(),
      class: "app".into(),
      area: Rect::new(x, 100, 300, 300),
      focused,
      covered: false,
    };
    Targets {
      monitors: vec![monitor("LEFT", -1000, false), monitor("MAIN", 0, true)],
      windows: vec![
        window("one", 0, false),
        window("two", 400, true),
        window("three", -900, false),
      ],
    }
  }

  fn model(scope: Scope) -> Model {
    let mut model = Model::new(
      targets(),
      &Settings::default(),
      Some((100, 100)),
      Mode::Image,
      scope,
    )
    .unwrap();
    model.set_text_support(TextSupport {
      languages: vec!["eng".into(), "por".into()],
      selected: 0,
    });
    model
  }

  fn confirmed(outcome: Outcome) -> Selection {
    match outcome {
      Outcome::Confirm(selection) => selection,
      other => panic!("not confirmed: {other:?}"),
    }
  }

  #[test]
  fn a_region_is_selected_only_with_the_keyboard() {
    let mut model = model(Scope::Region);
    model.mark_corner();
    for _ in 0..5 {
      model.arrow(Direction::Right, false, false);
      model.arrow(Direction::Down, false, false);
    }
    model.arrow(Direction::Right, true, false);
    model.mark_corner();
    assert_eq!(model.highlighted(), Some(Rect::new(100, 100, 51, 50)));
    model.arrow(Direction::Left, false, false);
    model.arrow(Direction::Down, true, true);
    let selection = confirmed(model.run(Command::Confirm));
    assert_eq!(
      selection,
      Selection {
        target: Target::Region(Rect::new(90, 100, 51, 51)),
        task: Task::Image {
          action: Action::Annotate,
          show_cursor: false,
        },
        delay: 0,
      }
    );
  }

  #[test]
  fn enter_finishes_an_open_selection_and_needs_one() {
    let mut model = model(Scope::Region);
    assert_eq!(model.run(Command::Confirm), Outcome::Update);
    assert_eq!(model.hint, Some("hint.select_region"));
    model.mark_corner();
    assert_eq!(model.run(Command::Confirm), Outcome::Update);
    assert_eq!(model.hint, Some("hint.region_too_small"));
    model.arrow(Direction::Right, false, false);
    model.arrow(Direction::Down, false, false);
    let selection = confirmed(model.run(Command::Confirm));
    assert_eq!(
      selection.target,
      Target::Region(Rect::new(100, 100, 10, 10))
    );
  }

  #[test]
  fn a_region_is_selected_only_with_the_pointer() {
    let mut model = model(Scope::Region);
    // Across both monitors, from right to left.
    model.press((50, 50));
    model.drag_to((-50, 150));
    model.release();
    assert_eq!(model.highlighted(), Some(Rect::new(-50, 50, 100, 100)));
    // Inside: move. On the corner: resize. Outside: a new one.
    model.press((0, 100));
    model.drag_to((10, 100));
    model.release();
    assert_eq!(model.highlighted(), Some(Rect::new(-40, 50, 100, 100)));
    model.press((60, 150));
    model.drag_to((100, 200));
    model.release();
    assert_eq!(model.highlighted(), Some(Rect::new(-40, 50, 140, 150)));
    model.press((-40, 100));
    model.drag_to((500, 100));
    model.release();
    assert_eq!(
      model.highlighted(),
      Some(Rect::new(96, 50, MIN_REGION, 150))
    );
    model.press((500, 500));
    model.release();
    assert_eq!(
      model.highlighted(),
      Some(Rect::new(96, 50, MIN_REGION, 150)),
      "a plain click keeps the selection"
    );
    assert!(matches!(model.double_click(), Outcome::Confirm(_)));
  }

  #[test]
  fn escape_goes_back_one_step_at_a_time() {
    let mut model = model(Scope::Region);
    model.run(Command::Scope(Scope::Window));
    model.run(Command::Help);
    assert_eq!(model.run(Command::Back), Outcome::Update);
    assert!(!model.help);
    assert_eq!(model.run(Command::Back), Outcome::Update);
    assert_eq!(model.scope, Scope::Region);
    model.mark_corner();
    assert_eq!(model.run(Command::Back), Outcome::Update);
    assert_eq!(model.run(Command::Back), Outcome::Close);
  }

  #[test]
  fn windows_and_monitors_are_chosen_by_arrow_tab_and_click() {
    let mut model = model(Scope::Window);
    assert_eq!(model.target_name(), Some("two"));
    model.arrow(Direction::Left, false, false);
    assert_eq!(model.target_name(), Some("one"));
    model.arrow(Direction::Up, false, false);
    assert_eq!(model.target_name(), Some("one"));
    assert!(model.cycle(true));
    assert_eq!(model.target_name(), Some("three"));
    model.press((450, 150));
    let selection = confirmed(model.double_click());
    assert!(matches!(selection.target, Target::Window(window) if window.title == "two"));

    model.run(Command::Scope(Scope::Monitor));
    model.arrow(Direction::Left, false, false);
    assert_eq!(model.target_name(), Some("LEFT"));
    let selection = confirmed(model.run(Command::Confirm));
    assert_eq!(
      selection.task,
      Task::Image {
        action: Action::Save,
        show_cursor: false
      }
    );
    model.run(Command::Scope(Scope::Region));
    assert!(!model.cycle(false), "Tab moves between the controls");
  }

  #[test]
  fn the_region_preference_decides_what_enter_does() {
    for (preference, expected) in [
      (RegionAction::Annotate, Some(Action::Annotate)),
      (RegionAction::Save, Some(Action::Save)),
      (RegionAction::Copy, Some(Action::Copy)),
      (RegionAction::Ask, None),
    ] {
      let mut model = model(Scope::Region);
      model.region_action = preference;
      model.press((0, 0));
      model.drag_to((50, 50));
      model.release();
      let action = match model.run(Command::Confirm) {
        Outcome::Confirm(selection) => match selection.task {
          Task::Image { action, .. } => Some(action),
          other => panic!("{other:?}"),
        },
        _ => None,
      };
      assert_eq!(action, expected);
      if preference == RegionAction::Ask {
        assert_eq!(model.hint, Some("hint.choose_action"));
        assert!(matches!(
          model.run(Command::Action(Action::Copy)),
          Outcome::Confirm(_)
        ));
      }
    }
  }

  #[test]
  fn recordings_keep_the_microphone_preference_until_it_is_changed() {
    let mut model = model(Scope::Monitor);
    model.run(Command::Mode(Mode::Video));
    model.set_detected_microphone(true);
    assert!(model.microphone);
    let selection = confirmed(model.run(Command::Confirm));
    assert_eq!(
      selection.task,
      Task::Record {
        system_audio: true,
        microphone: None
      }
    );
    model.run(Command::Toggle(Toggle::Microphone));
    model.set_detected_microphone(true);
    model.run(Command::Toggle(Toggle::SystemAudio));
    let selection = confirmed(model.run(Command::Confirm));
    assert_eq!(
      selection.task,
      Task::Record {
        system_audio: false,
        microphone: Some(false)
      }
    );
  }

  #[test]
  fn text_mode_explains_when_recognition_is_missing() {
    let mut model = model(Scope::Monitor);
    model.run(Command::Mode(Mode::Text));
    model.run(Command::Toggle(Toggle::Language));
    let selection = confirmed(model.run(Command::Confirm));
    assert_eq!(
      selection.task,
      Task::Text {
        language: Some("por".into())
      }
    );
    model.set_text_support(TextSupport::default());
    assert_eq!(model.run(Command::Confirm), Outcome::Update);
    assert_eq!(model.hint, Some("hint.text_unavailable"));
    // QR codes do not need the optional package.
    assert!(matches!(
      model.run(Command::Action(Action::Qr)),
      Outcome::Confirm(_)
    ));
  }

  #[test]
  fn all_monitors_is_only_for_images() {
    let mut model = model(Scope::All);
    assert_eq!(model.highlighted(), Some(Rect::new(-1000, 0, 2000, 800)));
    model.run(Command::Mode(Mode::Video));
    assert_eq!(model.scope, Scope::Region);
  }

  #[test]
  fn the_delay_goes_around() {
    let mut model = model(Scope::All);
    let delays: Vec<u64> = (0..4)
      .map(|_| {
        model.run(Command::Toggle(Toggle::Delay));
        model.delay
      })
      .collect();
    assert_eq!(delays, [3, 5, 10, 0]);
  }
}
