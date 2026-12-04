use crate::{
  SnapshotHistory,
  actions::{ActionError, ActionKind, Actions},
  config::Config,
  device::Device,
  gui::entries::{action_label, action_tooltip, device_entries, device_title},
  i18n,
  monitor::Monitor,
};
use argvus_i18n::{Lang, tr};
use argvus_tui::{
  picker,
  terminal::{TerminalGuard, install_panic_hook},
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{style::Style, text::Line};
use std::{
  io,
  sync::{Arc, mpsc},
  time::Duration,
};

enum Update {
  Devices(Vec<Device>),
  MonitorStopped(bool),
}

#[derive(Default)]
struct State {
  devices: Vec<Device>,
  selection: Option<String>,
  action: Option<ActionKind>,
  confirmation: Option<(Device, ActionKind)>,
}

impl State {
  fn replace_devices(&mut self, devices: Vec<Device>) {
    let current = self.device();
    let kept = current.and_then(|current| {
      devices
        .iter()
        .find(|item| same_target(current, item) && current.insertion_seq == item.insertion_seq)
    });
    if kept.is_none() {
      self.selection = devices.first().map(|item| item.object_path.clone());
      self.action = None;
      self.confirmation = None;
    } else if let Some(device) = kept {
      if self.action.is_some_and(|kind| !allowed(device, kind)) {
        self.action = device_entries(device).first().map(|entry| entry.kind);
      }
      if let Some((pending, kind)) = &self.confirmation
        && (!same_target(pending, device) || !allowed(device, *kind))
      {
        self.confirmation = None;
      }
    }
    self.devices = devices;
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

  fn navigate(&mut self, delta: isize) {
    if let Some(kind) = self.action
      && let Some(device) = self.device()
    {
      let actions = device_entries(device);
      let index = actions
        .iter()
        .position(|item| item.kind == kind)
        .unwrap_or(0);
      self.action = actions
        .get(step(index, delta, actions.len()))
        .map(|item| item.kind);
    } else {
      self.selection = self
        .devices
        .get(step(self.index().unwrap_or(0), delta, self.devices.len()))
        .map(|item| item.object_path.clone());
    }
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

pub(super) fn run(config: Config, open_only: bool) -> io::Result<()> {
  let config = Arc::new(config);
  let monitored = Arc::clone(&config);
  let (sender, receiver) = mpsc::channel();
  let monitor_task = tokio::spawn(async move {
    let result = Monitor::for_picker(&monitored)
      .run(|devices| {
        let _ = sender.send(Update::Devices(devices.to_vec()));
      })
      .await;
    let _ = sender.send(Update::MonitorStopped(result.is_ok()));
  });
  let result = run_view(&config, &receiver, open_only);
  monitor_task.abort();
  result
}

fn run_view(
  config: &Arc<Config>,
  updates: &mpsc::Receiver<Update>,
  open_only: bool,
) -> io::Result<()> {
  let locale = argvus_i18n::user_locale();
  let hints = Lang::for_domain(&locale, "clipboard");
  let controls = Lang::for_domain(&locale, "control-center");
  let mut theme = argvus_theme::LiveTheme::default();
  let mut state = State::default();
  let mut job = None::<(ActionKind, mpsc::Receiver<Result<(), String>>)>;
  let loading = tr(hints, "loading");
  let mut status = Some((loading.to_owned(), false));
  let mut dirty = true;
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    dirty |= theme.refresh();
    while let Ok(update) = updates.try_recv() {
      match update {
        Update::Devices(devices) => {
          state.replace_devices(devices);
          if job.is_none()
            && status
              .as_ref()
              .is_some_and(|(message, _)| message == loading)
          {
            status = None;
          }
        }
        Update::MonitorStopped(true) => return Ok(()),
        Update::MonitorStopped(false) => {
          state.replace_devices(Vec::new());
          status = Some((
            i18n::tr("device.cannot_connect_to_system_bus").to_owned(),
            true,
          ));
        }
      }
      dirty = true;
    }
    if let Some((kind, result)) = &job {
      let result = match result.try_recv() {
        Ok(value) => Some(value),
        Err(mpsc::TryRecvError::Disconnected) => Some(Err(
          i18n::tr("device.cannot_open_the_storage_menu").to_owned(),
        )),
        Err(mpsc::TryRecvError::Empty) => None,
      };
      if let Some(result) = result {
        status = match result {
          Ok(()) if *kind == ActionKind::Open => return Ok(()),
          Ok(()) if *kind == ActionKind::Copy => {
            Some((i18n::tr("device.path_copied").to_owned(), false))
          }
          Ok(()) => None,
          Err(error) => Some((error, true)),
        };
        job = None;
        dirty = true;
      }
    }
    if dirty {
      terminal.terminal_mut().draw(|frame| {
        let Some(view) = picker::layout(
          frame,
          &theme,
          i18n::tr("device.removable_devices"),
          1,
          tr(controls, "control_center.terminal_window_is_too_small"),
        ) else {
          return;
        };
        let device = state.device();
        if let Some(kind) = state.action {
          picker::results(
            frame,
            view.results,
            &theme,
            device
              .into_iter()
              .flat_map(device_entries)
              .map(|item| Line::from(action_label(item.kind))),
            device.and_then(|device| {
              device_entries(device)
                .iter()
                .position(|item| item.kind == kind)
            }),
          );
        } else {
          picker::results(
            frame,
            view.results,
            &theme,
            state
              .devices
              .iter()
              .map(|device| Line::from(device_title(device))),
            state.index(),
          );
        }
        let detail = if let Some((device, kind)) = &state.confirmation {
          vec![
            Line::styled(action_tooltip(*kind), picker::accent(&theme)),
            Line::from(device_title(device)),
          ]
        } else if let Some((message, error)) = &status {
          vec![Line::styled(
            message,
            Style::new().fg(if *error { theme.error } else { theme.muted }),
          )]
        } else if let Some(device) = device {
          let mut lines = vec![Line::styled(&device.name, picker::accent(&theme))];
          if let Some(kind) = state.action {
            lines.push(Line::from(action_tooltip(kind)));
          }
          lines.push(Line::from(device.block.as_str()));
          if !device.mount_point.is_empty() {
            lines.push(Line::from(device.mount_point.as_str()));
          }
          lines
        } else {
          vec![Line::styled(
            i18n::tr("device.no_removable_storage_devices"),
            Style::new().fg(theme.muted),
          )]
        };
        picker::preview(frame, view.preview, &theme, detail);
        let navigate = tr(hints, "navigate");
        let back = tr(controls, "control_center.hint.back");
        let default_actions = [
          ("↑↓", navigate),
          (
            "Enter",
            if open_only {
              i18n::tr("device.open")
            } else {
              tr(controls, "control_center.hint.select")
            },
          ),
          ("Esc", tr(hints, "close")),
        ];
        let device_actions = [
          ("↑↓", navigate),
          ("Enter", tr(controls, "control_center.hint.run")),
          ("Esc", back),
        ];
        let confirm_actions = [
          ("Enter", tr(controls, "control_center.hint.confirm")),
          ("Esc", tr(hints, "cancel")),
        ];
        let actions = if state.confirmation.is_some() {
          &confirm_actions[..]
        } else if state.action.is_some() {
          &device_actions[..]
        } else {
          &default_actions[..]
        };
        picker::footer(frame, view.footer, &theme, actions);
      })?;
      dirty = false;
    }
    if !event::poll(Duration::from_millis(100))? {
      continue;
    }
    let key = match event::read()? {
      Event::Resize(_, _) => {
        dirty = true;
        continue;
      }
      Event::Key(key)
        if key.kind != KeyEventKind::Release && key.modifiers == KeyModifiers::NONE =>
      {
        key
      }
      _ => continue,
    };
    if job.is_some() {
      continue;
    }
    match key.code {
      KeyCode::Esc if state.confirmation.is_some() => state.confirmation = None,
      KeyCode::Esc if state.action.is_some() => state.action = None,
      KeyCode::Esc => return Ok(()),
      KeyCode::Enter if key.kind == KeyEventKind::Press => {
        let requested = if let Some(pending) = state.confirmation.take() {
          Some(pending)
        } else if let Some((device, kind)) = state.device().cloned().zip(state.action) {
          if matches!(kind, ActionKind::Eject | ActionKind::PowerOff) {
            state.confirmation = Some((device, kind));
            None
          } else {
            Some((device, kind))
          }
        } else if open_only {
          state
            .device()
            .filter(|device| allowed(device, ActionKind::Open))
            .map(|device| (device.clone(), ActionKind::Open))
        } else {
          state.action = state
            .device()
            .and_then(|device| device_entries(device).first().map(|entry| entry.kind));
          None
        };
        if let Some((device, kind)) = requested {
          let config = Arc::clone(config);
          let (sender, receiver) = mpsc::channel();
          tokio::spawn(async move {
            let _ = sender.send(perform(&config, &device, kind).await);
          });
          status = Some((loading.to_owned(), false));
          job = Some((kind, receiver));
        }
      }
      KeyCode::Up if state.confirmation.is_none() => state.navigate(-1),
      KeyCode::Down if state.confirmation.is_none() => state.navigate(1),
      _ => {}
    }
    dirty = true;
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn hotplug_cancels_confirmation_even_if_a_block_path_is_reused() {
    let first = Device {
      object_path: "/block/sdb".into(),
      insertion_seq: 1,
      ejectable: true,
      ..Default::default()
    };
    let mut state = State::default();
    state.replace_devices(vec![first.clone()]);
    state.action = Some(ActionKind::Eject);
    state.confirmation = Some((first.clone(), ActionKind::Eject));
    state.replace_devices(vec![Device {
      insertion_seq: 2,
      ..first
    }]);
    assert!(state.confirmation.is_none());
    assert!(state.action.is_none());
  }
}
