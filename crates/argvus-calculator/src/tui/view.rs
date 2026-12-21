//! Calculator page of the terminal interface: expression panel, keypad,
//! Evaluate button and history column. Settings and History pages keep the
//! shared picker layout drawn by the parent module.
use super::{
  App, Focus,
  keypad::{self, COLUMNS, Key, Tone},
};
use crate::{
  preferences::{Preferences, Profile},
  text,
};
use argvus_theme::Theme;
use argvus_tui::{
  chrome::draw_live_header,
  picker,
  text::{display_width, ellipsize},
};
use ratatui::{
  Frame,
  layout::{Alignment, Constraint, Layout, Margin, Rect},
  style::Style,
  text::{Line, Span},
  widgets::{Block, BorderType, Borders, Padding, Paragraph, Wrap},
};

/// Body width from which the history column is shown, as in the picker.
const HISTORY_MIN_WIDTH: u16 = 76;
/// Cursor marker drawn by `TextEditor::inline_value`.
const CURSOR: char = '▏';

/// Screen areas of the controls drawn in the last frame, for mouse clicks.
#[derive(Debug, Default)]
pub(super) struct Hits {
  /// One line per input field: the expression first, then the financial fields.
  pub(super) fields: Vec<Rect>,
  /// One area per keypad key, in [`keypad::keys`] order.
  pub(super) keys: Vec<Rect>,
  pub(super) evaluate: Option<Rect>,
  /// Present only while the history column fits.
  pub(super) clear_history: Option<Rect>,
}

/// Height of a keypad key and the gap between rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct KeySize {
  height: u16,
  gap: u16,
}

impl KeySize {
  /// Rows used by the keypad grid and the Evaluate button below it.
  fn grid_height(self, rows: u16) -> u16 {
    rows * self.height + rows.saturating_sub(1) * self.gap + self.gap + self.height
  }
}

/// Picks the tallest keys that still leave the expression panel its rows.
/// Tall keys also ask for two spare rows in the panel, so the panel never
/// looks cramped next to them.
fn key_size(height: u16, rows: u16, panel: u16) -> Option<KeySize> {
  [
    (KeySize { height: 3, gap: 1 }, 2),
    (KeySize { height: 1, gap: 1 }, 0),
    (KeySize { height: 1, gap: 0 }, 0),
  ]
  .into_iter()
  .find(|(size, spare)| panel + spare + size.gap + size.grid_height(rows) <= height)
  .map(|(size, _)| size)
}

fn panel(theme: &Theme) -> Block<'static> {
  let corners = if theme.rounded_corners {
    BorderType::Rounded
  } else {
    BorderType::Plain
  };
  Block::bordered()
    .border_type(corners)
    .border_style(Style::new().fg(theme.border))
    .padding(Padding::horizontal(1))
}

/// Summary of the profile options shown under the expression.
fn summary(preferences: &Preferences) -> String {
  match preferences.profile {
    Profile::Basic => String::new(),
    Profile::Scientific => text(if preferences.radians {
      "angle.radians"
    } else {
      "angle.degrees"
    })
    .into(),
    Profile::Programming => format!(
      "{} {} · {} {} · {}",
      text("program.base"),
      preferences.programming.base.radix(),
      text("program.bits"),
      preferences.programming.bits,
      text(if preferences.programming.signed {
        "program.signed"
      } else {
        "program.unsigned"
      })
    ),
    Profile::Financial => text(preferences.financial.key()).into(),
    Profile::Conversion => {
      let units = preferences.category.units();
      format!(
        "{} · {} → {}",
        text(preferences.category.key()),
        units[preferences.from].symbol,
        units[preferences.to].symbol
      )
    }
  }
}

