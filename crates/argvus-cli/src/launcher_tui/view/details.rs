//! Details of the selected entry and its two actions.
use super::{Focus, Labels, Regions, State, Target, list, outline, titled_outline};
use argvus_i18n::{Lang, tr};
use argvus_launcher_core::search::Entry;
use argvus_theme::Theme;
use argvus_tui::{picker, text::ellipsize};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Rect},
  style::{Color, Style},
  text::Line,
  widgets::{Block, Paragraph, Wrap},
};

const BUTTON_ROWS: u16 = 3;
/// Interior height from which the buttons fit below the text.
const ROWS_WITH_BUTTONS: u16 = 8;

pub(super) fn draw(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  labels: &Labels,
  regions: &mut Regions,
) {
  let entry = state.index().and_then(|index| state.entries.get(index));
  let mut content = area;
  if area.height > 2 {
    let title = tr(labels.settings, "control_center.details");
    frame.render_widget(titled_outline(theme, title), area);
    content = area.inner(Margin::new(1, 1));
  }
  frame.render_widget(Block::new().style(Style::new().bg(theme.surface)), content);
  let mut text = content.inner(Margin::new(1, 0));
  // The buttons stay while a search is running, so they do not flicker.
  if let Some(entry) = entry.filter(|_| text.height >= ROWS_WITH_BUTTONS) {
    let buttons = Rect::new(text.x, text.bottom() - BUTTON_ROWS, text.width, BUTTON_ROWS);
    text.height -= BUTTON_ROWS;
    let favorite = list::is_favorite(state, entry);
    draw_buttons(frame, buttons, theme, labels, (state.focus, favorite));
    let [open, mark] = button_areas(buttons);
    regions.targets.push((open, Target::Open));
    regions.targets.push((mark, Target::Favorite));
  }
  let lines = description(theme, state, labels.lang, entry);
  frame.render_widget(
    Paragraph::new(lines)
      .style(Style::new().fg(theme.foreground))
      .wrap(Wrap { trim: false }),
    text,
  );
}

fn description<'a>(
  theme: &Theme,
  state: &'a State,
  lang: Lang,
  entry: Option<&'a Entry>,
) -> Vec<Line<'a>> {
  let muted = Style::new().fg(theme.muted);
  let mut lines = Vec::new();
  if !state.status.is_empty() {
    lines.push(Line::styled(
      state.status.as_str(),
      Style::new().fg(theme.error),
    ));
  }
  if state.settings.is_none() || state.shown_sequence != state.sequence || state.activating {
    lines.push(Line::styled(tr(lang, "universal.loading"), muted));
  } else if let Some(entry) = entry {
    lines.push(Line::styled(entry.title.as_str(), picker::accent(theme)));
    if !state.submenu {
      let kind = tr(lang, &format!("universal.kind_{}", entry.category));
      lines.push(Line::styled(kind, muted));
    }
    if !entry.description.is_empty() {
      lines.push(Line::default());
      lines.push(Line::from(entry.description.as_str()));
    }
  } else {
    lines.push(Line::styled(tr(lang, "universal.empty"), muted));
  }
  lines
}

fn button_areas(area: Rect) -> [Rect; 2] {
  Layout::horizontal([Constraint::Fill(1); 2])
    .spacing(1)
    .areas(area)
}

fn draw_buttons(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  labels: &Labels,
  (focus, favorite): (Focus, bool),
) {
  let [open, mark] = button_areas(area);
  let open_label = format!("↵ {}", tr(labels.settings, "control_center.hint.open"));
  // Enter opens the entry while the list has the focus, so Open stays filled.
  let open_filled = focus != Focus::Favorite;
  draw_button(
    frame,
    open,
    theme,
    &open_label,
    (open_filled, focus == Focus::Open),
    theme.foreground,
  );
  let mark_label = format!(
    "{}  {}",
    list::favorite_glyph(favorite),
    tr(labels.lang, "universal.favorite_button")
  );
  let mark_color = if favorite {
    theme.warning
  } else {
    theme.foreground
  };
  let mark_focused = focus == Focus::Favorite;
  draw_button(
    frame,
    mark,
    theme,
    &mark_label,
    (mark_focused, mark_focused),
    mark_color,
  );
}

/// Draws a filled or an outlined button; markers show the one with the focus.
fn draw_button(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  label: &str,
  (filled, focused): (bool, bool),
  color: Color,
) {
  let style = if filled {
    draw_filled(frame, area, theme.accent);
    Style::new()
      .fg(theme.selected_foreground)
      .bg(theme.accent)
      .bold()
  } else {
    frame.render_widget(outline(theme, theme.muted), area);
    Style::new().fg(color)
  };
  let label = if focused {
    format!("› {label} ‹")
  } else {
    label.to_owned()
  };
  draw_label(frame, area.inner(Margin::new(1, 0)), &label, style);
}

/// Fills a button up to the middle of its first and last rows, the height of
/// the outlined button beside it.
fn draw_filled(frame: &mut Frame, area: Rect, color: Color) {
  let width = usize::from(area.width);
  let edge = Style::new().fg(color);
  let lines = vec![
    Line::styled("▄".repeat(width), edge),
    Line::styled(" ".repeat(width), Style::new().bg(color)),
    Line::styled("▀".repeat(width), edge),
  ];
  frame.render_widget(Paragraph::new(lines), area);
}

fn draw_label(frame: &mut Frame, button: Rect, label: &str, style: Style) {
  let row = Rect::new(button.x, button.y + 1, button.width, 1);
  let label = ellipsize(label, usize::from(row.width));
  frame.render_widget(Paragraph::new(label).centered().style(style), row);
}
