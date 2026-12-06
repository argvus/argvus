//! Reasoning level picker, opened after a model that accepts a reasoning
//! effort is chosen.

use argvus_ferret::reasoning::{Control, Effort};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
  Block, Clear, HighlightSpacing, Padding, Paragraph, Row, Table, TableState,
};

use super::tr;

/// What the conversation screen does after a key.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Action {
  None,
  /// Return to the model list.
  Back,
  /// Store the effort in the model's settings, for every conversation.
  SaveDefault(Effort),
  /// Use the effort in this conversation only.
  Session(Effort),
}

pub(super) struct EffortPicker {
  /// The model as the composer names it: a GGUF path or an Ollama name.
  pub model: String,
  control: Control,
  /// The effort the model receives now, already fitted to what it accepts.
  current: Option<Effort>,
  selected: usize,
}

impl EffortPicker {
  /// The picker for `model`, or `None` when the model takes no effort.
  /// `effort` is the one the settings and the conversation ask for.
  pub fn new(model: &str, control: Control, effort: Option<Effort>) -> Option<Self> {
    let efforts = control.efforts();
    if efforts.is_empty() {
      return None;
    }
    let current = effort
      .and_then(|effort| control.fit(effort))
      .or(control.default_effort());
    let selected = current
      .and_then(|current| efforts.iter().position(|effort| *effort == current))
      .unwrap_or(0);
    Some(Self {
      model: model.to_owned(),
      control,
      current,
      selected,
    })
  }

  fn efforts(&self) -> &'static [Effort] {
    self.control.efforts()
  }

  pub fn handle(&mut self, key: KeyEvent) -> Action {
    if key.kind == KeyEventKind::Release
      || key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
    {
      return Action::None;
    }
    let last = self.efforts().len() - 1;
    match key.code {
      KeyCode::Up => self.selected = self.selected.saturating_sub(1),
      KeyCode::Down => self.selected = (self.selected + 1).min(last),
      KeyCode::Char(digit @ '1'..='9') => {
        let index = usize::from(digit as u8 - b'1');
        if index <= last {
          self.selected = index;
        }
      }
      KeyCode::Enter => return Action::SaveDefault(self.efforts()[self.selected]),
      KeyCode::Char('s') => return Action::Session(self.efforts()[self.selected]),
      KeyCode::Esc => return Action::Back,
      _ => {}
    }
    Action::None
  }

  /// A panel at the bottom of `screen`, over the composer, with the keys
  /// below it.
  pub fn draw(&self, frame: &mut Frame, screen: Rect, theme: &argvus_theme::Theme) {
    let base = Style::default().fg(theme.foreground).bg(theme.background);
    let panel = base.bg(theme.surface);
    let bold = Modifier::BOLD;
    let efforts = self.efforts();
    let default = self.control.default_effort();
    let labels: Vec<String> = efforts
      .iter()
      .enumerate()
      .map(|(index, effort)| {
        let mut label = format!("{}. {}", index + 1, tr(label_key(*effort)));
        if Some(*effort) == default {
          label.push_str(&format!(" ({})", tr("effort_default")));
        }
        if Some(*effort) == self.current {
          label.push_str(&format!(" ({})", tr("effort_current")));
        }
        label
      })
      .collect();
    let label_width = labels
      .iter()
      .map(|label| Line::raw(label.as_str()).width())
      .max()
      .unwrap_or(0) as u16
      + 2;
    // Padding, title, two blank lines, the rows and padding; then the keys.
    let height = (efforts.len() as u16 + 5).min(screen.height.saturating_sub(1));
    let area = Rect::new(
      screen.x,
      screen.bottom().saturating_sub(height + 1),
      screen.width,
      height,
    );
    frame.render_widget(Clear, area);
    let block = Block::default()
      .style(panel)
      .padding(Padding::new(0, 0, 1, 1));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let title = tr("reasoning_title").replace("{model}", &display_name(&self.model));
    frame.render_widget(
      Paragraph::new(Line::styled(format!("  {title}"), panel.add_modifier(bold))),
      Rect::new(inner.x, inner.y, inner.width, 1),
    );
    let rows = efforts.iter().zip(&labels).map(|(effort, label)| {
      Row::new([
        Line::raw(label.clone()),
        Line::styled(tr(description_key(*effort)), panel.fg(theme.muted)),
      ])
    });
    let table = Table::new(rows, [Constraint::Length(label_width), Constraint::Fill(1)])
      .style(panel)
      .column_spacing(0)
      .row_highlight_style(
        Style::default()
          .bg(theme.selected_background)
          .fg(theme.selected_foreground),
      )
      .highlight_symbol("› ")
      .highlight_spacing(HighlightSpacing::Always);
    let list = Rect::new(
      inner.x,
      inner.y + 3,
      inner.width,
      inner.height.saturating_sub(3),
    );
    frame.render_stateful_widget(
      table,
      list,
      &mut TableState::default().with_selected(Some(self.selected)),
    );
    let mut keys = Vec::new();
    for (index, (key, label)) in [
      ("enter", "effort_key_default"),
      ("s", "effort_key_session"),
      ("esc", "effort_key_back"),
    ]
    .into_iter()
    .enumerate()
    {
      if index > 0 {
        keys.push(Span::styled(" · ", base.fg(theme.muted)));
      }
      keys.push(Span::styled(key, base.add_modifier(bold)));
      keys.push(Span::styled(
        format!(" {}", tr(label)),
        base.fg(theme.muted),
      ));
    }
    frame.render_widget(
      Paragraph::new(Line::from(keys)).style(base),
      Rect::new(
        screen.x + 2,
        area.bottom(),
        screen.width.saturating_sub(2),
        1,
      ),
    );
  }
}