/// Keeps the cursor of `value` in view when the text is wider than `width`:
/// the start is replaced by `…` and the text after the cursor is cut.
fn follow_cursor(value: &str, width: usize) -> String {
  if display_width(value) <= width || width < 2 {
    return argvus_tui::text::truncate_to_width(value, width);
  }
  let split = value
    .find(CURSOR)
    .map_or(value.len(), |index| index + CURSOR.len_utf8());
  let (before, after) = value.split_at(split);
  if display_width(before) < width {
    return argvus_tui::text::truncate_to_width(value, width);
  }
  let mut tail = Vec::new();
  let mut used = 1;
  for character in before.chars().rev() {
    let character_width = display_width(character.encode_utf8(&mut [0; 4]));
    if used + character_width > width {
      break;
    }
    used += character_width;
    tail.push(character);
  }
  let mut shown: String = std::iter::once('…').chain(tail.into_iter().rev()).collect();
  shown.push_str(&argvus_tui::text::truncate_to_width(after, width - used));
  shown
}

/// Draws the Calculator page and returns the areas of its controls.
pub(super) fn calculator(
  frame: &mut Frame,
  theme: &Theme,
  app: &App,
  actions: &[(&str, &str)],
  too_small: &str,
) -> Hits {
  let area = frame.area();
  let keys = keypad::keys(app.config.profile);
  let rows = u16::try_from(keys.len().div_ceil(COLUMNS)).unwrap_or(u16::MAX);
  let inputs = app.input_count();
  // Borders, one line per field and the result line.
  let panel_height = 3 + u16::try_from(inputs).unwrap_or(u16::MAX);
  let breathing_row = u16::from(area.height >= 24);
  let footer_height = if area.height >= 16 { 3 } else { 2 };
  let inner = area.inner(Margin::new(1, u16::from(area.height >= 19)));
  let body_height = inner
    .height
    .saturating_sub(2 + footer_height + 2 * breathing_row);
  let size = key_size(body_height, rows, panel_height);
  let base = Style::new().bg(theme.background).fg(theme.foreground);
  let Some(size) = size.filter(|_| area.width >= 28) else {
    frame.render_widget(
      Paragraph::new(too_small)
        .style(base)
        .wrap(Wrap { trim: true }),
      area,
    );
    return Hits::default();
  };
  // Kitty supplies the themed default background; keep it translucent.
  let background = if theme.high_contrast {
    base
  } else {
    Style::new().fg(theme.foreground)
  };
  frame.render_widget(Block::new().style(background), area);
  let [header, _, body, _, footer] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(breathing_row),
    Constraint::Fill(1),
    Constraint::Length(breathing_row),
    Constraint::Length(footer_height),
  ])
  .areas(inner);
  draw_header(frame, header, theme, app);
  let (left, history) = if body.width >= HISTORY_MIN_WIDTH {
    let [left, right] = Layout::horizontal([Constraint::Fill(3), Constraint::Fill(2)])
      .spacing(2)
      .areas(body);
    (left, Some(right))
  } else {
    (body, None)
  };
  let [expression, _, grid] = Layout::vertical([
    Constraint::Fill(1),
    Constraint::Length(size.gap),
    Constraint::Length(size.grid_height(rows)),
  ])
  .areas(left);
  let mut hits = Hits {
    fields: draw_expression(frame, expression, theme, app),
    ..Hits::default()
  };
  let [grid, _, evaluate] = Layout::vertical([
    Constraint::Length(rows * size.height + rows.saturating_sub(1) * size.gap),
    Constraint::Length(size.gap),
    Constraint::Length(size.height),
  ])
  .areas(grid);
  hits.keys = draw_keys(frame, grid, theme, app, &keys, size);
  draw_evaluate(frame, evaluate, theme, app.focus == Focus::Evaluate);
  hits.evaluate = Some(evaluate);
  if let Some(history) = history {
    hits.clear_history = Some(draw_history(frame, history, theme, app, size.height));
  }
  draw_footer(frame, footer, theme, actions);
  hits
}

