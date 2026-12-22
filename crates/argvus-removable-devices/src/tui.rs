//! Terminal interface: state, actions and event loop.
mod view;

use crate::{
  SnapshotHistory,
  actions::{ActionError, ActionKind, Actions},
  config::Config,
  device::Device,
  gui::entries::device_entries,
  i18n,
  monitor::Monitor,
};
use argvus_i18n::Lang;
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{
  self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
  MouseEventKind,
};
use ratatui::layout::Position;
use std::{
  io,
  sync::{Arc, mpsc},
  time::Duration,
};
use tokio::{sync::Notify, task::JoinHandle};
use view::{Regions, Target};

enum Update {
  Devices(Vec<Device>),
  MonitorStopped(bool),
}

/// Panel that receives the keyboard.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Pane {
  #[default]
  Devices,
  Actions,
}

/// Message shown in place of the number of devices.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
enum Status {
  #[default]
  Idle,
  Loading,
  Done(String),
  Error(String),
}

/// What the event loop has to do after an input.
#[derive(Debug, PartialEq, Eq)]
enum Request {
  Run(Box<Device>, ActionKind),
  Refresh,
  Close,
}

#[derive(Default)]
struct State {
  devices: Vec<Device>,
  /// Object path of the selected device.
  selection: Option<String>,
  /// Selected action; always one that the selected device allows.
  action: Option<ActionKind>,
  pane: Pane,
  confirmation: Option<(Device, ActionKind)>,
  status: Status,
  /// True while the device monitor is not running.
  offline: bool,
  /// Only opens devices: the other actions are not offered.
  open_only: bool,
  /// First device shown by the list.
  scroll: usize,
}

impl State {
  fn new(open_only: bool) -> Self {
    Self {
      status: Status::Loading,
      open_only,
      ..Self::default()
    }
  }

  fn replace_devices(&mut self, devices: Vec<Device>) {
    let kept = self.device().and_then(|current| {
      devices
        .iter()
        .find(|item| same_target(current, item) && current.insertion_seq == item.insertion_seq)
    });
    if let Some(device) = kept {
      if let Some((pending, kind)) = &self.confirmation
        && (!same_target(pending, device) || !allowed(device, *kind))
      {
        self.confirmation = None;
      }
    } else {
      self.selection = devices.first().map(|item| item.object_path.clone());
      self.action = None;
      self.pane = Pane::Devices;
      self.confirmation = None;
    }
    self.devices = devices;
    self.keep_action_allowed();
  }

  /// Falls back to the first action when the selected one is not available.
  fn keep_action_allowed(&mut self) {
    let actions = self.actions();
    if !self.action.is_some_and(|kind| actions.contains(&kind)) {
      self.action = actions.first().copied();
    }
    if self.action.is_none() {
      self.pane = Pane::Devices;
    }
  }

  fn index(&self) -> Option<usize> {
    self
      .devices
      .iter()
      .position(|item| self.selection.as_deref() == Some(&item.object_path))
  }

  fn device(&self) -> Option<&Device> {
    self.index().map(|index| &self.devices[index])
  }

  /// Actions offered for the selected device.
  fn actions(&self) -> Vec<ActionKind> {
    self
      .device()
      .into_iter()
      .flat_map(device_entries)
      .map(|entry| entry.kind)
      .filter(|kind| !self.open_only || *kind == ActionKind::Open)
      .collect()
  }

  fn select_device(&mut self, index: usize) {
    let selection = self
      .devices
      .get(index)
      .map(|device| device.object_path.clone());
    if selection != self.selection {
      self.selection = selection;
      self.action = None;
      self.keep_action_allowed();
    }
  }

  fn navigate(&mut self, delta: isize) {
    match self.pane {
      Pane::Devices => {
        let index = step(self.index().unwrap_or(0), delta, self.devices.len());
        self.select_device(index);
      }
      Pane::Actions => {
        let actions = self.actions();
        let index = actions
          .iter()
          .position(|kind| Some(*kind) == self.action)
          .unwrap_or(0);
        self.action = actions.get(step(index, delta, actions.len())).copied();
      }
    }
  }

