//! Terminal UI rendering and interaction of the Bluetooth page.
use crate::{
  agent::AgentHandle,
  backend::BluetoothBackend,
  model::{
    AgentEvent, AgentPrompt, AgentReply, BluetoothPage, BluetoothSnapshot, Device, PromptStep,
  },
};
use argvus_control_center_core::navigation::{HomeCardId, join};
use argvus_control_center_core::{
  capabilities::Capabilities,
  jobs::{JobHandle, JobManager, JobState},
  process::SystemProcessRunner,
};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  action_buttons::ActionButton as BarButton,
  buttons::{Button, ButtonKind},
  chrome::centered,
  components::{
    ConfirmationDialog, ConfirmationOutcome, ConfirmationState, StatusKind, StatusMessage,
    draw_confirmation,
  },
  hints::action_bar_hints,
  page::{Selection, described_rows},
  screen::Screen,
};
use crossterm::event::KeyCode;
use ratatui::{
  Frame,
  layout::Alignment,
  style::{Modifier, Style},
  text::{Line, Span},
  widgets::{Block, Clear, Paragraph, Wrap},
};

mod input;
mod jobs;
mod render;

pub struct BluetoothApp {
  pub page: BluetoothPage,
  selected: Selection,
  on_buttons: bool,
  button_selected: usize,
  button_from: Option<usize>,
  snapshot: BluetoothSnapshot,
  job: Option<JobHandle<Result<BluetoothSnapshot, String>>>,
  action: Option<JobHandle<Result<String, String>>>,
  jobs: JobManager,
  lang: Lang,
  theme: Theme,
  capabilities: Capabilities,
  status: Option<StatusMessage>,
  confirm_remove: Option<String>,
  confirmation: ConfirmationState,
  scanning: bool,
  agent: Option<AgentHandle>,
  agent_ready: bool,
  prompt: Option<AgentPrompt>,
  prompt_confirm: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActionButton {
  Power,
  Discoverable,
  Pair,
  Connect,
  Disconnect,
  Trust,
  Remove,
}

impl BluetoothApp {
  /// Whether exiting could abandon an operation whose result is still pending.
  pub fn has_pending_action(&self) -> bool {
    self.action.is_some()
  }

  /// Replaces the semantic theme used by this page.
  pub fn set_theme(&mut self, theme: &Theme) {
    self.theme = theme.clone();
  }