/// Logo, application name and the active profile, as `[ Scientific ]`.
fn draw_header(frame: &mut Frame, area: Rect, theme: &Theme, app: &App) {
  let title = text("app.name");
  draw_live_header(
    frame,
    area,
    theme,
    title.strip_prefix("ARGVUS ").unwrap_or(title),
    None,
  );
  let profile = format!("[ {} ]", text(app.config.profile.key()));
  let row = area.inner(Margin::new(1, 0));
  let width = u16::try_from(display_width(&profile))
    .unwrap_or(u16::MAX)
    .min(row.width.saturating_sub(display_width(title) as u16 + 12));
  if width > 0 {
    frame.render_widget(
      Paragraph::new(profile).style(picker::accent(theme)),
      Rect::new(row.right() - width, row.y, width, 1),
    );
  }
}

/// Expression, financial fields and the result; returns one area per field.
fn draw_expression(frame: &mut Frame, area: Rect, theme: &Theme, app: &App) -> Vec<Rect> {
  let block = panel(theme).title(Line::styled(
    format!(" {} ", text(app.expression_label())),
    Style::new().fg(theme.muted),
  ));
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let mut constraints = vec![Constraint::Length(1); app.input_count()];
  constraints.extend([Constraint::Fill(1), Constraint::Length(1)]);
  let lines = Layout::vertical(constraints).split(inner);
  let width = usize::from(inner.width);
  let mut areas = Vec::with_capacity(app.input_count());
  for (index, (label, editor)) in app.inputs().enumerate() {
    let active = index == app.field;
    let value = if active {
      editor.inline_value()
    } else {
      editor.text()
    };
    let value_style = if app.focus == Focus::Field(index) {
      Style::new().fg(theme.foreground).bold()
    } else {
      Style::new().fg(theme.foreground)
    };
    let line = if index == 0 {
      Line::styled(follow_cursor(&value, width), value_style)
    } else {
      let label = format!("{} · ", text(label));
      let label_style = if active {
        picker::accent(theme)
      } else {
        Style::new().fg(theme.muted)
      };
      let room = width.saturating_sub(display_width(&label));
      Line::from(vec![
        Span::styled(label, label_style),
        Span::styled(follow_cursor(&value, room), value_style),
      ])
    };
    frame.render_widget(Paragraph::new(line), lines[index]);
    areas.push(lines[index]);
  }
  draw_result(frame, lines[lines.len() - 1], theme, app);
  areas
}

/// Result on the right; status, confirmation or profile summary on the left.
fn draw_result(frame: &mut Frame, area: Rect, theme: &Theme, app: &App) {
  let result = ellipsize(&app.result, usize::from(area.width));
  let result_width = u16::try_from(display_width(&result)).unwrap_or(area.width);
  let [note, _, value] = Layout::horizontal([
    Constraint::Fill(1),
    Constraint::Length(u16::from(result_width > 0)),
    Constraint::Length(result_width),
  ])
  .areas(area);
  let (note_text, note_style) = if app.confirm_clear {
    (
      format!("{}?", text("action.clear_history")),
      picker::accent(theme),
    )
  } else if let Some((key, error)) = app.status {
    let color = if error { theme.error } else { theme.success };
    (text(key).to_owned(), Style::new().fg(color))
  } else {
    (summary(&app.config), Style::new().fg(theme.muted))
  };
  frame.render_widget(
    Paragraph::new(ellipsize(&note_text, usize::from(note.width))).style(note_style),
    note,
  );
  frame.render_widget(
    Paragraph::new(result)
      .alignment(Alignment::Right)
      .style(picker::accent(theme)),
    value,
  );
}

/// Draws a filled button with its label centered; returns nothing so the
/// caller owns the hit area.
fn draw_button(frame: &mut Frame, area: Rect, label: &str, style: Style) {
  frame.render_widget(Block::new().style(style), area);
  let row = Rect::new(area.x, area.y + area.height / 2, area.width, 1);
  frame.render_widget(
    Paragraph::new(ellipsize(label, usize::from(area.width)))
      .alignment(Alignment::Center)
      .style(style),
    row,
  );
}

