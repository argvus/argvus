//! Inference settings screen: global values and per-model overrides, where
//! each effective value comes from, and the equivalent runtime command.

use std::sync::mpsc;

use argvus_ferret::settings::{
  Backend, Group, Kind, Options, PARAMETERS, Parameter, Source, display,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};
use serde_json::Value;

use super::config::{self, InferenceSettings};
use super::tr;

/// The layer that edits write to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
  Global,
  /// Overrides of the model selected in the composer.
  Model,
}

/// What the conversation screen does after a key.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Action {
  None,
  Close,
  Save,
  Copy(String),
}

type Devices = Vec<(String, String)>;

pub(super) struct SettingsView {
  /// The edited copy; the conversation keeps the saved settings.
  pub settings: InferenceSettings,
  original: InferenceSettings,
  model: String,
  backend: Backend,
  scope: Scope,
  /// Index into [`PARAMETERS`].
  selected: usize,
  editing: Option<String>,
  confirm_discard: bool,
  pub message: Option<String>,
  devices: Devices,
  probe: Option<mpsc::Receiver<Devices>>,
}

impl SettingsView {
  /// Open the screen for the model in the composer and list the
  /// `llama-server` devices in the background.
  pub fn open(settings: &InferenceSettings, model: &str) -> Self {
    let (sender, probe) = mpsc::channel();
    std::thread::spawn(move || {
      let _ = sender.send(probe_devices());
    });
    Self::new(settings, model, Some(probe))
  }

  fn new(
    settings: &InferenceSettings,
    model: &str,
    probe: Option<mpsc::Receiver<Devices>>,
  ) -> Self {
    let model = model.trim().to_owned();
    Self {
      settings: settings.clone(),
      original: settings.clone(),
      backend: config::backend(&model),
      model,
      scope: Scope::Global,
      selected: 0,
      editing: None,
      confirm_discard: false,
      message: None,
      devices: Vec::new(),
      probe,
    }
  }

  pub fn changed(&self) -> bool {
    self.settings != self.original
  }

  pub fn command(&self) -> String {
    config::equivalent_command(&self.settings, &self.model)
  }

  pub fn paste(&mut self, text: &str) {
    if let Some(buffer) = &mut self.editing {
      buffer.push_str(&text.replace(['\r', '\n'], " "));
    }
  }

  pub fn handle(&mut self, key: KeyEvent) -> Action {
    if let Some(buffer) = &mut self.editing {
      match key.code {
        KeyCode::Esc => {
          self.editing = None;
          self.message = None;
        }
        KeyCode::Enter => {
          let text = buffer.trim().to_owned();
          self.editing = None;
          self.commit(&text);
        }
        KeyCode::Backspace => {
          buffer.pop();
        }
        KeyCode::Char(character)
          if !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
        {
          buffer.push(character);
        }
        _ => {}
      }
      return Action::None;
    }
    if self.confirm_discard {
      self.confirm_discard = false;
      return if key.code == KeyCode::Enter {
        Action::Close
      } else {
        Action::None
      };
    }
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let last = PARAMETERS.len() - 1;
    match key.code {
      KeyCode::Char('s') if control => return Action::Save,
      KeyCode::Char('o') if control => return Action::Copy(self.command()),
      KeyCode::Esc if self.changed() => self.confirm_discard = true,
      KeyCode::Esc => return Action::Close,
      KeyCode::Up => self.selected = self.selected.saturating_sub(1),
      KeyCode::Down => self.selected = (self.selected + 1).min(last),
      KeyCode::PageUp => self.selected = self.selected.saturating_sub(10),
      KeyCode::PageDown => self.selected = (self.selected + 10).min(last),
      KeyCode::Home => self.selected = 0,
      KeyCode::End => self.selected = last,
      KeyCode::Left => self.cycle(false),
      KeyCode::Right => self.cycle(true),
      KeyCode::Enter if self.refuses_scope() => {}
      KeyCode::Enter => {
        let parameter = self.parameter();
        let current = self.layer().get(parameter);
        self.editing = Some(
          current
            .map(|value| parameter.kind.text(&value))
            .unwrap_or_default(),
        );
      }
      KeyCode::Delete | KeyCode::Backspace => self.assign(None),
      KeyCode::Tab | KeyCode::BackTab => self.toggle_scope(),
      _ => {}
    }
    Action::None
  }

