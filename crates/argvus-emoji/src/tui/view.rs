//! Layout and drawing of the terminal picker.
mod details;
mod list;

use super::{Focus, State};
use crate::CATEGORIES;
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{chrome, filter_search, icons, picker, text::display_width};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Position, Rect},
  style::{Color, Style},
  text::{Line, Span},
  widgets::{Block, BorderType, Borders, Paragraph, Wrap},
};
use std::ops::Range;

/// Smallest terminal, in columns and rows, that shows the picker.
const MIN_FRAME: (u16, u16) = (28, 12);
/// Rows from which the content keeps a margin above and below it.
const MARGIN_ROWS: u16 = 19;
/// Content rows from which the sections are separated by empty rows.
const SPACED_ROWS: u16 = 22;
/// Content rows from which the search field gets a frame.
const FRAMED_ROWS: u16 = 16;
/// Body width from which the details sit beside the list.
const SIDE_BY_SIDE_WIDTH: u16 = 76;
/// Stacked body height from which the details keep all their fields.
const FULL_DETAILS_ROWS: u16 = 20;
/// Panel height from which the title gets a row of its own.
const TITLED_ROWS: u16 = 9;
const MAX_TAB_GAP: usize = 2;

/// What reacts to a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
  Category(usize),
  Row(usize),
  RowFavorite(usize),
  Insert,
  Copy,
  Favorite,
}

/// Where the last frame drew what the pointer can reach.
#[derive(Default)]
pub(super) struct Regions {
  targets: Vec<(Rect, Target)>,
  /// Rows of the list, for the mouse wheel.
  pub list: Rect,
  /// First result shown by the list.
  pub scroll: usize,
}

impl Regions {
  pub(super) fn target(&self, position: Position) -> Option<Target> {
    self
      .targets
      .iter()
      .find(|(area, _)| area.contains(position))
      .map(|(_, target)| *target)
  }
}

/// Catalogs the picker takes its texts from.
#[derive(Clone, Copy)]
pub(super) struct Labels {
  pub emoji: Lang,
  pub hints: Lang,
  pub launcher: Lang,
  pub settings: Lang,
}

struct Sections {
  header: Rect,
  search: Rect,
  tabs: Rect,
  list: Rect,
  details: Rect,
  footer: Rect,
}

/// Splits the terminal. Short ones lose the empty rows first and the frame of
/// the search field next, so the list stays usable.
fn sections(area: Rect, hints_width: usize) -> Sections {
  let area = area.inner(Margin::new(1, u16::from(area.height >= MARGIN_ROWS)));
  let gap = u16::from(area.height >= SPACED_ROWS);
  let framed = area.height >= FRAMED_ROWS;
  let hint_rows = hints_width
    .div_ceil(usize::from(area.width.saturating_sub(2)).max(1))
    .clamp(1, 2) as u16;
  let [header, _, search, tabs, _, body, _, footer] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(gap),
    Constraint::Length(if framed { 4 } else { 1 }),
    Constraint::Length(1),
    Constraint::Length(gap),
    Constraint::Min(3),
    Constraint::Length(gap),
    Constraint::Length(hint_rows + 1),
  ])
  .areas(area);
  let [list, details] = if body.width >= SIDE_BY_SIDE_WIDTH {
    Layout::horizontal([Constraint::Fill(3), Constraint::Fill(2)])
      .spacing(1)
      .areas(body)
  } else {
    let details_rows = match body.height {
      FULL_DETAILS_ROWS.. => 11,
      7.. => 3,
      _ => 1,
    };
    Layout::vertical([Constraint::Min(2), Constraint::Length(details_rows)]).areas(body)
  };
  Sections {
    header,
    search,
    tabs,
    list,
    details,
    footer,
  }
}

pub(super) fn draw(frame: &mut Frame, theme: &Theme, state: &State, labels: Labels) -> Regions {
  let mut regions = Regions {
    scroll: state.scroll,
    ..Regions::default()
  };
  let area = frame.area();
  let base = Style::new().bg(theme.background).fg(theme.foreground);
  if area.width < MIN_FRAME.0 || area.height < MIN_FRAME.1 {
    let message = tr(
      labels.settings,
      "control_center.terminal_window_is_too_small",
    );
    let message = Paragraph::new(message)
      .style(base)
      .wrap(Wrap { trim: true });
    frame.render_widget(message, area);
    return regions;
  }
  // Kitty supplies the themed default background; keep it translucent.
  let background = if theme.high_contrast {
    base
  } else {
    Style::new().fg(theme.foreground)
  };
  frame.render_widget(Block::new().style(background), area);

  let hints = key_hints(state, labels);
  let sections = sections(area, hints_width(&hints));
  chrome::draw_live_header(frame, sections.header, theme, "Emoji", None);
  let header_line = Rect::new(
    sections.header.x,
    sections.header.bottom() - 1,
    sections.header.width,
    1,
  );
  frame.render_widget(separator(theme), header_line);
  draw_search(frame, sections.search, theme, state, labels.emoji);
  draw_tabs(
    frame,
    sections.tabs,
    theme,
    state,
    labels.emoji,
    &mut regions,
  );
  list::draw(
    frame,
    sections.list,
    theme,
    state,
    labels.emoji,
    &mut regions,
  );
  details::draw(
    frame,
    sections.details,
    theme,
    state,
    labels.emoji,
    &mut regions,
  );
  draw_footer(frame, sections.footer, theme, &hints);
  regions
}

