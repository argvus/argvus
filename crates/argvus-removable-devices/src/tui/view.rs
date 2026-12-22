//! Layout and drawing of the terminal interface.
mod details;
mod devices;

use super::{Pane, State, Status};
use crate::{actions::ActionKind, device::Device, gui::entries::state_words, i18n};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  chrome, icons, picker,
  text::{display_width, ellipsize, wrap_words},
};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Position, Rect},
  style::{Color, Style},
  text::{Line, Span},
  widgets::{Block, BorderType, Borders, Paragraph, Wrap},
};

/// Smallest terminal, in columns and rows, that shows the interface.
const MIN_FRAME: (u16, u16) = (28, 12);
/// Rows from which the content keeps a margin above and below it.
const MARGIN_ROWS: u16 = 19;
/// Content rows from which the sections are separated by empty rows.
const SPACED_ROWS: u16 = 22;
/// Body width from which the panels sit side by side.
const SIDE_BY_SIDE_WIDTH: u16 = 76;
/// Body height from which narrow terminals show both panels, one above the other.
const STACKED_ROWS: u16 = 16;
/// Panel height from which the title gets a row of its own.
const TITLED_ROWS: u16 = 9;
/// Rows a long message may use where the content has a margin; one elsewhere.
const MAX_MESSAGE_ROWS: usize = 3;

/// What reacts to a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
  Refresh,
  Device(usize),
  Action(ActionKind),
  Confirm,
  Cancel,
}

/// Where the last frame drew what the pointer can reach.
#[derive(Default)]
pub(super) struct Regions {
  targets: Vec<(Rect, Target)>,
  /// Rows of each list, for the mouse wheel.
  lists: Vec<(Rect, Pane)>,
  /// First device shown by the list.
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

  pub(super) fn pane(&self, position: Position) -> Option<Pane> {
    self
      .lists
      .iter()
      .find(|(area, _)| area.contains(position))
      .map(|(_, pane)| *pane)
  }
}

/// Shared catalogs that complete the texts of this application.
#[derive(Clone, Copy)]
pub(super) struct Labels {
  pub hints: Lang,
  pub controls: Lang,
}

struct Sections {
  header: Rect,
  summary: Rect,
  body: Rect,
  footer: Rect,
}

/// Splits the terminal. Short ones lose the empty rows first.
fn sections(area: Rect, summary_rows: u16, hints_width: usize) -> Sections {
  let gap = u16::from(area.height >= SPACED_ROWS);
  let hint_rows = hints_width
    .div_ceil(usize::from(area.width.saturating_sub(2)).max(1))
    .clamp(1, 2) as u16;
  let [header, summary, _, body, _, footer] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(summary_rows),
    Constraint::Length(gap),
    Constraint::Min(3),
    Constraint::Length(gap),
    Constraint::Length(hint_rows + 1),
  ])
  .areas(area);
  Sections {
    header,
    summary,
    body,
    footer,
  }
}

/// Areas of the device list and the details. Small terminals show only the
/// panel that has the keyboard.
fn panels(body: Rect, pane: Pane, devices: usize) -> (Option<Rect>, Option<Rect>) {
  if body.width >= SIDE_BY_SIDE_WIDTH {
    let [list, details] = Layout::horizontal([Constraint::Fill(6), Constraint::Fill(7)])
      .spacing(1)
      .areas(body);
    return (Some(list), Some(details));
  }
  if body.height >= STACKED_ROWS {
    let wanted = u16::try_from(devices).unwrap_or(u16::MAX).saturating_add(2);
    let [list, details] = Layout::vertical([
      Constraint::Length(wanted.clamp(4, body.height / 3)),
      Constraint::Fill(1),
    ])
    .areas(body);
    return (Some(list), Some(details));
  }
  match pane {
    Pane::Devices => (Some(body), None),
    Pane::Actions => (None, Some(body)),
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
      labels.controls,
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

  let has_margin = area.height >= MARGIN_ROWS;
  let area = area.inner(Margin::new(1, u16::from(has_margin)));
  let refresh = format!("{}  {}", icons::REFRESH, i18n::tr("device.refresh"));
  let refresh_width = u16::try_from(display_width(&refresh)).unwrap_or(u16::MAX);
  let message_width = usize::from(area.width.saturating_sub(refresh_width.saturating_add(4)));
  let (message, color) = summary(theme, state, labels);
  let max_rows = if has_margin { MAX_MESSAGE_ROWS } else { 1 };
  let message = message_rows(&message, message_width, max_rows);
  let hints = key_hints(state, labels);
  let sections = sections(area, message.len() as u16, hints_width(&hints));

  let title = i18n::tr("device.removable_devices");
  let title = title.strip_prefix("ARGVUS ").unwrap_or(title);
  chrome::draw_live_header(frame, sections.header, theme, title, None);
  let mut header_line = sections.header;
  header_line.y = header_line.bottom() - 1;
  header_line.height = 1;
  frame.render_widget(separator(theme), header_line);

  let row = sections.summary.inner(Margin::new(1, 0));
  let message: Vec<_> = message.into_iter().map(Line::from).collect();
  frame.render_widget(Paragraph::new(message).style(Style::new().fg(color)), row);
  let refresh_width = refresh_width.min(row.width);
  let button = Rect::new(row.right() - refresh_width, row.y, refresh_width, 1);
  let refresh = Line::from(vec![
    Span::styled(icons::REFRESH, picker::accent(theme)),
    Span::raw(format!("  {}", i18n::tr("device.refresh"))),
  ]);
  frame.render_widget(refresh, button);
  regions.targets.push((button, Target::Refresh));

  let (list, details) = panels(sections.body, state.pane, state.devices.len());
  if let Some(list) = list {
    devices::draw(frame, list, theme, state, &mut regions);
  }
  if let Some(details) = details {
    details::draw(frame, details, theme, state, labels, &mut regions);
  }
  draw_footer(frame, sections.footer, theme, &hints);
  regions
}

/// Text above the panels: the last message or the number of devices.
fn summary(theme: &Theme, state: &State, labels: Labels) -> (String, Color) {
  match &state.status {
    Status::Loading => (tr(labels.hints, "loading").to_owned(), theme.muted),
    Status::Done(message) => (message.clone(), theme.success),
    Status::Error(message) => (message.clone(), theme.error),
    Status::Idle if state.offline => (
      i18n::tr("device.cannot_connect_to_system_bus").to_owned(),
      theme.error,
    ),
    Status::Idle => {
      let text = match state.devices.len() {
        0 => i18n::tr("device.no_removable_devices").to_owned(),
        1 => i18n::tr("view.connected_one").to_owned(),
        count => i18n::tr("view.connected_many").replace("{count}", &count.to_string()),
      };
      (text, theme.foreground)
    }
  }
}

fn message_rows(message: &str, width: usize, max_rows: usize) -> Vec<String> {
  let mut rows = wrap_words(message, width.max(1));
  if rows.len() > max_rows {
    rows.truncate(max_rows);
    if let Some(last) = rows.last_mut() {
      *last = ellipsize(&format!("{last} …"), width);
    }
  }
  if rows.is_empty() {
    rows.push(String::new());
  }
  rows
}

fn separator(theme: &Theme) -> Block<'static> {
  Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(theme.accent))
}