  fn parameter(&self) -> &'static Parameter {
    &PARAMETERS[self.selected]
  }

  /// The values stored in the edited scope.
  fn layer(&self) -> Options {
    match self.scope {
      Scope::Global => self.settings.global.clone(),
      Scope::Model => self
        .settings
        .models
        .get(&self.model)
        .cloned()
        .unwrap_or_default(),
    }
  }

  /// The selected parameter cannot be overridden per model and the model
  /// scope is active; the message says so.
  fn refuses_scope(&mut self) -> bool {
    let refused = self.scope == Scope::Model && self.parameter().group.global_only();
    if refused {
      self.message = Some(tr("settings_global_only").into());
    }
    refused
  }

  /// Store a value of the selected parameter in the edited scope, unless
  /// the result is invalid as a whole (a reply limit beyond the context).
  fn assign(&mut self, value: Option<Value>) {
    if self.refuses_scope() {
      return;
    }
    let mut layer = self.layer();
    layer.set(self.parameter(), value);
    if let Err(error) = layer.validate() {
      self.message = Some(config::error_text(&error));
      return;
    }
    match self.scope {
      Scope::Global => self.settings.global = layer,
      Scope::Model if layer.is_empty() => {
        self.settings.models.remove(&self.model);
      }
      Scope::Model => {
        self.settings.models.insert(self.model.clone(), layer);
      }
    }
    self.message = None;
  }

  /// Apply typed text: empty resets the value, otherwise it is parsed by the
  /// parameter kind and kept in the editor when rejected.
  fn commit(&mut self, text: &str) {
    if text.is_empty() {
      self.assign(None);
      return;
    }
    let parameter = self.parameter();
    match parameter.kind.parse(parameter.name, text) {
      Ok(value) => self.assign(Some(value)),
      Err(error) => {
        self.message = Some(config::error_text(&error));
        self.editing = Some(text.to_owned());
      }
    }
  }

  /// Values offered by Left and Right; the unset value comes first.
  fn choices(&self, parameter: &Parameter) -> Vec<String> {
    match parameter.kind {
      Kind::Choice(choices) => choices.iter().map(|choice| (*choice).to_owned()).collect(),
      Kind::Device => std::iter::once("none".to_owned())
        .chain(self.devices.iter().map(|(name, _)| name.clone()))
        .collect(),
      _ => Vec::new(),
    }
  }

  fn cycle(&mut self, forward: bool) {
    let choices = self.choices(self.parameter());
    if choices.is_empty() {
      return;
    }
    let current = self
      .layer()
      .get(self.parameter())
      .map(|value| display(&value));
    let position = current
      .and_then(|current| choices.iter().position(|choice| *choice == current))
      .map_or(0, |index| index + 1);
    let count = choices.len() + 1;
    let next = if forward {
      (position + 1) % count
    } else {
      (position + count - 1) % count
    };
    self.assign((next > 0).then(|| Value::from(choices[next - 1].clone())));
  }

  fn toggle_scope(&mut self) {
    if self.model.is_empty() {
      self.message = Some(tr("settings_needs_model").into());
      return;
    }
    self.scope = match self.scope {
      Scope::Global => Scope::Model,
      Scope::Model => Scope::Global,
    };
  }

  fn runtime_name(&self) -> &'static str {
    match self.backend {
      Backend::LlamaServer => "llama-server",
      Backend::Ollama => "Ollama",
    }
  }

  pub fn draw(&mut self, frame: &mut Frame, area: Rect, theme: &argvus_theme::Theme) {
    if let Some(probe) = &self.probe
      && let Ok(devices) = probe.try_recv()
    {
      self.devices = devices;
      self.probe = None;
    }
    let base = Style::default().fg(theme.foreground).bg(theme.background);
    let muted = base.fg(theme.muted);
    frame.render_widget(Clear, area);
    frame.render_widget(Block::default().style(base), area);
    let command = self.command();
    let width = area.width.max(1);
    let command_height = (command.chars().count() as u16).div_ceil(width).clamp(1, 4);
    let [title, _, table, heading, command_area, status, footer] = Layout::vertical([
      Constraint::Length(1),
      Constraint::Length(1),
      Constraint::Min(3),
      Constraint::Length(1),
      Constraint::Length(command_height),
      Constraint::Length(1),
      Constraint::Length(1),
    ])
    .areas(area);
    frame.render_widget(self.title(base, muted, theme), title);
    let (lines, selected_line) = self.rows(base, muted, theme);
    let visible = usize::from(table.height.max(1));
    let offset = (selected_line + 1).saturating_sub(visible) as u16;
    frame.render_widget(Paragraph::new(lines).scroll((offset, 0)), table);
    frame.render_widget(Line::styled(tr("settings_command"), muted), heading);
    frame.render_widget(
      Paragraph::new(command)
        .style(base.fg(theme.link))
        .wrap(Wrap { trim: false }),
      command_area,
    );
    frame.render_widget(self.status_line(base, theme), status);
    let keys = match &self.editing {
      Some(_) => tr("settings_edit_keys").replace("{expected}", &self.parameter().kind.expected()),
      None => tr("settings_keys").to_owned(),
    };
    frame.render_widget(Line::styled(keys, muted), footer);
  }

  fn title(&self, base: Style, muted: Style, theme: &argvus_theme::Theme) -> Line<'static> {
    let active = base.fg(theme.accent).add_modifier(Modifier::BOLD);
    let scope = |scope: Scope, label: String| {
      Span::styled(
        format!(" {label} "),
        if self.scope == scope { active } else { muted },
      )
    };
    let mut spans = vec![
      Span::styled(tr("settings_title"), base.add_modifier(Modifier::BOLD)),
      Span::styled("  ", base),
      scope(Scope::Global, tr("settings_scope_global").into()),
    ];
    if !self.model.is_empty() {
      let name = std::path::Path::new(&self.model)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&self.model);
      spans.push(Span::styled("·", muted));
      spans.push(scope(Scope::Model, name.to_owned()));
    }
    spans.push(Span::styled(format!("  {}", self.runtime_name()), muted));
    Line::from(spans)
  }

  /// One line per parameter under its group heading, and the line of the
  /// selected parameter.
  fn rows(
    &self,
    base: Style,
    muted: Style,
    theme: &argvus_theme::Theme,
  ) -> (Vec<Line<'static>>, usize) {
    let layers = self.settings.layers(&self.model);
    let effective = layers.effective();
    let mut lines = Vec::new();
    let mut selected_line = 0;
    let mut group = None;
    for (index, parameter) in PARAMETERS.iter().enumerate() {
      if group != Some(parameter.group) {
        if group.is_some() {
          lines.push(Line::default());
        }
        group = Some(parameter.group);
        let heading = match parameter.group {
          Group::Launch => "settings_group_launch",
          Group::Sampling => "settings_group_sampling",
          Group::Reasoning => "settings_group_reasoning",
          Group::Ollama => "settings_group_ollama",
          Group::Agent => "settings_group_agent",
          Group::Shell => "settings_group_shell",
        };
        lines.push(Line::styled(
          tr(heading),
          base.fg(theme.accent).add_modifier(Modifier::BOLD),
        ));
      }
      let source = layers.source(parameter);
      let value = effective
        .get(parameter)
        .or_else(|| Options::ferret_default(parameter))
        .map_or_else(|| "—".to_owned(), |value| parameter.kind.text(&value));
      let source = tr(match source {
        Source::Runtime => "settings_source_runtime",
        Source::Ferret => "settings_source_ferret",
        Source::Global => "settings_source_global",
        Source::Model => "settings_source_model",
      });
      let used = parameter.applies_to(self.backend);
      let selected = index == self.selected;
      let style = if selected {
        base
          .fg(theme.selected_foreground)
          .bg(theme.selected_background)
      } else if used {
        base
      } else {
        muted
      };
      let flag = parameter.flags.first().copied().unwrap_or(parameter.name);
      let mut note = format!(" {source}");
      if !used {
        note.push_str(" · ");
        note.push_str(&tr("settings_not_used").replace("{runtime}", self.runtime_name()));
      }
      if selected {
        selected_line = lines.len();
      }
      lines.push(
        Line::from(vec![
          Span::styled(
            format!(
              "{}{:<24}{:<16}{:<14}",
              if selected { "› " } else { "  " },
              tr(parameter.label),
              flag,
              value
            ),
            style,
          ),
          Span::styled(note, if selected { style } else { muted }),
        ])
        .style(style),
      );
    }
    (lines, selected_line)
  }

  fn status_line(&self, base: Style, theme: &argvus_theme::Theme) -> Line<'static> {
    if let Some(buffer) = &self.editing {
      return Line::from(vec![
        Span::styled(
          format!("{}: ", tr(self.parameter().label)),
          base.fg(theme.accent),
        ),
        Span::styled(format!("{buffer}▏"), base),
      ]);
    }
    if self.confirm_discard {
      return Line::styled(tr("settings_discard"), base.fg(theme.warning));
    }
    if let Some(message) = &self.message {
      return Line::styled(message.clone(), base.fg(theme.warning));
    }
    if self.parameter().kind == Kind::Device && !self.devices.is_empty() {
      let devices = self
        .devices
        .iter()
        .map(|(name, description)| format!("{name} ({description})"))
        .collect::<Vec<_>>()
        .join(" · ");
      return Line::styled(
        tr("settings_devices").replace("{devices}", &devices),
        base.fg(theme.muted),
      );
    }
    Line::default()
  }
}