/// Frame whose corners follow the desktop rounding.
fn outline(theme: &Theme, color: Color) -> Block<'static> {
  let corners = if theme.rounded_corners {
    BorderType::Rounded
  } else {
    BorderType::Plain
  };
  Block::bordered()
    .border_type(corners)
    .border_style(Style::new().fg(color))
}

fn separator(theme: &Theme) -> Block<'static> {
  Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(theme.accent))
}

/// Border color of a panel: the accent when the arrows act on it.
fn focus_color(theme: &Theme, focused: bool) -> Color {
  if focused { theme.accent } else { theme.muted }
}

/// Draws a framed panel and returns its interior. The title sits above a line
/// joined to the frame; short panels show it on the frame itself.
fn titled_panel(frame: &mut Frame, area: Rect, theme: &Theme, title: &str, color: Color) -> Rect {
  let block = outline(theme, color);
  let title = Line::styled(format!(" {title} "), picker::accent(theme));
  let mut interior = block.inner(area);
  if area.height < TITLED_ROWS {
    frame.render_widget(block.title(title), area);
    return interior;
  }
  frame.render_widget(block, area);
  frame.render_widget(title, Rect::new(interior.x, interior.y, interior.width, 1));
  let line = format!("├{}┤", "─".repeat(usize::from(interior.width)));
  frame.render_widget(
    Line::styled(line, Style::new().fg(color)),
    Rect::new(area.x, interior.y + 1, area.width, 1),
  );
  interior.y += 2;
  interior.height -= 2;
  interior
}

/// Search field. Where there is room, its hint is a caption above the frame;
/// otherwise the hint is the placeholder inside the field.
fn draw_search(frame: &mut Frame, area: Rect, theme: &Theme, state: &State, lang: Lang) {
  let captioned = area.height >= 4;
  let area = if captioned {
    let [caption, rest] =
      Layout::vertical([Constraint::Length(1), Constraint::Length(3)]).areas(area);
    let hint = format!(" {}", tr(lang, "search"));
    frame.render_widget(Line::styled(hint, Style::new().fg(theme.muted)), caption);
    rest
  } else {
    area
  };
  let field = if area.height >= 3 {
    let block = outline(theme, theme.accent);
    let interior = block.inner(area);
    frame.render_widget(block, area);
    interior
  } else {
    area
  };
  let text = if !state.query.is_empty() {
    Span::styled(
      state.query.as_str(),
      Style::new().fg(theme.foreground).bold(),
    )
  } else if captioned {
    Span::raw("")
  } else {
    Span::styled(tr(lang, "search"), Style::new().fg(theme.muted))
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

/// Tabs to show and the gap between them: all of them when they fit, otherwise
/// a run around the active one.
fn visible_tabs(widths: &[usize], active: usize, room: usize) -> (Range<usize>, usize) {
  let total: usize = widths.iter().sum();
  let gaps = widths.len().saturating_sub(1);
  if let Some(gap) = (0..=MAX_TAB_GAP)
    .rev()
    .find(|gap| total + gap * gaps <= room)
  {
    return (0..widths.len(), gap);
  }
  let mut shown = active..active + 1;
  let mut used = widths[active];
  loop {
    let after = widths
      .get(shown.end)
      .filter(|width| used + **width <= room)
      .copied();
    if let Some(width) = after {
      used += width;
      shown.end += 1;
    }
    let before = shown
      .start
      .checked_sub(1)
      .map(|index| widths[index])
      .filter(|width| used + width <= room);
    if let Some(width) = before {
      used += width;
      shown.start -= 1;
    }
    if after.is_none() && before.is_none() {
      return (shown, 0);
    }
  }
}

fn draw_tabs(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  lang: Lang,
  regions: &mut Regions,
) {
  let labels = CATEGORIES.map(|key| format!(" {} ", tr(lang, key)));
  let widths = labels.each_ref().map(|label| display_width(label));
  let (shown, gap) = visible_tabs(&widths, state.category, usize::from(area.width));
  let mut offset = 0;
  for category in shown {
    let left = u16::try_from(offset).unwrap_or(u16::MAX);
    let width = u16::try_from(widths[category]).unwrap_or(u16::MAX);
    let tab = Rect::new(area.x.saturating_add(left), area.y, width, 1).intersection(area);
    let style = if category == state.category {
      picker::selected(theme)
    } else {
      Style::new().fg(theme.foreground)
    };
    frame.render_widget(Paragraph::new(labels[category].as_str()).style(style), tab);
    regions.targets.push((tab, Target::Category(category)));
    offset += widths[category] + gap;
  }
}

type KeyHint = (&'static str, &'static str);

fn key_hints(state: &State, labels: Labels) -> [KeyHint; 7] {
  let enter_label = match state.focus {
    Focus::List | Focus::Insert => "insert",
    Focus::Copy => "copy",
    Focus::Favorite => "favorite",
  };
  [
    ("↑↓", tr(labels.hints, "navigate")),
    ("←→", tr(labels.emoji, "category")),
    ("Tab", tr(labels.launcher, "universal.buttons")),
    ("Ctrl+C", tr(labels.emoji, "copy")),
    ("Ctrl+D", tr(labels.emoji, "favorite")),
    ("Enter", tr(labels.emoji, enter_label)),
    ("Esc", tr(labels.hints, "close")),
  ]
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