/// Draws a framed panel and returns its interior. The title sits above a line;
/// short panels show it on the frame itself.
fn titled_panel(frame: &mut Frame, area: Rect, theme: &Theme, title: &str) -> Rect {
  let corners = if theme.rounded_corners {
    BorderType::Rounded
  } else {
    BorderType::Plain
  };
  let block = Block::bordered()
    .border_type(corners)
    .border_style(Style::new().fg(theme.accent));
  let mut interior = block.inner(area).inner(Margin::new(1, 0));
  if area.height < TITLED_ROWS {
    let title = Line::styled(format!(" {title} "), picker::accent(theme));
    frame.render_widget(block.title(title), area);
    return interior;
  }
  frame.render_widget(block, area);
  let title = Line::styled(format!(" {title}"), picker::accent(theme));
  frame.render_widget(title, Rect::new(interior.x, interior.y, interior.width, 1));
  let line = Rect::new(interior.x, interior.y + 1, interior.width, 1);
  frame.render_widget(separator(theme), line);
  interior.y += 2;
  interior.height -= 2;
  interior
}

/// Style of a selected row. Only the panel with the keyboard fills it.
fn selection(theme: &Theme, has_focus: bool) -> Style {
  if has_focus {
    picker::selected(theme)
  } else {
    picker::accent(theme).bg(theme.surface)
  }
}

/// Mark and name of the device state, with its color.
fn device_status(theme: &Theme, device: &Device) -> (String, Color) {
  let locked = device.encrypted && device.locked;
  let (mark, color) = if locked {
    (icons::LOCK, theme.warning)
  } else if device.mounted {
    ("●", theme.success)
  } else {
    ("○", theme.muted)
  };
  let label = capitalized(i18n::tr(state_words(locked, device.mounted)));
  (format!("{mark} {label}"), color)
}

fn capitalized(text: &str) -> String {
  let mut characters = text.chars();
  characters
    .next()
    .map(|first| first.to_uppercase().chain(characters).collect())
    .unwrap_or_default()
}

/// Moves the previous scroll position only as far as the selection requires,
/// without leaving empty rows below the last item.
fn first_visible(previous: usize, selected: usize, visible: usize, total: usize) -> usize {
  previous
    .clamp((selected + 1).saturating_sub(visible), selected)
    .min(total.saturating_sub(visible))
}

type KeyHint = (&'static str, &'static str);

fn key_hints(state: &State, labels: Labels) -> Vec<KeyHint> {
  let control = |key| tr(labels.controls, key);
  if state.confirmation.is_some() {
    return vec![
      ("Enter", control("control_center.hint.confirm")),
      ("Esc", tr(labels.hints, "cancel")),
    ];
  }
  let (enter, escape) = match state.pane {
    Pane::Devices if state.open_only => (i18n::tr("device.open"), tr(labels.hints, "close")),
    Pane::Devices => (
      control("control_center.hint.select"),
      tr(labels.hints, "close"),
    ),
    Pane::Actions => (
      control("control_center.hint.run"),
      control("control_center.hint.back"),
    ),
  };
  vec![
    ("↑↓", tr(labels.hints, "navigate")),
    ("Tab", i18n::tr("view.switch_panel")),
    ("Enter", enter),
    ("r", i18n::tr("device.refresh")),
    ("Esc", escape),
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