  fn switch_pane(&mut self) {
    self.pane = match self.pane {
      Pane::Devices if self.action.is_some() => Pane::Actions,
      _ => Pane::Devices,
    };
  }

  /// Runs an action, or asks first when it disconnects the device.
  fn activate(&mut self, kind: ActionKind) -> Option<Request> {
    let device = self
      .device()
      .filter(|device| allowed(device, kind))?
      .clone();
    if needs_confirmation(kind) {
      self.confirmation = Some((device, kind));
      return None;
    }
    Some(Request::Run(Box::new(device), kind))
  }

  fn confirm(&mut self) -> Option<Request> {
    let (device, kind) = self.confirmation.take()?;
    Some(Request::Run(Box::new(device), kind))
  }

  fn enter(&mut self) -> Option<Request> {
    if self.confirmation.is_some() {
      return self.confirm();
    }
    match self.pane {
      Pane::Devices if self.open_only => self.activate(ActionKind::Open),
      Pane::Devices => {
        self.switch_pane();
        None
      }
      Pane::Actions => self.action.and_then(|kind| self.activate(kind)),
    }
  }

  fn escape(&mut self) -> Option<Request> {
    if self.confirmation.take().is_some() {
      return None;
    }
    match self.pane {
      Pane::Actions => {
        self.pane = Pane::Devices;
        None
      }
      Pane::Devices => Some(Request::Close),
    }
  }

  /// Removes the result of the last action; a pending one stays visible.
  fn dismiss_status(&mut self) {
    if self.status != Status::Loading {
      self.status = Status::Idle;
    }
  }

  fn press(&mut self, key: KeyEvent) -> Option<Request> {
    let is_plain = key.modifiers == KeyModifiers::NONE;
    if !is_plain && key.code != KeyCode::BackTab {
      return None;
    }
    self.dismiss_status();
    let is_first_press = key.kind == KeyEventKind::Press;
    match key.code {
      KeyCode::Esc => return self.escape(),
      // A held key must not confirm the question it has just opened.
      KeyCode::Enter if is_first_press => return self.enter(),
      KeyCode::Char('r') if is_first_press => return Some(Request::Refresh),
      _ if self.confirmation.is_some() => {}
      KeyCode::Up => self.navigate(-1),
      KeyCode::Down => self.navigate(1),
      KeyCode::Tab | KeyCode::BackTab => self.switch_pane(),
      _ => {}
    }
    None
  }

  fn point(&mut self, mouse: MouseEvent, regions: &Regions) -> Option<Request> {
    let position = Position::new(mouse.column, mouse.row);
    let delta = match mouse.kind {
      MouseEventKind::ScrollUp => -1,
      MouseEventKind::ScrollDown => 1,
      MouseEventKind::Down(MouseButton::Left) => {
        let target = regions.target(position)?;
        self.dismiss_status();
        return self.click(target);
      }
      _ => return None,
    };
    if self.confirmation.is_none()
      && let Some(pane) = regions.pane(position)
    {
      self.dismiss_status();
      self.pane = pane;
      self.navigate(delta);
    }
    None
  }

  fn click(&mut self, target: Target) -> Option<Request> {
    match target {
      Target::Refresh => Some(Request::Refresh),
      Target::Device(index) => {
        self.confirmation = None;
        self.pane = Pane::Devices;
        self.select_device(index);
        None
      }
      Target::Action(kind) => {
        self.pane = Pane::Actions;
        self.action = Some(kind);
        self.activate(kind)
      }
      Target::Confirm => self.confirm(),
      Target::Cancel => {
        self.confirmation = None;
        None
      }
    }
  }