  pub fn new(lang: Lang, theme: Theme, capabilities: Capabilities) -> Self {
    Self {
      page: BluetoothPage::Home,
      selected: Selection::default(),
      on_buttons: false,
      button_selected: 0,
      button_from: None,
      snapshot: Default::default(),
      job: None,
      action: None,
      jobs: JobManager::default(),
      lang,
      theme,
      capabilities,
      status: None,
      confirm_remove: None,
      confirmation: ConfirmationState::default(),
      scanning: false,
      agent: None,
      agent_ready: false,
      prompt: None,
      prompt_confirm: false,
    }
  }
  fn row_count(&self) -> usize {
    match self.page {
      BluetoothPage::Home => 3,
      BluetoothPage::State => 2,
      BluetoothPage::Devices | BluetoothPage::Pair => self.snapshot.devices.len(),
    }
  }
  fn act_device(&mut self, action: &'static str) {
    if let Some(device) = self.selected_device() {
      self.act_device_at(action, device.address.clone());
    }
  }
  fn act_device_at(&mut self, action: &'static str, address: String) {
    let message = tr(self.lang, "control_center.bluetooth_operation_completed").into();
    self.start_action(move |backend| backend.action(&address, action), message);
  }
  fn act_pair(&mut self) {
    if self.action.is_some() {
      return;
    }
    let Some(d) = self.selected_device() else {
      return;
    };
    let address = d.address.clone();
    let via_agent = self.agent_ready;
    let msg = tr(self.lang, "control_center.device_paired").into();
    self.start_action(move |b| b.pair(&address, via_agent), msg);
  }
  fn open_agent(&mut self) {
    if self.agent.is_some() {
      return;
    }
    self.agent_ready = false;
    self.agent = Some(AgentHandle::start());
  }
  fn stop_agent(&mut self) {
    self.prompt = None;
    self.prompt_confirm = false;
    self.agent_ready = false;
    if let Some(mut agent) = self.agent.take() {
      agent.unregister();
    }
  }
  fn open_prompt(&mut self, event: AgentEvent) {
    if self.prompt.is_some() {
      return;
    }
    if let Some(prompt) = AgentPrompt::from_event(event) {
      self.prompt = Some(prompt);
      self.prompt_confirm = false;
    }
  }
  fn toggle_buttons(&mut self, backwards: bool) {
    let count = self.buttons().len();
    if count == 0 {
      return;
    }
    let current = self.on_buttons.then_some(self.button_selected);
    if let Some(next) = argvus_tui::action_buttons::next_action_focus(current, backwards, 0..count)
    {
      if !self.on_buttons {
        self.button_from = Some(self.selected.index);
      }
      self.button_selected = next;
      self.on_buttons = true;
    } else {
      self.on_buttons = false;
      if let Some(index) = self.button_from.take() {
        self.selected.index = index;
      }
    }
  }
  fn activate_button(&mut self) {
    let actions = self.buttons();
    let Some((action, _)) = actions.get(self.button_selected) else {
      return;
    };
    match *action {
      ActionButton::Power => {
        let on = !self
          .snapshot
          .adapter
          .as_ref()
          .map(|a| a.powered)
          .unwrap_or(false);
        self.start_action(
          move |b| b.power(on),
          tr(self.lang, "control_center.adapter_state_changed").into(),
        );
      }
      ActionButton::Discoverable => {
        let on = !self
          .snapshot
          .adapter
          .as_ref()
          .map(|a| a.discoverable)
          .unwrap_or(false);
        self.start_action(
          move |b| b.discoverable(on),
          tr(self.lang, "control_center.discoverability_changed").into(),
        );
      }
      ActionButton::Pair => self.act_pair(),
      ActionButton::Connect => self.act_device("connect"),
      ActionButton::Disconnect => self.act_device("disconnect"),
      ActionButton::Trust => {
        let action = if self.selected_device().map(|d| d.trusted).unwrap_or(false) {
          "untrust"
        } else {
          "trust"
        };
        self.act_device(action);
      }
      ActionButton::Remove => {
        self.confirm_remove = self.selected_device().map(|device| device.address.clone())
      }
    }
  }
  fn buttons(&self) -> Vec<(ActionButton, Button)> {
    match self.page {
      BluetoothPage::State => vec![
        (
          ActionButton::Power,
          Button::new(
            tr(self.lang, "control_center.power_f27008"),
            ButtonKind::Secondary,
          ),
        ),
        (
          ActionButton::Discoverable,
          Button::new(
            tr(self.lang, "control_center.discoverable"),
            ButtonKind::Secondary,
          ),
        ),
      ],
      BluetoothPage::Devices => vec![
        (
          ActionButton::Connect,
          Button::new(tr(self.lang, "control_center.connect"), ButtonKind::Primary),
        ),
        (
          ActionButton::Disconnect,
          Button::new(
            tr(self.lang, "control_center.disconnect"),
            ButtonKind::Secondary,
          ),
        ),
        (
          ActionButton::Trust,
          Button::new(tr(self.lang, "control_center.trust"), ButtonKind::Secondary),
        ),
        (
          ActionButton::Remove,
          Button::new(tr(self.lang, "control_center.remove"), ButtonKind::Danger),
        ),
      ],
      BluetoothPage::Pair => vec![
        (
          ActionButton::Pair,
          Button::new(tr(self.lang, "control_center.pair"), ButtonKind::Primary),
        ),
        (
          ActionButton::Connect,
          Button::new(
            tr(self.lang, "control_center.connect"),
            ButtonKind::Secondary,
          ),
        ),
        (
          ActionButton::Disconnect,
          Button::new(
            tr(self.lang, "control_center.disconnect"),
            ButtonKind::Secondary,
          ),
        ),
        (
          ActionButton::Trust,
          Button::new(tr(self.lang, "control_center.trust"), ButtonKind::Secondary),
        ),
        (
          ActionButton::Remove,
          Button::new(tr(self.lang, "control_center.remove"), ButtonKind::Danger),
        ),
      ],
      BluetoothPage::Home => Vec::new(),
    }
  }
}

impl BluetoothApp {
  pub fn onboarding_ready(&self) -> bool {
    self.action.is_none() && self.confirm_remove.is_none()
  }
}

#[cfg(test)]
mod audit_p6_tests {
  use super::*;
  #[test]
  fn removal_confirmation_owns_original_device_address() {
    let mut app = BluetoothApp::new(
      Lang::for_locale("en-US"),
      Theme::load(),
      Capabilities::default(),
    );
    app.page = BluetoothPage::Devices;
    let address = "AA:BB:CC:DD:EE:01";
    app.snapshot.devices = vec![
      Device {
        address: address.into(),
        ..Default::default()
      },
      Device {
        address: "AA:BB:CC:DD:EE:02".into(),
        ..Default::default()
      },
    ];
    app.button_selected = app
      .buttons()
      .iter()
      .position(|(action, _)| matches!(action, ActionButton::Remove))
      .unwrap();
    app.activate_button();
    app.snapshot.devices.swap(0, 1);
    assert_eq!(app.confirm_remove.as_deref(), Some(address));
    app.snapshot.devices.clear();
    app.handle(KeyCode::Tab);
    app.handle(KeyCode::Enter);
    assert!(app.confirm_remove.is_none());
    assert!(app.action.is_some());
  }
}
