//! Layout and drawing of the terminal forecast.
use super::{App, Locations, Reading, Tab};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  announcements, chrome, picker,
  text::{display_width, ellipsize},
};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Rect},
  style::Style,
  text::{Line, Span},
  widgets::{Block, BorderType, Borders, Paragraph, Tabs, Wrap},
};

mod chart;
mod digits;
mod forecast;
mod locations;

use forecast::Forecast;
use locations::draw_locations;

/// Smallest terminal, in columns and rows, that shows the forecast.
const MIN_FRAME: (u16, u16) = (28, 12);
/// Rows from which the content keeps a margin above and below it.
const MARGIN_ROWS: u16 = 19;
/// Rows from which the sections are separated by empty rows.
const SPACED_ROWS: u16 = 29;
const MARKER: &str = "› ";

/// Catalogs the forecast takes its texts from.
#[derive(Clone, Copy)]
pub(super) struct Labels {
  weather: Lang,
  picker: Lang,
  clipboard: Lang,
  controls: Lang,
}

impl Labels {
  pub(super) fn new(locale: &str) -> Self {
    Self {
      weather: Lang::for_domain(locale, "control-panel"),
      picker: Lang::for_domain(locale, "weather-picker"),
      clipboard: Lang::for_domain(locale, "clipboard"),
      controls: Lang::for_domain(locale, "control-center"),
    }
  }

  fn tab(self, tab: Tab) -> &'static str {
    let key = match tab {
      Tab::Now => "weather.current",
      Tab::Hourly => "weather.hourly",
      Tab::Daily => "weather.forecast",
    };
    tr(self.weather, key)
  }

  /// Label for terminals where the full names do not fit side by side.
  fn short_tab(self, tab: Tab) -> &'static str {
    let key = match tab {
      Tab::Now => "weather.current",
      Tab::Hourly => "weather.hourly_tab",
      Tab::Daily => "weather.daily_tab",
    };
    tr(self.weather, key)
  }
}

struct Sections {
  header: Rect,
  tabs: Rect,
  status: Rect,
  body: Rect,
  footer: Rect,
}

/// Splits the terminal. Short ones lose the empty rows first.
fn sections(area: Rect, status_rows: u16, hints_width: usize) -> Sections {
  let gap = u16::from(area.height >= SPACED_ROWS);
  let area = content_area(area);
  let hint_columns = usize::from(area.width.saturating_sub(2)).max(1);
  let hint_rows = if hints_width > hint_columns { 2 } else { 1 };
  let [header, _, tabs, status, _, body, _, footer] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(gap),
    Constraint::Length(1),
    Constraint::Length(status_rows),
    Constraint::Length(gap),
    Constraint::Min(3),
    Constraint::Length(gap),
    Constraint::Length(hint_rows + 1),
  ])
  .areas(area);
  Sections {
    header,
    tabs,
    status,
    body,
    footer,
  }
}

fn content_area(area: Rect) -> Rect {
  area.inner(Margin::new(1, u16::from(area.height >= MARGIN_ROWS)))
}

pub(super) fn draw(
  frame: &mut Frame,
  theme: &Theme,
  app: &mut App,
  reading: &Reading,
  labels: Labels,
) {
  let area = frame.area();
  let base = Style::new().bg(theme.background).fg(theme.foreground);
  if area.width < MIN_FRAME.0 || area.height < MIN_FRAME.1 {
    let message = tr(
      labels.controls,
      "control_center.terminal_window_is_too_small",
    );
    let message = Paragraph::new(message)
      .style(base)
      .wrap(Wrap { trim: true });
    frame.render_widget(message, area);
    return;
  }
  // Kitty supplies the themed default background; keep it translucent.
  let background = if theme.high_contrast {
    base
  } else {
    Style::new().fg(theme.foreground)
  };
  frame.render_widget(Block::new().style(background), area);

  let hints = key_hints(app.locations.as_ref(), labels);
  let hints_width = hints_width(&hints);
  if let Some(page) = &app.locations {
    let sections = sections(area, 0, hints_width);
    draw_header(frame, sections.header, theme, "", labels);
    draw_locations(
      frame,
      sections.tabs.union(sections.body),
      theme,
      page,
      reading,
      labels,
    );
    draw_footer(frame, sections.footer, theme, &hints);
    return;
  }

  let tabs = tab_titles(labels, content_area(area).width);
  let tabs_width = titles_width(&tabs);
  let is_status_beside =
    tabs_width + 2 + display_width(&reading.status) <= usize::from(content_area(area).width);
  let sections = sections(area, u16::from(!is_status_beside), hints_width);
  draw_header(frame, sections.header, theme, &reading.place, labels);
  let status_area = if is_status_beside {
    sections.tabs
  } else {
    sections.status
  };
  announcements::add(labels.tab(app.tab));
  draw_tabs(frame, sections.tabs, theme, tabs, app.tab);
  draw_status(frame, status_area, theme, app, reading);
  match &app.dashboard.data {
    Some(data) => {
      let forecast = Forecast {
        data,
        fahrenheit: reading.fahrenheit,
        theme,
        labels,
      };
      match app.tab {
        Tab::Now => forecast.draw_now(frame, sections.body, &mut app.table),
        Tab::Hourly => forecast.draw_hourly(frame, sections.body, &mut app.table),
        Tab::Daily => forecast.draw_daily(frame, sections.body, &mut app.table),
      }
    }
    None => {
      let block = panel(theme, labels.tab(app.tab));
      draw_message(frame, block.inner(sections.body), theme, &reading.status);
      frame.render_widget(block, sections.body);
    }
  }
  draw_footer(frame, sections.footer, theme, &hints);
}