  /// Stores the result of an action. Returns true when the window should close.
  fn finish(&mut self, kind: ActionKind, result: Result<(), String>) -> bool {
    self.status = match result {
      Ok(()) if kind == ActionKind::Open => return true,
      Ok(()) if kind == ActionKind::Copy => Status::Done(i18n::tr("device.path_copied").to_owned()),
      Ok(()) => Status::Idle,
      Err(error) => Status::Error(error),
    };
    false
  }
}

fn step(index: usize, delta: isize, count: usize) -> usize {
  index
    .saturating_add_signed(delta)
    .min(count.saturating_sub(1))
}

fn same_target(old: &Device, new: &Device) -> bool {
  old.object_path == new.object_path
    && old.id_uuid == new.id_uuid
    && old.drive_path == new.drive_path
    && old.block == new.block
    && old.vendor == new.vendor
    && old.model == new.model
    && old.block_size == new.block_size
}

fn allowed(device: &Device, action: ActionKind) -> bool {
  device_entries(device)
    .iter()
    .any(|item| item.kind == action)
}

fn needs_confirmation(kind: ActionKind) -> bool {
  matches!(kind, ActionKind::Eject | ActionKind::PowerOff)
}

async fn perform(config: &Config, target: &Device, action: ActionKind) -> Result<(), String> {
  let devices = SnapshotHistory::default().read_result(config).await?;
  let fresh = devices
    .iter()
    .find(|item| same_target(target, item) && allowed(item, action))
    .ok_or_else(|| i18n::tr("device.device_disconnected").to_owned())?;
  Actions::new(config)
    .perform_result(action, fresh)
    .await
    .map_err(|error| match error {
      ActionError::Unavailable => i18n::tr("device.device_disconnected").to_owned(),
      ActionError::Failed(message) => message,
    })
}

/// Background task that reports the devices. It stops when dropped.
struct Watcher {
  config: Arc<Config>,
  updates: mpsc::Sender<Update>,
  refresh_request: Arc<Notify>,
  task: JoinHandle<()>,
}

impl Watcher {
  fn new(config: Arc<Config>, updates: mpsc::Sender<Update>) -> Self {
    let refresh_request = Arc::default();
    let task = Self::spawn(&config, &updates, &refresh_request);
    Self {
      config,
      updates,
      refresh_request,
      task,
    }
  }

  fn spawn(
    config: &Arc<Config>,
    updates: &mpsc::Sender<Update>,
    refresh_request: &Arc<Notify>,
  ) -> JoinHandle<()> {
    let config = Arc::clone(config);
    let updates = updates.clone();
    let refresh_request = Arc::clone(refresh_request);
    tokio::spawn(async move {
      let result = Monitor::for_picker(&config, refresh_request)
        .run(|devices| {
          let _ = updates.send(Update::Devices(devices.to_vec()));
        })
        .await;
      let _ = updates.send(Update::MonitorStopped(result.is_ok()));
    })
  }

  /// Reads the devices again, starting the monitor if it has failed.
  fn refresh(&mut self) {
    if self.task.is_finished() {
      self.task = Self::spawn(&self.config, &self.updates, &self.refresh_request);
    } else {
      self.refresh_request.notify_one();
    }
  }
}

impl Drop for Watcher {
  fn drop(&mut self) {
    self.task.abort();
  }
}

struct Job {
  kind: ActionKind,
  result: mpsc::Receiver<Result<(), String>>,
}

impl Job {
  fn start(config: &Arc<Config>, device: Device, kind: ActionKind) -> Self {
    let config = Arc::clone(config);
    let (sender, result) = mpsc::channel();
    tokio::spawn(async move {
      let _ = sender.send(perform(&config, &device, kind).await);
    });
    Self { kind, result }
  }