fn draw_keys(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  app: &App,
  keys: &[Key],
  size: KeySize,
) -> Vec<Rect> {
  let rows = keys.len().div_ceil(COLUMNS);
  let row_areas = Layout::vertical(vec![Constraint::Length(size.height); rows])
    .spacing(size.gap)
    .split(area);
  let mut areas = Vec::with_capacity(keys.len());
  for (index, key) in keys.iter().enumerate() {
    let columns = Layout::horizontal([Constraint::Fill(1); COLUMNS])
      .spacing(1)
      .split(row_areas[index / COLUMNS]);
    let cell = columns[index % COLUMNS];
    let style = if app.focus == Focus::Key(index) {
      picker::selected(theme)
    } else if !keypad::enabled(key, &app.config) {
      Style::new().bg(theme.surface).fg(theme.muted)
    } else if key.tone == Tone::Accent {
      Style::new().bg(theme.surface).fg(theme.accent).bold()
    } else {
      Style::new().bg(theme.surface).fg(theme.foreground).bold()
    };
    draw_button(frame, cell, key.label, style);
    areas.push(cell);
  }
  areas
}

fn draw_evaluate(frame: &mut Frame, area: Rect, theme: &Theme, focused: bool) {
  let label = format!("= {}", text("action.evaluate"));
  let label = if focused {
    format!("› {label} ‹")
  } else {
    label
  };
  draw_button(
    frame,
    area,
    &label,
    Style::new()
      .bg(theme.accent)
      .fg(theme.selected_foreground)
      .bold(),
  );
}

/// Recent results and the Clear history button; returns the button area.
fn draw_history(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  app: &App,
  button_height: u16,
) -> Rect {
  let block = panel(theme).title(Line::styled(
    format!(" {} ", text("history")),
    picker::accent(theme),
  ));
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let [list, _, button] = Layout::vertical([
    Constraint::Fill(1),
    Constraint::Length(1),
    Constraint::Length(button_height),
  ])
  .areas(inner);
  let width = usize::from(list.width);
  let lines: Vec<Line> = app
    .records
    .iter()
    .rev()
    .take(usize::from(list.height))
    .map(|record| {
      let result = ellipsize(&format!("= {}", record.result), width / 2);
      let room = width.saturating_sub(display_width(&result) + 1);
      let expression = ellipsize(&record.expression, room);
      let padding =
        " ".repeat(width.saturating_sub(display_width(&expression) + display_width(&result)));
      Line::from(vec![
        Span::styled(expression, Style::new().fg(theme.foreground)),
        Span::raw(padding),
        Span::styled(result, picker::accent(theme)),
      ])
    })
    .collect();
  frame.render_widget(Paragraph::new(lines), list);
  let style = if app.focus == Focus::ClearHistory {
    picker::selected(theme)
  } else if app.records.is_empty() {
    Style::new().bg(theme.surface).fg(theme.muted)
  } else {
    Style::new().bg(theme.surface).fg(theme.accent).bold()
  };
  draw_button(frame, button, text("action.clear_history"), style);
  button
}

/// Key hints under a separator line.
fn draw_footer(frame: &mut Frame, area: Rect, theme: &Theme, actions: &[(&str, &str)]) {
  let block = Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(theme.border));
  let inner = block.inner(area);
  frame.render_widget(block, area);
  picker::footer(frame, inner.inner(Margin::new(1, 0)), theme, actions);
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn key_size_prefers_tall_keys_and_shrinks_on_short_terminals() {
    let tall = KeySize { height: 3, gap: 1 };
    let compact = KeySize { height: 1, gap: 1 };
    let dense = KeySize { height: 1, gap: 0 };
    assert_eq!(key_size(60, 7, 4), Some(tall));
    assert_eq!(key_size(20, 7, 4), Some(compact));
    assert_eq!(key_size(12, 7, 4), Some(dense));
    assert_eq!(key_size(11, 7, 4), None);
  }

  #[test]
  fn follow_cursor_keeps_the_cursor_visible() {
    assert_eq!(follow_cursor("1+2▏", 10), "1+2▏");
    let shown = follow_cursor("123456789▏", 6);
    assert_eq!(shown, "…6789▏");
    assert_eq!(display_width(&shown), 6);
    assert_eq!(follow_cursor("12▏3456789", 6), "12▏345");
  }
}
