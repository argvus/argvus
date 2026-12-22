//! Page that searches and chooses the location.
use super::{
  super::{Locations, Notice, Reading},
  Labels, MARKER, draw_message, panel,
};
use argvus_i18n::tr;
use argvus_theme::Theme;
use argvus_tui::{announcements, filter_search, icons, picker, text::ellipsize};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Rect},
  style::Style,
  text::{Line, Span},
  widgets::{HighlightSpacing, List, ListState, Paragraph},
};

/// Search field, message and list of cities.
pub(super) fn draw_locations(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  page: &Locations,
  reading: &Reading,
  labels: Labels,
) {
  let field_rows = if area.height >= 9 { 3 } else { 1 };
  let [field, message_area, list_area] = Layout::vertical([
    Constraint::Length(field_rows),
    Constraint::Length(1),
    Constraint::Fill(1),
  ])
  .areas(area);
  draw_search(frame, field, theme, page, labels);

  let color = match page.notice {
    _ if page.is_confirming_clear => theme.warning,
    Notice::RequestFailed => theme.error,
    _ => theme.muted,
  };
  let message = location_message(page, reading, labels);
  announcements::add(&message);
  let message = ellipsize(&message, usize::from(area.width.saturating_sub(1)));
  let message = Line::styled(format!(" {message}"), Style::new().fg(color));
  frame.render_widget(message, message_area);

  let block = panel(theme, tr(labels.picker, "locations"));
  if page.results.is_empty() {
    // An unsuccessful search already has its message above.
    let hint = if page.query.is_empty() && page.job.is_none() {
      tr(labels.picker, "empty")
    } else {
      ""
    };
    draw_message(frame, block.inner(list_area), theme, hint);
    frame.render_widget(block, list_area);
    return;
  }
  if let Some(place) = page.selected_place() {
    announcements::add(&place.name);
  }
  let places = page.results.iter().map(|place| place.name.as_str());
  let list = List::new(places)
    .block(block)
    .highlight_symbol(MARKER)
    .highlight_spacing(HighlightSpacing::Always)
    .highlight_style(picker::selected(theme));
  let mut state = ListState::default().with_selected(page.selected.checked_sub(1));
  frame.render_stateful_widget(list, list_area, &mut state);
}

fn location_message(page: &Locations, reading: &Reading, labels: Labels) -> String {
  if page.is_confirming_clear {
    return tr(labels.picker, "confirm").into();
  }
  if page.job.is_some() {
    return tr(labels.weather, "weather.loading").into();
  }
  match page.notice {
    Notice::None => String::new(),
    Notice::NoResults => tr(labels.picker, "no_results").into(),
    Notice::RequestFailed => tr(labels.weather, "weather.error").into(),
    Notice::UnitChanged => format!(
      "{}: {}",
      tr(labels.picker, "temperature_unit"),
      if reading.fahrenheit { "°F" } else { "°C" }
    ),
  }
}

fn draw_search(frame: &mut Frame, area: Rect, theme: &Theme, page: &Locations, labels: Labels) {
  let field = if area.height >= 3 {
    let block = panel(theme, "");
    let interior = block.inner(area);
    frame.render_widget(block, area);
    interior
  } else {
    area
  };
  // Filled while the selection is on the field and typing has not started.
  let is_selected = page.selected == 0 && !page.is_typing;
  let style = if is_selected {
    picker::selected(theme)
  } else {
    Style::new().fg(theme.foreground)
  };
  let mut spans = vec![Span::raw(format!(" {}  ", icons::SEARCH))];
  if page.query.is_empty() && !page.is_typing {
    spans.push(Span::raw(tr(labels.weather, "weather.location.prompt")));
  } else {
    spans.push(Span::styled(page.query.as_str(), Style::new().bold()));
  }
  if page.is_typing {
    spans.push(Span::styled(filter_search::cursor(), picker::accent(theme)));
  }
  let line = Line::from(spans);
  // The end of a long query stays visible, because that is where text is typed.
  let hidden = if page.is_typing {
    line.width().saturating_sub(usize::from(field.width))
  } else {
    0
  };
  let hidden = u16::try_from(hidden).unwrap_or(u16::MAX);
  let field_text = Paragraph::new(line).style(style).scroll((0, hidden));
  frame.render_widget(field_text, field);
}
