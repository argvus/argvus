//! Frames, header, search field, buttons and footer shared by the full-window pickers.
use crate::{
  chrome, filter_search, icons, picker,
  text::{display_width, ellipsize},
};
use argvus_theme::Theme;
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Rect},
  style::{Color, Style},
  text::{Line, Span},
  widgets::{Block, BorderType, Borders, Paragraph},
};

/// Columns between two buttons.
pub const BUTTON_GAP: u16 = 2;
/// Columns around a label: the frame and the marks of the focused button.
const BUTTON_PADDING: usize = 6;
/// Panel height from which the title gets a row of its own.
const TITLED_ROWS: u16 = 9;
/// Rows of the search field with its caption and frame.
const CAPTIONED_SEARCH_ROWS: u16 = 4;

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

/// Draws the application title above a line in the accent color.
pub fn draw_header(frame: &mut Frame, area: Rect, theme: &Theme, title: &str) {
  chrome::draw_live_header(frame, area, theme, title, None);
  let line = Rect::new(area.x, area.bottom() - 1, area.width, 1);
  frame.render_widget(separator(theme), line);
}

/// Search field. Where there is room, its hint is a caption above the frame;
/// otherwise the hint is the placeholder inside the field.
pub fn draw_search(frame: &mut Frame, area: Rect, theme: &Theme, hint: &str, query: &str) {
  let muted = Style::new().fg(theme.muted);
  let is_captioned = area.height >= CAPTIONED_SEARCH_ROWS;
  let field = if is_captioned {
    let [caption, framed] =
      Layout::vertical([Constraint::Length(1), Constraint::Length(3)]).areas(area);
    frame.render_widget(Line::styled(format!(" {hint}"), muted), caption);
    let block = outline(theme);
    let interior = block.inner(framed);
    frame.render_widget(block, framed);
    interior
  } else {
    area
  };
  let text = if query.is_empty() && !is_captioned {
    Span::styled(hint, muted)
  } else {
    Span::styled(query, Style::new().fg(theme.foreground).bold())
  };
  let line = Line::from(vec![
    Span::raw(format!(" {}  ", icons::SEARCH)),
    text,
    Span::styled(filter_search::cursor(), picker::accent(theme)),
  ]);
  // The end of a long query stays visible, because that is where text is typed.
  let hidden = line.width().saturating_sub(usize::from(field.width));
  let hidden = u16::try_from(hidden).unwrap_or(u16::MAX);
  frame.render_widget(Paragraph::new(line).scroll((0, hidden)), field);
}

/// Draws a framed panel and returns its interior. The title sits above a line
/// joined to the frame; short panels show it on the frame itself.
pub fn titled_panel(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  title: &str,
  title_style: Style,
) -> Rect {
  let block = outline(theme);
  let title = Line::styled(format!(" {title} "), title_style);
  let mut interior = block.inner(area);
  if area.height < TITLED_ROWS {
    frame.render_widget(block.title(title), area);
    return interior;
  }
  frame.render_widget(block, area);
  frame.render_widget(title, Rect::new(interior.x, interior.y, interior.width, 1));
  let line = format!("├{}┤", "─".repeat(usize::from(interior.width)));
  frame.render_widget(
    Line::styled(line, Style::new().fg(theme.accent)),
    Rect::new(area.x, interior.y + 1, area.width, 1),
  );
  interior.y += 2;
  interior.height -= 2;
  interior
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
