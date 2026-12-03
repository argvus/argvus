//! Shared TUI chrome.
use argvus_theme::Theme;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Widget, Wrap};

thread_local! {
  static CONTROL_CENTER_SEARCH_HINT: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Sets the global search hint for Control Center footer rendering.
pub fn set_control_center_search_hint(hint: Option<String>) {
  CONTROL_CENTER_SEARCH_HINT.with(|current| *current.borrow_mut() = hint);
}

thread_local! {
  static COMPACT_CONTROL_CENTER_HEADER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_compact_control_center_header(compact: bool) {
  COMPACT_CONTROL_CENTER_HEADER.with(|value| value.set(compact));
}

pub fn compact_control_center_header() -> bool {
  COMPACT_CONTROL_CENTER_HEADER.with(|value| value.get())
}

pub struct Header<'a> {
  pub title: &'a str,
  pub version: Option<&'a str>,
  pub version_label: &'a str,
}

/// Returns the monitor title without the ARGVUS badge drawn by the header.
pub fn monitor_header_title(key: &str, fallback: &str) -> String {
  argvus_i18n::I18n::new("taskbar")
    .ok()
    .and_then(|catalog| catalog.tr(key).strip_prefix("ARGVUS ").map(str::to_owned))
    .unwrap_or_else(|| fallback.to_owned())
}

/// Draws the compact ARGVUS header used by live monitor panels.
pub fn draw_live_header(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  title: &str,
  status: Option<&str>,
) {
  let inner = area.inner(Margin::new(1, 0));
  let minimum_title_width =
    u16::try_from(crate::text::display_width(title).saturating_add(10)).unwrap_or(u16::MAX);
  let status_width = status
    .map(|value| {
      u16::try_from(crate::text::display_width(value).saturating_add(1)).unwrap_or(u16::MAX)
    })
    .unwrap_or_default()
    .min(inner.width.saturating_sub(minimum_title_width));
  let columns =
    Layout::horizontal([Constraint::Fill(1), Constraint::Length(status_width)]).split(inner);
  frame.render_widget(
    Paragraph::new(Line::from(vec![
      Span::styled(
        " ARGVUS ",
        Style::new()
          .fg(theme.selected_foreground)
          .bg(theme.accent)
          .add_modifier(Modifier::BOLD),
      ),
      Span::styled(
        format!("  {title}"),
        Style::new()
          .fg(theme.foreground)
          .add_modifier(Modifier::BOLD),
      ),
    ]))
    .block(
      Block::default()
        .borders(Borders::BOTTOM)
        .border_style(Style::new().fg(theme.border)),
    ),
    columns[0],
  );
  if let Some(status) = status {
    frame.render_widget(
      Paragraph::new(status)
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.success)),
      columns[1],
    );
  }
}

/// Draws a compact one-line footer for live panels.
pub fn draw_live_footer(frame: &mut Frame, area: Rect, theme: &Theme, hints: &str) {
  frame.render_widget(
    Paragraph::new(hints).style(Style::new().fg(theme.muted)),
    area,
  );
}

#[derive(Debug, Clone, Copy)]
pub enum MessageKind {
  Info,
  Success,
  Error,
}

/// Draws the Control Center name above its optional navigation path.
pub fn draw_control_center_header(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  breadcrumb: &str,
  version: Option<(&str, &str)>,
) {
  crate::announcements::add(breadcrumb);
  if compact_control_center_header() {
    if !breadcrumb.is_empty() {
      frame.render_widget(
        Paragraph::new(breadcrumb).style(Style::new().fg(theme.foreground).bg(theme.surface)),
        area,
      );
    }
    return;
  }
  let rows = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).split(area);
  let title = rows[0].inner(Margin::new(1, 0));
  let version = version.map(|(label, value)| format!("{label} {value}"));
  let version_width = version
    .as_ref()
    .map_or(0, |value| {
      u16::try_from(crate::text::display_width(value) + 1).unwrap_or(u16::MAX)
    })
    .min(title.width.saturating_sub(24));
  let columns =
    Layout::horizontal([Constraint::Fill(1), Constraint::Length(version_width)]).split(title);
  frame.render_widget(
    Paragraph::new(Line::from(vec![
      Span::styled(
        " ARGVUS ",
        Style::new()
          .fg(theme.selected_foreground)
          .bg(theme.accent)
          .bold(),
      ),
      Span::styled(" Control Center", Style::new().fg(theme.foreground).bold()),
    ])),
    columns[0],
  );
  if let Some(version) = version {
    frame.render_widget(
      Paragraph::new(version)
        .right_aligned()
        .style(Style::new().fg(theme.muted)),
      columns[1],
    );
  }
  if !breadcrumb.is_empty() {
    frame.render_widget(
      Paragraph::new(breadcrumb)
        .alignment(if crate::menu::is_right_to_left() {
          Alignment::Right
        } else {
          Alignment::Left
        })
        .style(Style::new().fg(theme.foreground).bg(theme.surface)),
      rows[1].inner(Margin::new(1, 0)),
    );
  }
}

