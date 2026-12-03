use super::*;
use crate::microphone::{Capture, Source, discover};
use argvus_control_center_core::capabilities::resolve_executable;
use ratatui::{
  layout::{Constraint, Layout, Rect},
  style::Style,
  widgets::Gauge,
};

pub(super) const LABEL: &str = "control_center.microphone_test";

#[derive(Default)]
pub(super) struct MicrophoneTest {
  sources: Vec<Source>,
  source: usize,
  load: Option<JobHandle<Vec<Source>>>,
  capture: Option<Capture>,
  peak: Option<u16>,
}

impl AudioApp {
  pub fn open(&mut self, page: AudioPage) {
    self.cancel_microphone_test();
    self.page = page;
    self.selected.index = 0;
    if page == AudioPage::MicrophoneTest {
      self.microphone = MicrophoneTest::default();
      self.reload_microphones();
    } else {
      self.reload();
    }
  }

  pub fn cancel_microphone_test(&mut self) {
    if let Some(capture) = &mut self.microphone.capture {
      capture.stop();
    }
    if let Some(load) = self.microphone.load.take() {
      load.cancel();
    }
    self.microphone.peak = None;
  }

  fn reload_microphones(&mut self) {
    if self.microphone.load.is_some() {
      return;
    }
    if let Some(capture) = &mut self.microphone.capture {
      capture.stop();
    }
    self.microphone.peak = None;
    self.status = Some(StatusMessage {
      kind: StatusKind::Info,
      text: tr(self.lang, "control_center.loading_audio").into(),
    });
    self.microphone.load = Some(self.jobs.spawn(|_| discover()));
  }

  pub(super) fn poll_microphone(&mut self) -> bool {
    let mut changed = false;
    if let Some(load) = &self.microphone.load
      && let JobState::Finished(result) = load.try_state()
    {
      self.microphone.load = None;
      let selected = self
        .microphone
        .sources
        .get(self.microphone.source)
        .map(|source| source.serial);
      self.microphone.sources.clear();
      self.status = None;
      match result {
        Ok(sources) => {
          self.microphone.source = sources
            .iter()
            .position(|source| Some(source.serial) == selected)
            .or_else(|| sources.iter().position(|source| source.default))
            .unwrap_or(0);
          self.microphone.sources = sources;
        }
        Err(error) => {
          argvus_control_center_core::diagnostics::error(&error);
          self.error(tr(
            self.lang,
            "control_center.microphone_test_discovery_failed",
          ));
        }
      }
      changed = true;
    }

    if let Some(capture) = &mut self.microphone.capture {
      if let Some(result) = capture.poll() {
        let stopping = capture.stopping;
        self.microphone.capture = None;
        self.microphone.peak = None;
        if let Err(error) = result
          && !stopping
        {
          argvus_control_center_core::diagnostics::error(&error);
          self.error(tr(
            self.lang,
            "control_center.microphone_test_capture_failed",
          ));
        }
        changed = true;
      } else if !capture.stopping && capture.peak() != self.microphone.peak {
        self.microphone.peak = capture.peak();
        changed = true;
      }
    }
    changed
  }

  pub(super) fn handle_microphone(&mut self, key: KeyCode) {
    match key {
      KeyCode::Esc => {
        self.cancel_microphone_test();
        self.status = None;
        self.page = AudioPage::Input;
        self.selected.index = 0;
      }
      KeyCode::Char('r') => self.reload_microphones(),
      KeyCode::Left | KeyCode::Right
        if self.selected.index == 0
          && self.microphone.capture.is_none()
          && self.microphone.load.is_none() =>
      {
        let maximum = self.microphone.sources.len().saturating_sub(1);
        self.microphone.source = if key == KeyCode::Left {
          self.microphone.source.saturating_sub(1)
        } else {
          self.microphone.source.saturating_add(1).min(maximum)
        };
      }
      KeyCode::Enter if self.selected.index == 1 => self.toggle_capture(),
      _ => {
        self.selected.handle(key, 2, 2);
      }
    }
  }

  fn toggle_capture(&mut self) {
    if let Some(capture) = &mut self.microphone.capture {
      capture.stop();
      self.microphone.peak = None;
      return;
    }
    if self.microphone.load.is_some() {
      return;
    }
    let Some(source) = self.microphone.sources.get(self.microphone.source) else {
      return;
    };
    let (Some(recorder), Some(player)) = (
      resolve_executable("pw-record"),
      resolve_executable("pw-play"),
    ) else {
      self.error(tr(
        self.lang,
        "control_center.microphone_test_missing_recorder",
      ));
      return;
    };
    self.status = None;
    self.microphone.capture = Some(Capture::start(&self.jobs, recorder, player, source.serial));
  }

  pub(super) fn microphone_rows(&self) -> Vec<String> {
    let source = self.microphone.sources.get(self.microphone.source);
    let label = source
      .map(|source| source.label.as_str())
      .unwrap_or_else(|| tr(self.lang, "control_center.no_input_found"));
    let action = match &self.microphone.capture {
      Some(capture) if capture.stopping => "control_center.microphone_test_stopping",
      Some(_) => "control_center.microphone_test_stop",
      None => "control_center.microphone_test_start",
    };
    vec![
      format!("{}  ·  {label}", tr(self.lang, "control_center.input")),
      tr(self.lang, action).into(),
    ]
  }

  pub(super) fn draw_microphone(&self, frame: &mut Frame, body: Rect) {
    let [controls, level] =
      Layout::vertical([Constraint::Length(2), Constraint::Length(1)]).areas(body);
    list(
      frame,
      controls,
      &self.theme,
      &self.microphone_rows(),
      self.selected.index,
    );
    let Some(capture) = self
      .microphone
      .capture
      .as_ref()
      .filter(|capture| !capture.stopping)
    else {
      return;
    };
    if let Some(peak) = self.microphone.peak {
      let db = 20.0 * (f64::from(peak) / 32768.0).log10();
      let label = if peak == 0 {
        "−∞ dBFS".into()
      } else {
        format!("{db:.1} dBFS")
      };
      frame.render_widget(
        Gauge::default()
          .ratio(((db + 60.0) / 60.0).clamp(0.0, 1.0))
          .label(label)
          .gauge_style(
            Style::default()
              .fg(self.theme.selected_background)
              .bg(self.theme.background),
          ),
        level,
      );
    } else if !capture.stopping {
      readonly(
        frame,
        level,
        &self.theme,
        &[Line::from(tr(
          self.lang,
          "control_center.microphone_test_connecting",
        ))],
      );
    }
  }
}