  fn poll(&self) -> Option<Result<(), String>> {
    match self.result.try_recv() {
      Ok(result) => Some(result),
      Err(mpsc::TryRecvError::Disconnected) => Some(Err(
        i18n::tr("device.cannot_open_the_storage_menu").to_owned(),
      )),
      Err(mpsc::TryRecvError::Empty) => None,
    }
  }
}

pub(super) fn run(config: Config, open_only: bool) -> io::Result<()> {
  let config = Arc::new(config);
  let (sender, updates) = mpsc::channel();
  let mut watcher = Watcher::new(Arc::clone(&config), sender);
  let locale = argvus_i18n::user_locale();
  let labels = view::Labels {
    hints: Lang::for_domain(&locale, "clipboard"),
    controls: Lang::for_domain(&locale, "control-center"),
  };
  let mut theme = argvus_theme::LiveTheme::default();
  let mut state = State::new(open_only);
  let mut regions = Regions::default();
  let mut job = None::<Job>;
  let mut dirty = true;
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    dirty |= theme.refresh();
    while let Ok(update) = updates.try_recv() {
      match update {
        Update::Devices(devices) => {
          state.offline = false;
          state.replace_devices(devices);
          if job.is_none() && state.status == Status::Loading {
            state.status = Status::Idle;
          }
        }
        Update::MonitorStopped(true) => return Ok(()),
        Update::MonitorStopped(false) => {
          state.offline = true;
          state.replace_devices(Vec::new());
          if job.is_none() {
            state.status = Status::Idle;
          }
        }
      }
      dirty = true;
    }
    if let Some((kind, result)) = job
      .as_ref()
      .and_then(|job| job.poll().map(|result| (job.kind, result)))
    {
      if state.finish(kind, result) {
        return Ok(());
      }
      job = None;
      dirty = true;
    }
    if dirty {
      terminal
        .terminal_mut()
        .draw(|frame| regions = view::draw(frame, &theme, &state, labels))?;
      state.scroll = regions.scroll;
      dirty = false;
    }
    if !event::poll(Duration::from_millis(100))? {
      continue;
    }
    let input = event::read()?;
    if matches!(input, Event::Resize(_, _)) {
      dirty = true;
      continue;
    }
    if job.is_some() {
      continue;
    }
    let request = match input {
      Event::Key(key) if key.kind != KeyEventKind::Release => state.press(key),
      // Movement is reported too and never changes the screen.
      Event::Mouse(mouse) if !matches!(mouse.kind, MouseEventKind::Moved) => {
        state.point(mouse, &regions)
      }
      _ => continue,
    };
    dirty = true;
    match request {
      Some(Request::Close) => return Ok(()),
      Some(Request::Refresh) => {
        state.status = Status::Loading;
        watcher.refresh();
      }
      Some(Request::Run(device, kind)) => {
        state.status = Status::Loading;
        job = Some(Job::start(&config, *device, kind));
      }
      None => {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn usb(name: &str) -> Device {
    Device {
      object_path: format!("/block/{name}"),
      name: name.into(),
      mounted: true,
      mount_point: format!("/run/media/{name}"),
      ejectable: true,
      ..Default::default()
    }
  }

  fn state(open_only: bool) -> State {
    let mut state = State::new(open_only);
    state.replace_devices(vec![usb("first"), usb("second")]);
    state
  }

  fn press(state: &mut State, code: KeyCode) -> Option<Request> {
    state.press(KeyEvent::new(code, KeyModifiers::NONE))
  }

  #[test]
  fn hotplug_cancels_confirmation_even_if_a_block_path_is_reused() {
    let first = Device {
      insertion_seq: 1,
      ..usb("sdb")
    };
    let mut state = State::default();
    state.replace_devices(vec![first.clone()]);
    state.pane = Pane::Actions;
    state.action = Some(ActionKind::Eject);
    state.confirmation = Some((first.clone(), ActionKind::Eject));
    state.replace_devices(vec![Device {
      insertion_seq: 2,
      ..first
    }]);
    assert!(state.confirmation.is_none());
    assert_eq!(state.pane, Pane::Devices);
    assert_eq!(state.action, Some(ActionKind::Open));
  }

  #[test]
  fn enter_moves_to_the_actions_and_then_runs_the_selected_one() {
    let mut state = state(false);
    assert_eq!(press(&mut state, KeyCode::Down), None);
    assert_eq!(press(&mut state, KeyCode::Enter), None);
    assert_eq!(state.pane, Pane::Actions);
    press(&mut state, KeyCode::Down);
    assert_eq!(
      press(&mut state, KeyCode::Enter),
      Some(Request::Run(Box::new(usb("second")), ActionKind::Unmount))
    );
  }

  #[test]
  fn tab_switches_panes_and_escape_goes_back_before_closing() {
    let mut state = state(false);
    press(&mut state, KeyCode::Tab);
    assert_eq!(state.pane, Pane::Actions);
    state.press(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
    assert_eq!(state.pane, Pane::Devices);
    press(&mut state, KeyCode::Tab);
    assert_eq!(press(&mut state, KeyCode::Esc), None);
    assert_eq!(press(&mut state, KeyCode::Esc), Some(Request::Close));
  }

  #[test]
  fn eject_runs_only_after_a_confirmation() {
    let mut state = state(false);
    assert_eq!(state.click(Target::Action(ActionKind::Eject)), None);
    assert!(state.confirmation.is_some());
    // Navigation and a held Enter do not answer the question.
    press(&mut state, KeyCode::Down);
    let held = KeyEvent::new_with_kind(KeyCode::Enter, KeyModifiers::NONE, KeyEventKind::Repeat);
    assert_eq!(state.press(held), None);
    assert!(state.confirmation.is_some());
    assert_eq!(press(&mut state, KeyCode::Esc), None);
    assert!(state.confirmation.is_none());
    press(&mut state, KeyCode::Enter);
    assert_eq!(
      press(&mut state, KeyCode::Enter),
      Some(Request::Run(Box::new(usb("first")), ActionKind::Eject))
    );
  }

  #[test]
  fn update_keeps_the_selection_and_replaces_an_unavailable_action() {
    let mut state = state(false);
    press(&mut state, KeyCode::Down);
    press(&mut state, KeyCode::Enter);
    press(&mut state, KeyCode::Down);
    assert_eq!(state.action, Some(ActionKind::Unmount));
    let unmounted = Device {
      mounted: false,
      mount_point: String::new(),
      ..usb("second")
    };
    state.replace_devices(vec![unmounted, usb("first")]);
    assert_eq!(state.index(), Some(0));
    assert_eq!(state.pane, Pane::Actions);
    assert_eq!(state.action, Some(ActionKind::Open));
  }

  #[test]
  fn open_only_mode_opens_from_the_list_and_skips_locked_devices() {
    let mut opening = state(true);
    assert_eq!(opening.actions(), [ActionKind::Open]);
    assert_eq!(
      press(&mut opening, KeyCode::Enter),
      Some(Request::Run(Box::new(usb("first")), ActionKind::Open))
    );
    let mut locked = State::new(true);
    locked.replace_devices(vec![Device {
      object_path: "/block/luks".into(),
      encrypted: true,
      locked: true,
      ..Default::default()
    }]);
    assert_eq!(press(&mut locked, KeyCode::Enter), None);
    press(&mut locked, KeyCode::Tab);
    assert_eq!(locked.pane, Pane::Devices);
  }

  #[test]
  fn result_stays_until_the_next_key_and_open_closes_the_window() {
    let mut state = state(false);
    assert!(state.finish(ActionKind::Open, Ok(())));
    assert!(!state.finish(ActionKind::Open, Err("busy".into())));
    assert_eq!(state.status, Status::Error("busy".into()));
    press(&mut state, KeyCode::Down);
    assert_eq!(state.status, Status::Idle);
  }
}
