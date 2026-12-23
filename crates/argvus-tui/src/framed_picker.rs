//! Frames, buttons and footer shared by the full-window pickers.
use crate::{
  picker,
  text::{display_width, ellipsize},
};
use argvus_theme::Theme;
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Rect},
  style::{Color, Style},
  text::Line,
  widgets::{Block, BorderType, Borders, Paragraph},
};

/// Columns between two buttons.
pub const BUTTON_GAP: u16 = 2;
/// Columns around a label: the frame and the marks of the focused button.
const BUTTON_PADDING: usize = 6;

/// Frame in the accent color whose corners follow the desktop rounding.
pub fn outline(theme: &Theme) -> Block<'static> {
  let corners = if theme.rounded_corners {
    BorderType::Rounded
  } else {
    BorderType::Plain
  };
  Block::bordered()
    .border_type(corners)
    .border_style(Style::new().fg(theme.accent))
}

/// Horizontal line in the accent color.
pub fn separator(theme: &Theme) -> Block<'static> {
  Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(theme.accent))
}

/// Moves the previous scroll position only as far as the selection requires,
/// without leaving empty rows below the last result.
pub fn first_visible(previous: usize, selected: usize, visible: usize, total: usize) -> usize {
  previous
    .clamp((selected + 1).saturating_sub(visible), selected)
    .min(total.saturating_sub(visible))
}

/// Widths of the buttons: roomy ones when they fit in `room` columns, then
/// tight ones, and equal shares when a label has to be cut.
pub fn button_widths(labels: &[String], room: u16) -> Vec<u16> {
  let count = u16::try_from(labels.len()).unwrap_or(u16::MAX).max(1);
  let room = room.saturating_sub(BUTTON_GAP * (count - 1));
  for padding in [BUTTON_PADDING, 2] {
    let widths: Vec<_> = labels
      .iter()
      .map(|label| display_width(label) + padding)
      .collect();
    if widths.iter().sum::<usize>() <= usize::from(room) {
      return widths
        .into_iter()
        .map(|width| u16::try_from(width).unwrap_or(u16::MAX))
        .collect();
    }
  }
  vec![room / count; labels.len()]
}

/// Appearance of a button.
#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonLook {
  /// Marks the button that Enter runs.
  pub is_filled: bool,
  pub is_focused: bool,
  /// Label color of a button that is not filled; the foreground by default.
  pub label_color: Option<Color>,
  /// Fills a focused button with the selection colors, for when the `› ‹`
  /// marks do not fit the label.
  pub is_emphasized: bool,
}

/// Draws a button, framed when `area` has at least three rows.
pub fn draw_button(frame: &mut Frame, area: Rect, theme: &Theme, label: &str, look: ButtonLook) {
  let is_framed = area.height >= 3;
  let label_style = Style::new().fg(look.label_color.unwrap_or(theme.foreground));
  let style = if look.is_filled || (look.is_focused && look.is_emphasized) {
    picker::selected(theme)
  } else if is_framed {
    label_style
  } else {
    label_style.bg(theme.surface)
  };
  let mut row = Rect::new(area.x, area.y + area.height / 2, area.width, 1);
  if is_framed && look.is_filled {
    // Half rows give the filled button the height of the outlined ones.
    let width = usize::from(area.width);
    let edge = Style::new().fg(theme.selected_background);
    let edges = vec![
      Line::styled("▄".repeat(width), edge),
      Line::default(),
      Line::styled("▀".repeat(width), edge),
    ];
    frame.render_widget(Paragraph::new(edges), area);
  } else if is_framed {
    frame.render_widget(outline(theme), area);
    row = row.inner(Margin::new(1, 0));
  }
  let room = usize::from(row.width);
  let marked = format!("› {label} ‹");
  let label = if look.is_focused && display_width(&marked) <= room {
    marked
  } else {
    ellipsize(label, room)
  };
  frame.render_widget(Paragraph::new(label).centered().style(style), row);
}

/// Columns `picker::footer` needs to show the hints on one row.
pub fn hints_width(hints: &[(&str, &str)]) -> usize {
  let widths = hints
    .iter()
    .map(|(key, label)| display_width(key) + 2 + 1 + display_width(label));
  widths.sum::<usize>() + 2 * hints.len().saturating_sub(1)
}

/// Draws the key hints below a separator line.
pub fn draw_footer(frame: &mut Frame, area: Rect, theme: &Theme, hints: &[(&str, &str)]) {
  let [line, hint_rows] =
    Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
  frame.render_widget(separator(theme), line);
  picker::footer(frame, hint_rows.inner(Margin::new(1, 0)), theme, hints);
}