/// Ask `llama-server` for its devices. Missing binaries give no devices.
fn probe_devices() -> Devices {
  std::process::Command::new("llama-server")
    .arg("--list-devices")
    .stdin(std::process::Stdio::null())
    .output()
    .map(|output| {
      let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
      text.push_str(&String::from_utf8_lossy(&output.stderr));
      parse_devices(&text)
    })
    .unwrap_or_default()
}

/// Read the `name: description` lines after `Available devices:`.
fn parse_devices(output: &str) -> Devices {
  output
    .lines()
    .skip_while(|line| !line.trim_start().starts_with("Available devices"))
    .skip(1)
    .filter_map(|line| {
      let (name, description) = line.trim().split_once(": ")?;
      let valid = !name.is_empty()
        && name
          .bytes()
          .all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte));
      valid.then(|| (name.to_owned(), description.trim().to_owned()))
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;
  use argvus_ferret::settings::GpuLayers;
  use ratatui::{Terminal, backend::TestBackend};

  fn press(view: &mut SettingsView, code: KeyCode) -> Action {
    view.handle(KeyEvent::new(code, KeyModifiers::NONE))
  }

  fn select(view: &mut SettingsView, name: &str) {
    view.selected = PARAMETERS
      .iter()
      .position(|parameter| parameter.name == name)
      .unwrap();
  }

  fn screen(view: &mut SettingsView) -> (String, ratatui::buffer::Buffer) {
    let theme = argvus_theme::Theme::load();
    let mut terminal = Terminal::new(TestBackend::new(110, 50)).unwrap();
    terminal
      .draw(|frame| view.draw(frame, frame.area(), &theme))
      .unwrap();
    let buffer = terminal.backend().buffer().clone();
    let text = buffer
      .content()
      .chunks(usize::from(buffer.area.width))
      .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
      .collect::<Vec<_>>()
      .join("\n");
    (text, buffer)
  }

  #[test]
  fn typed_values_are_parsed_and_shown_in_the_command() {
    let mut view = SettingsView::new(&InferenceSettings::default(), "/models/q.gguf", None);
    select(&mut view, "gpu_layers");
    press(&mut view, KeyCode::Enter);
    press(&mut view, KeyCode::Char('4'));
    press(&mut view, KeyCode::Enter);
    assert_eq!(
      view.settings.global.launch.gpu_layers,
      Some(GpuLayers::Count(4))
    );
    assert_eq!(
      view.command(),
      "llama-server -m /models/q.gguf -ngl 4 -c 4096"
    );
    select(&mut view, "top_p");
    press(&mut view, KeyCode::Enter);
    for character in "1.5".chars() {
      press(&mut view, KeyCode::Char(character));
    }
    press(&mut view, KeyCode::Enter);
    assert_eq!(view.settings.global.sampling.top_p, None);
    assert!(view.editing.is_some() && view.message.is_some());
    press(&mut view, KeyCode::Esc);
    let (text, _) = screen(&mut view);
    assert!(text.contains("-ngl 4 -c 4096"), "{text}");
  }

  #[test]
  fn shell_lists_are_global_only_and_edit_as_comma_separated_text() {
    let mut view = SettingsView::new(&InferenceSettings::default(), "qwen2.5:3b", None);
    select(&mut view, "shell_allow");
    press(&mut view, KeyCode::Enter);
    for character in "cargo test,git  status".chars() {
      press(&mut view, KeyCode::Char(character));
    }
    press(&mut view, KeyCode::Enter);
    assert_eq!(
      view.settings.global.shell.shell_allow,
      Some(vec!["cargo test".into(), "git status".into()])
    );
    press(&mut view, KeyCode::Enter);
    assert_eq!(view.editing.as_deref(), Some("cargo test, git status"));
    press(&mut view, KeyCode::Esc);
    press(&mut view, KeyCode::Tab);
    press(&mut view, KeyCode::Enter);
    assert!(view.editing.is_none() && view.message.is_some());
    press(&mut view, KeyCode::Delete);
    assert!(view.settings.models.is_empty());
    assert!(view.settings.global.shell.shell_allow.is_some());
  }

  #[test]
  fn choices_cycle_through_unset_and_reset_clears() {
    let mut view = SettingsView::new(&InferenceSettings::default(), "", None);
    select(&mut view, "flash_attn");
    press(&mut view, KeyCode::Right);
    assert_eq!(
      view.settings.global.launch.flash_attn.as_deref(),
      Some("on")
    );
    press(&mut view, KeyCode::Left);
    press(&mut view, KeyCode::Left);
    assert_eq!(
      view.settings.global.launch.flash_attn.as_deref(),
      Some("auto")
    );
    press(&mut view, KeyCode::Delete);
    assert!(view.settings.global.is_empty());
  }

  #[test]
  fn model_scope_writes_overrides_and_unsaved_changes_ask_before_closing() {
    let mut view = SettingsView::new(&InferenceSettings::default(), "qwen2.5:3b", None);
    assert_eq!(press(&mut view, KeyCode::Esc), Action::Close);
    press(&mut view, KeyCode::Tab);
    select(&mut view, "temperature");
    press(&mut view, KeyCode::Enter);
    for character in "0.2".chars() {
      press(&mut view, KeyCode::Char(character));
    }
    press(&mut view, KeyCode::Enter);
    assert!(view.settings.global.is_empty());
    assert_eq!(
      view.settings.models["qwen2.5:3b"].sampling.temperature,
      Some(0.2)
    );
    assert_eq!(
      view.command(),
      r#"{"options":{"num_ctx":4096,"temperature":0.2}}"#
    );
    assert_eq!(press(&mut view, KeyCode::Esc), Action::None);
    assert_eq!(press(&mut view, KeyCode::Char('x')), Action::None);
    assert_eq!(press(&mut view, KeyCode::Esc), Action::None);
    assert_eq!(press(&mut view, KeyCode::Enter), Action::Close);
    assert_eq!(
      view.handle(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)),
      Action::Save
    );
  }

  #[test]
  fn settings_the_runtime_ignores_are_dimmed() {
    let mut view = SettingsView::new(&InferenceSettings::default(), "/m.gguf", None);
    let theme = argvus_theme::Theme::load();
    let base = Style::default().fg(theme.foreground).bg(theme.background);
    let (lines, _) = view.rows(base, base.fg(theme.muted), &theme);
    // Labels are translated when a catalog is installed, so rows are found
    // by the text `tr` returns rather than by the catalog key.
    let color = |label: &str| {
      let prefix = format!("  {}", tr(label));
      lines
        .iter()
        .filter_map(|line| line.spans.first())
        .find(|span| span.content.starts_with(&prefix))
        .and_then(|span| span.style.fg)
        .unwrap_or_else(|| panic!("no row for {label}"))
    };
    assert_eq!(color("param_keep_alive"), theme.muted);
    assert_eq!(color("param_temperature"), theme.foreground);
    let (text, _) = screen(&mut view);
    assert!(text.contains("4096"), "{text}");
  }

  #[test]
  fn every_label_is_in_the_english_catalog() {
    let path = concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/../../resources/locales/en-US/ferret.json"
    );
    let catalog: serde_json::Map<String, Value> =
      serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for parameter in PARAMETERS {
      assert!(catalog.contains_key(parameter.label), "{}", parameter.label);
    }
  }

  #[test]
  fn device_list_is_read_after_its_heading() {
    let output = "load_backend: loaded Vulkan backend from /usr/lib/libggml-vulkan.so\n\
      Available devices:\n  Vulkan0: AMD Radeon RX 6600 (8176 MiB, 7900 MiB free)\n  CPU: AMD Ryzen 5 (32000 MiB, 20000 MiB free)\n";
    assert_eq!(
      parse_devices(output),
      [
        (
          "Vulkan0".to_owned(),
          "AMD Radeon RX 6600 (8176 MiB, 7900 MiB free)".to_owned()
        ),
        (
          "CPU".to_owned(),
          "AMD Ryzen 5 (32000 MiB, 20000 MiB free)".to_owned()
        ),
      ]
    );
    assert!(parse_devices("load_backend: loaded").is_empty());
  }
}