fn label_key(effort: Effort) -> &'static str {
  match effort {
    Effort::Off => "effort_off",
    Effort::On => "effort_on",
    Effort::Low => "effort_low",
    Effort::Medium => "effort_medium",
    Effort::High => "effort_high",
  }
}

fn description_key(effort: Effort) -> &'static str {
  match effort {
    Effort::Off => "effort_off_desc",
    Effort::On => "effort_on_desc",
    Effort::Low => "effort_low_desc",
    Effort::Medium => "effort_medium_desc",
    Effort::High => "effort_high_desc",
  }
}

/// A GGUF path shows as its file name.
fn display_name(model: &str) -> String {
  if model.starts_with('/') {
    std::path::Path::new(model).file_name().map_or_else(
      || model.to_owned(),
      |name| name.to_string_lossy().into_owned(),
    )
  } else {
    model.to_owned()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
  }

  #[test]
  fn models_without_reasoning_control_skip_the_picker() {
    assert!(EffortPicker::new("llama3.2", Control::None, Some(Effort::High)).is_none());
  }

  #[test]
  fn the_picker_starts_on_the_effort_in_use() {
    let picker = EffortPicker::new("gpt-oss", Control::Levels, None).unwrap();
    assert_eq!(picker.current, Some(Effort::Medium));
    assert_eq!(picker.selected, 1);
    // A stored effort selects its own row.
    let picker = EffortPicker::new("gpt-oss", Control::Levels, Some(Effort::High)).unwrap();
    assert_eq!(picker.selected, 2);
    let picker = EffortPicker::new("qwen3", Control::Toggle, Some(Effort::Off)).unwrap();
    assert_eq!(picker.current, Some(Effort::Off));
    assert_eq!(picker.selected, 0);
  }

  #[test]
  fn keys_choose_save_apply_to_the_session_or_go_back() {
    let mut picker = EffortPicker::new("gpt-oss", Control::Levels, None).unwrap();
    picker.handle(key(KeyCode::Down));
    picker.handle(key(KeyCode::Down));
    assert_eq!(picker.selected, 2);
    assert_eq!(
      picker.handle(key(KeyCode::Enter)),
      Action::SaveDefault(Effort::High)
    );
    picker.handle(key(KeyCode::Char('1')));
    assert_eq!(
      picker.handle(key(KeyCode::Char('s'))),
      Action::Session(Effort::Low)
    );
    picker.handle(key(KeyCode::Char('9')));
    assert_eq!(picker.selected, 0);
    assert_eq!(picker.handle(key(KeyCode::Esc)), Action::Back);
  }

  #[test]
  fn the_selected_level_uses_the_selection_colours() {
    use ratatui::{Terminal, backend::TestBackend};
    let theme = argvus_theme::Theme::load();
    let picker = EffortPicker::new("/models/gpt-oss-20b.gguf", Control::Levels, None).unwrap();
    let mut terminal = Terminal::new(TestBackend::new(80, 20)).unwrap();
    terminal
      .draw(|frame| picker.draw(frame, frame.area(), &theme))
      .unwrap();
    let buffer = terminal.backend().buffer();
    let rows: Vec<String> = buffer
      .content
      .chunks(80)
      .map(|row| row.iter().map(|cell| cell.symbol()).collect())
      .collect();
    let title = rows
      .iter()
      .position(|row| row.contains("gpt-oss-20b.gguf"))
      .expect("the title names the model file");
    let selected = rows
      .iter()
      .position(|row| row.starts_with("› 2."))
      .expect("medium is selected");
    // Two blank lines under the title, then Low and the selected Medium.
    assert!(rows[title + 3].starts_with("  1."));
    assert_eq!(selected, title + 4);
    assert_eq!(buffer[(4, selected as u16)].bg, theme.selected_background);
    assert_eq!(buffer[(4, selected as u16)].fg, theme.selected_foreground);
    assert!(rows[19].starts_with("  enter"));
  }
}