pub fn draw_header(frame: &mut Frame, area: Rect, theme: &Theme, header: Header<'_>) {
  Block::new()
    .bg(theme.surface)
    .render(area, frame.buffer_mut());
  let inner = area.inner(Margin::new(1, 0));
  let version_width = header
    .version
    .map(|version| {
      crate::text::display_width(header.version_label) + crate::text::display_width(version) + 3
    })
    .unwrap_or(0);
  let requested = version_width;
  let left_minimum = 10 + crate::text::display_width(header.title);
  let right_width = requested.min((inner.width as usize).saturating_sub(left_minimum));
  let right_to_left = crate::menu::is_right_to_left();
  let constraints = if right_to_left {
    [Constraint::Length(right_width as u16), Constraint::Fill(1)]
  } else {
    [Constraint::Fill(1), Constraint::Length(right_width as u16)]
  };
  let columns = Layout::horizontal(constraints).split(inner);
  let brand = if right_to_left {
    format!("{}  ARGVUS", header.title)
  } else {
    format!("ARGVUS  {}", header.title)
  };
  frame.render_widget(
    Paragraph::new(Line::from(vec![Span::styled(
      brand,
      Style::new().fg(theme.foreground),
    )]))
    .alignment(if right_to_left {
      Alignment::Right
    } else {
      Alignment::Left
    }),
    columns[usize::from(right_to_left)],
  );
  let mut right = Vec::new();
  if let Some(version) = header.version {
    right.push(Span::styled(
      format!("{} ", header.version_label),
      Style::new().fg(theme.muted),
    ));
    right.push(Span::styled(
      version.to_string(),
      Style::new().fg(theme.foreground),
    ));
    right.push(Span::raw("  "));
  }
  frame.render_widget(
    Paragraph::new(Line::from(right)).alignment(if right_to_left {
      Alignment::Left
    } else {
      Alignment::Right
    }),
    columns[usize::from(!right_to_left)],
  );
}

pub fn draw_footer(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  status: Option<(&str, MessageKind)>,
  hints: &str,
) {
  Block::new()
    .bg(theme.surface)
    .render(area, frame.buffer_mut());
  let rows = if area.height > 1 {
    Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).split(area)
  } else {
    Layout::vertical([Constraint::Length(0), Constraint::Length(1)]).split(area)
  };
  if let Some((text, kind)) = status {
    crate::announcements::add(text);
    let color = match kind {
      MessageKind::Info => theme.muted,
      MessageKind::Success => theme.success,
      MessageKind::Error => theme.error,
    };
    frame.render_widget(
      Paragraph::new(text)
        .alignment(if crate::menu::is_right_to_left() {
          Alignment::Right
        } else {
          Alignment::Left
        })
        .style(Style::new().fg(color)),
      rows[0].inner(Margin::new(1, 0)),
    );
  }
  let hints = CONTROL_CENTER_SEARCH_HINT.with(|hint| match hint.borrow().as_deref() {
    Some(search) if !hints.contains(search) => {
      let width = usize::from(rows[1].width.saturating_sub(2));
      let available = width.saturating_sub(crate::text::display_width(search) + 3);
      if available == 0 {
        search.to_owned()
      } else {
        format!("{}   {search}", crate::text::ellipsize(hints, available))
      }
    }
    _ => hints.to_owned(),
  });
  frame.render_widget(
    Paragraph::new(hints)
      .alignment(Alignment::Right)
      .style(Style::new().fg(theme.muted).bg(theme.surface)),
    rows[1].inner(Margin::new(1, 0)),
  );
}

pub fn draw_help(frame: &mut Frame, area: Rect, theme: &Theme, title: &str, lines: &[String]) {
  let width = area.width.saturating_sub(8).clamp(36, 68);
  let height = (lines.len() as u16 + 4).min(area.height).max(5);
  let popup = centered(area, width, height);
  frame.render_widget(Clear, popup);
  frame.render_widget(
    Paragraph::new(lines.join("\n"))
      .alignment(if crate::menu::is_right_to_left() {
        Alignment::Right
      } else {
        Alignment::Left
      })
      .wrap(Wrap { trim: false })
      .style(Style::new().fg(theme.foreground).bg(theme.background))
      .block(
        Block::new()
          .borders(Borders::ALL)
          .title(format!(" {title} "))
          .border_style(Style::new().fg(theme.border_active)),
      ),
    popup,
  );
}

pub fn draw_too_small(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  message: &str,
  minimum: &str,
  current: &str,
) {
  Block::new()
    .bg(theme.background)
    .render(area, frame.buffer_mut());
  let popup = centered(area, area.width.min(54), area.height.min(7));
  frame.render_widget(Clear, popup);
  frame.render_widget(
    Paragraph::new(format!(
      "{message}\n\n{minimum}: {}x{}\n{current}: {}x{}",
      crate::MIN_WIDTH,
      crate::MIN_HEIGHT,
      area.width,
      area.height
    ))
    .alignment(Alignment::Center)
    .block(
      Block::new()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(theme.error))
        .style(Style::new().bg(theme.background).fg(theme.foreground)),
    ),
    popup,
  );
}

pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
  Rect::new(
    area.x + area.width.saturating_sub(width) / 2,
    area.y + area.height.saturating_sub(height) / 2,
    width.min(area.width),
    height.min(area.height),
  )
}

#[cfg(test)]
mod tests {
  use super::*;
  use ratatui::{Terminal, backend::TestBackend};

  #[test]
  fn header_does_not_show_theme_name() {
    let mut theme = argvus_theme::Theme::load();
    theme.name = "argvus-dark".into();
    let mut terminal = Terminal::new(TestBackend::new(120, 3)).unwrap();
    terminal
      .draw(|frame| {
        draw_header(
          frame,
          Rect::new(0, 0, 120, 1),
          &theme,
          Header {
            title: "sample > header",
            version: Some("0.1.0"),
            version_label: "v",
          },
        );
      })
      .unwrap();
    let rendered = terminal
      .backend()
      .buffer()
      .content
      .iter()
      .map(|cell| cell.symbol())
      .collect::<String>();
    assert!(!rendered.contains("argvus-dark"), "{rendered}");
  }
}