/// Frame in the accent color whose corners follow the desktop rounding.
fn panel(theme: &Theme, title: &str) -> Block<'static> {
  let corners = if theme.rounded_corners {
    BorderType::Rounded
  } else {
    BorderType::Plain
  };
  let block = Block::bordered()
    .border_type(corners)
    .border_style(Style::new().fg(theme.accent));
  if title.is_empty() {
    block
  } else {
    block.title(Span::styled(format!(" {title} "), picker::accent(theme)))
  }
}

fn separator(theme: &Theme) -> Block<'static> {
  Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(theme.accent))
}

/// Draws `line` at the right edge without restyling the rest of the row, which
/// rendering an aligned line in the whole area would do.
fn draw_right(frame: &mut Frame, area: Rect, line: Line) {
  let width = u16::try_from(line.width())
    .unwrap_or(u16::MAX)
    .min(area.width);
  let line_area = Rect::new(area.right() - width, area.y, width, area.height);
  frame.render_widget(line, line_area);
}

fn muted(theme: &Theme) -> Style {
  Style::new().fg(theme.muted)
}

/// Text in the middle of a panel that has nothing else to show.
fn draw_message(frame: &mut Frame, area: Rect, theme: &Theme, message: &str) {
  let top = area.height.saturating_sub(1) / 2;
  let row = Rect::new(area.x, area.y + top, area.width, area.height - top);
  let message = Paragraph::new(message)
    .style(muted(theme))
    .centered()
    .wrap(Wrap { trim: true });
  frame.render_widget(message, row);
}

fn draw_header(frame: &mut Frame, area: Rect, theme: &Theme, place: &str, labels: Labels) {
  let title = tr(labels.weather, "weather.notification.title");
  chrome::draw_live_header(frame, area, theme, title, None);
  let line = Rect::new(area.x, area.bottom() - 1, area.width, 1);
  frame.render_widget(separator(theme), line);
  // Margin, brand, gap before the title and gap before the place.
  let used = u16::try_from(display_width(title) + 13).unwrap_or(u16::MAX);
  let room = area.width.saturating_sub(used + 1);
  let place_area = Rect::new(area.x + area.width - room - 1, area.y, room, 1);
  let place = ellipsize(place, usize::from(room));
  draw_right(frame, place_area, Line::raw(place));
}

/// Tab titles that fit in `room` columns: the full names, the short ones, or
/// the short ones cut to equal shares.
fn tab_titles(labels: Labels, room: u16) -> Vec<String> {
  let room = usize::from(room);
  for name in [Labels::tab, Labels::short_tab] {
    let titles: Vec<_> = Tab::ALL
      .iter()
      .map(|tab| format!(" {} ", name(labels, *tab)))
      .collect();
    if titles_width(&titles) <= room {
      return titles;
    }
  }
  let share = room.saturating_sub(Tab::ALL.len() - 1) / Tab::ALL.len();
  let titles = Tab::ALL
    .iter()
    .map(|tab| ellipsize(labels.short_tab(*tab), share));
  titles.collect()
}

fn titles_width(titles: &[String]) -> usize {
  titles
    .iter()
    .map(|title| display_width(title))
    .sum::<usize>()
    + titles.len()
    - 1
}

fn draw_tabs(frame: &mut Frame, area: Rect, theme: &Theme, titles: Vec<String>, tab: Tab) {
  let tabs = Tabs::new(titles)
    .select(Tab::ALL.iter().position(|other| *other == tab))
    .style(Style::new().fg(theme.foreground))
    .highlight_style(picker::selected(theme))
    .padding("", "")
    .divider(" ");
  frame.render_widget(tabs, area);
}

fn draw_status(frame: &mut Frame, area: Rect, theme: &Theme, app: &App, reading: &Reading) {
  let has_failed = app.dashboard.error && app.dashboard.job.is_none();
  let color = if has_failed { theme.error } else { theme.muted };
  let status = ellipsize(&reading.status, usize::from(area.width));
  let status = Line::styled(status, Style::new().fg(color));
  draw_right(frame, area, status);
}

type KeyHint = (&'static str, &'static str);

/// Splits a translated list such as `Tab Views · R Refresh` into keys and labels.
fn parse_hints(text: &'static str) -> impl Iterator<Item = KeyHint> {
  text
    .split(" · ")
    .map(|hint| hint.split_once(' ').unwrap_or((hint, "")))
}

fn key_hints(locations: Option<&Locations>, labels: Labels) -> Vec<KeyHint> {
  let Some(page) = locations else {
    let mut hints: Vec<_> = parse_hints(tr(labels.weather, "weather.keys")).collect();
    hints.push(("Esc", tr(labels.clipboard, "close")));
    return hints;
  };
  if page.is_confirming_clear {
    return vec![
      ("Enter", tr(labels.picker, "clear")),
      ("Esc", tr(labels.clipboard, "cancel")),
    ];
  }
  let mut hints: Vec<_> = parse_hints(tr(labels.weather, "weather.location_keys")).collect();
  hints.push(("Esc", tr(labels.controls, "control_center.hint.back")));
  hints
}

/// Columns `picker::footer` needs to show the hints on one row.
fn hints_width(hints: &[KeyHint]) -> usize {
  let widths = hints
    .iter()
    .map(|(key, label)| display_width(key) + 2 + 1 + display_width(label));
  widths.sum::<usize>() + 2 * hints.len().saturating_sub(1)
}

fn draw_footer(frame: &mut Frame, area: Rect, theme: &Theme, hints: &[KeyHint]) {
  let [line, hint_rows] =
    Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
  frame.render_widget(separator(theme), line);
  picker::footer(frame, hint_rows.inner(Margin::new(1, 0)), theme, hints);
}

#[cfg(test)]
mod tests;
