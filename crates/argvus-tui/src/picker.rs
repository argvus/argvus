//! Themed layout for keyboard-driven desktop pickers.
use argvus_theme::Theme;
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Rect},
  style::Style,
  text::{Line, Span},
  widgets::{Block, List, ListState, Paragraph, Wrap},
};

pub struct PickerLayout {
  pub controls: Rect,
  pub results: Rect,
  pub preview: Rect,
  pub footer: Rect,
}

pub fn accent(theme: &Theme) -> Style {
  Style::new().fg(theme.accent).bold()
}

pub fn selected(theme: &Theme) -> Style {
  Style::new()
    .fg(theme.selected_foreground)
    .bg(theme.selected_background)
    .bold()
}

pub fn layout(
  frame: &mut Frame,
  theme: &Theme,
  title: &str,
  controls_height: u16,
  too_small: &str,
) -> Option<PickerLayout> {
  let area = frame.area();
  let base = Style::new().bg(theme.background).fg(theme.foreground);
  if area.width < 28 || area.height < 12 {
    frame.render_widget(
      Paragraph::new(too_small)
        .style(base)
        .wrap(Wrap { trim: true }),
      area,
    );
    return None;
  }
  // Kitty supplies the themed default background and the compositor draws
  // the window frame. Leave default-background cells translucent.
  let background = if theme.high_contrast {
    base
  } else {
    Style::new().fg(theme.foreground)
  };
  frame.render_widget(Block::new().style(background), area);
  let inner = area.inner(Margin::new(1, u16::from(area.height >= 19)));
  let [header, controls, body, footer] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(controls_height),
    Constraint::Min(3),
    Constraint::Length(if area.height >= 16 { 3 } else { 2 }),
  ])
  .areas(inner);
  let title = title.strip_prefix("ARGVUS ").unwrap_or(title);
  crate::chrome::draw_live_header(frame, header, theme, title, None);
  let [results, preview] = if body.width >= 76 {
    Layout::horizontal([Constraint::Fill(3), Constraint::Fill(2)])
      .spacing(1)
      .areas(body)
  } else {
    Layout::vertical([
      Constraint::Min(2),
      Constraint::Length(if body.height >= 7 { 3 } else { 1 }),
    ])
    .areas(body)
  };
  Some(PickerLayout {
    controls,
    results,
    preview,
    footer,
  })
}

pub fn search<'a>(theme: &Theme, label: &'a str, query: &'a str) -> Line<'a> {
  let mut spans = vec![Span::styled("› ", accent(theme))];
  if query.is_empty() {
    spans.push(Span::styled(label, Style::new().fg(theme.muted)));
  } else {
    spans.push(Span::styled(
      query,
      Style::new().fg(theme.foreground).bold(),
    ));
  }
  spans.push(Span::styled("▏", accent(theme)));
  Line::from(spans)
}

pub fn results<'a>(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  rows: impl IntoIterator<Item = Line<'a>>,
  index: Option<usize>,
) {
  let list = List::new(rows)
    .block(Block::bordered().border_style(Style::new().fg(theme.border)))
    .highlight_symbol("› ")
    .highlight_style(selected(theme));
  frame.render_stateful_widget(list, area, &mut ListState::default().with_selected(index));
}

pub fn preview(frame: &mut Frame, area: Rect, theme: &Theme, text: Vec<Line<'_>>) {
  let mut preview = Paragraph::new(text)
    .style(Style::new().bg(theme.surface).fg(theme.foreground))
    .wrap(Wrap { trim: false });
  if area.height > 2 {
    preview = preview.block(Block::bordered().border_style(Style::new().fg(theme.border)));
  }
  frame.render_widget(preview, area);
}

pub fn footer(frame: &mut Frame, area: Rect, theme: &Theme, actions: &[(&str, &str)]) {
  let mut spans = Vec::new();
  let muted = Style::new().fg(theme.muted);
  for (key, label) in actions {
    if !spans.is_empty() {
      spans.push(Span::styled(" · ", muted));
    }
    spans.push(Span::styled(*key, accent(theme)));
    spans.push(Span::styled(format!(" {label}"), muted));
  }
  frame.render_widget(
    Paragraph::new(Line::from(spans)).wrap(Wrap { trim: true }),
    area,
  );
}

#[cfg(test)]
mod tests {
  use super::*;
  use ratatui::{Terminal, backend::TestBackend};

  #[test]
  fn picker_adapts_its_panels_and_applies_theme_colors() {
    for (width, height) in [(20, 6), (42, 16), (92, 24)] {
      for (name, color) in [("argvus-dark", "#3070c0"), ("argvus-light", "#763020")] {
        let theme = Theme::load_for_theme_name_and_accent(name, Some(color));
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let mut shown = None;
        terminal
          .draw(|frame| {
            if let Some(view) = layout(frame, &theme, "ARGVUS Emoji", 3, "Too small") {
              results(frame, view.results, &theme, [Line::from("Emoji")], Some(0));
              preview(frame, view.preview, &theme, vec![Line::from("Preview")]);
              shown = Some((view.results, view.preview));
            }
          })
          .unwrap();
        let buffer = terminal.backend().buffer();
        if let Some((results, preview)) = shown {
          let header_y = u16::from(height >= 19);
          assert_eq!(buffer[(3, header_y)].symbol(), "A");
          assert_eq!(buffer[(3, header_y)].bg, theme.accent);
          assert_eq!(buffer[(12, header_y)].symbol(), "E");
          assert_eq!(buffer[(12, header_y)].fg, theme.foreground);
          assert_eq!(buffer[(0, header_y)].bg, ratatui::style::Color::Reset);
          assert_eq!(
            buffer[(results.x + 1, results.y + 1)].bg,
            theme.selected_background
          );
          assert_eq!(buffer[(preview.x, preview.y)].bg, theme.surface);
          assert_eq!(results.y == preview.y, width >= 80);
        } else {
          assert_eq!(buffer[(0, 0)].symbol(), "T");
        }
      }
    }
  }
}
