//! Layout and drawing of the Clipboard picker.
use super::{Focus, State, Status};
use crate::clipboard::{Kind, Record};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  chrome,
  confirm::{ConfirmDialog, ConfirmState, draw_confirm},
  filter_search,
  framed_picker::{
    BUTTON_GAP, ButtonLook, button_widths, draw_button, draw_footer, first_visible, hints_width,
    outline, separator,
  },
  icons, picker,
  text::{display_width, ellipsize, fit_to_width, wrap_words},
};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Position, Rect},
  style::{Modifier, Style},
  text::{Line, Span},
  widgets::{Block, Paragraph, Wrap},
};

/// Smallest terminal, in columns and rows, that shows the picker.
const MIN_FRAME: (u16, u16) = (28, 12);
/// Rows from which the content keeps a margin above and below it.
const MARGIN_ROWS: u16 = 19;
/// Content rows from which the sections are separated by empty rows.
const SPACED_ROWS: u16 = 22;
/// Content rows from which the search field gets a frame.
const FRAMED_SEARCH_ROWS: u16 = 16;
/// Panel height from which the search hint is a caption above the field. The
/// caption costs a row that the preview needs for its buttons.
const CAPTIONED_SEARCH_ROWS: u16 = 20;
/// Body width from which the preview sits beside the list.
const SIDE_BY_SIDE_WIDTH: u16 = 76;
/// Panel height from which the title gets a row of its own.
const TITLED_ROWS: u16 = 7;
/// Table rows from which the first one names the columns.
const TABLE_HEADER_ROWS: u16 = 3;
/// Preview rows from which the buttons get a frame.
const FRAMED_BUTTON_ROWS: u16 = 8;
/// Preview rows from which the buttons fit below the content.
const BUTTON_ROWS: u16 = 3;
/// Columns before the kind: the selection marker and the space around it.
const MARKER_WIDTH: usize = 3;
/// Columns between the kind and the content. The table header leaves the
/// middle one unpainted.
const COLUMN_GAP: usize = 3;

/// What reacts to a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
  Row(usize),
  Copy,
  Clear,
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
  /// Regions with one clickable area, for the picker tests.
  #[cfg(test)]
  pub(super) fn with_target(area: Rect, target: Target) -> Self {
    Self {
      targets: vec![(area, target)],
      ..Self::default()
    }
  }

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
  clipboard: Lang,
  launcher: Lang,
  settings: Lang,
}

impl Labels {
  pub(super) fn new(clipboard: Lang) -> Self {
    Self {
      clipboard,
      launcher: Lang::for_domain(&clipboard.locale(), "launcher"),
      settings: Lang::for_domain(&clipboard.locale(), "control-center"),
    }
  }
}

struct Sections {
  header: Rect,
  search: Rect,
  list: Rect,
  preview: Rect,
  footer: Rect,
}

/// Splits the terminal. Short ones lose the empty rows first and the frame of
/// the search field next, so the list stays usable.
fn sections(area: Rect, hints_width: usize) -> Sections {
  let area = area.inner(Margin::new(1, u16::from(area.height >= MARGIN_ROWS)));
  let gap = u16::from(area.height >= SPACED_ROWS);
  let search_rows = if area.height >= CAPTIONED_SEARCH_ROWS {
    4
  } else if area.height >= FRAMED_SEARCH_ROWS {
    3
  } else {
    1
  };
  let hint_columns = usize::from(area.width.saturating_sub(2)).max(1);
  let hint_rows = if hints_width > hint_columns { 2 } else { 1 };
  let [header, _, search, _, body, _, footer] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(gap),
    Constraint::Length(search_rows),
    Constraint::Length(gap),
    Constraint::Min(3),
    Constraint::Length(gap),
    Constraint::Length(hint_rows + 1),
  ])
  .areas(area);
  let [list, preview] = if body.width >= SIDE_BY_SIDE_WIDTH {
    Layout::horizontal([Constraint::Fill(5), Constraint::Fill(4)])
      .spacing(1)
      .areas(body)
  } else {
    // The list keeps its frame and at least one row.
    let list_rows = (body.height / 2).max(3);
    Layout::vertical([Constraint::Length(list_rows), Constraint::Fill(1)]).areas(body)
  };
  Sections {
    header,
    search,
    list,
    preview,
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
  draw_header(frame, sections.header, theme, labels);
  draw_search(frame, sections.search, theme, state, labels);
  draw_list(frame, sections.list, theme, state, labels, &mut regions);
  draw_preview(frame, sections.preview, theme, state, labels, &mut regions);
  draw_footer(frame, sections.footer, theme, &hints);
  if let Some(confirmation) = &state.confirmation {
    draw_clear_confirmation(frame, area, theme, labels, confirmation);
  }
  regions
}

fn draw_header(frame: &mut Frame, area: Rect, theme: &Theme, labels: Labels) {
  let title = tr(labels.clipboard, "title");
  let title = title.strip_prefix("ARGVUS ").unwrap_or(title);
  chrome::draw_live_header(frame, area, theme, title, None);
  let line = Rect::new(area.x, area.bottom() - 1, area.width, 1);
  frame.render_widget(separator(theme), line);
}

/// Search field. Where there is room, its hint is a small caption above the
/// frame; otherwise the hint is the placeholder inside the field.
fn draw_search(frame: &mut Frame, area: Rect, theme: &Theme, state: &State, labels: Labels) {
  let hint = tr(labels.clipboard, "search");
  let is_captioned = area.height >= 4;
  let field = if is_captioned {
    let [caption, framed] =
      Layout::vertical([Constraint::Length(1), Constraint::Length(3)]).areas(area);
    // Terminal cells have no smaller font, so the caption is dimmed instead.
    let caption_style = Style::new().fg(theme.muted).add_modifier(Modifier::DIM);
    frame.render_widget(Line::styled(format!(" {hint}"), caption_style), caption);
    let block = outline(theme);
    let interior = block.inner(framed);
    frame.render_widget(block, framed);
    interior
  } else if area.height >= 3 {
    let block = outline(theme);
    let interior = block.inner(area);
    frame.render_widget(block, area);
    interior
  } else {
    area
  };
  let text = if state.query.is_empty() && !is_captioned {
    Span::styled(hint, Style::new().fg(theme.muted))
  } else if state.query.is_empty() {
    Span::raw("")
  } else {
    Span::styled(
      state.query.as_str(),
      Style::new().fg(theme.foreground).bold(),
    )
  };
  let line = Line::from(vec![
    Span::raw(format!(" {}  ", icons::SEARCH)),
    text,
    Span::styled(filter_search::cursor(), picker::accent(theme)),
  ]);
  // The end of a long query stays visible, because that is where text is typed.
  let hidden = if state.query.is_empty() {
    0
  } else {
    line.width().saturating_sub(usize::from(field.width))
  };
  let hidden = u16::try_from(hidden).unwrap_or(u16::MAX);
  frame.render_widget(Paragraph::new(line).scroll((0, hidden)), field);
}

/// Draws a framed panel and returns its interior below the title. Short panels
/// show the title on the frame itself.
fn titled_panel(frame: &mut Frame, area: Rect, theme: &Theme, title: &str) -> Rect {
  let block = outline(theme);
  let title = Line::styled(format!(" {title} "), picker::accent(theme));
  let mut interior = block.inner(area);
  if area.height < TITLED_ROWS {
    frame.render_widget(block.title(title), area);
    return interior;
  }
  frame.render_widget(block, area);
  frame.render_widget(title, take_top(&mut interior));
  interior
}

/// Removes the first row of `area` and returns it.
fn take_top(area: &mut Rect) -> Rect {
  let row = Rect::new(area.x, area.y, area.width, area.height.min(1));
  area.y += row.height;
  area.height -= row.height;
  row
}

/// Removes up to `rows` rows from the bottom of `area` and returns them.
fn take_bottom(area: &mut Rect, rows: u16) -> Rect {
  let rows = rows.min(area.height);
  area.height -= rows;
  Rect::new(area.x, area.bottom(), area.width, rows)
}

fn draw_list(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  labels: Labels,
  regions: &mut Regions,
) {
  let title = tr(labels.clipboard, "history");
  let mut rows = titled_panel(frame, area, theme, title);
  let type_label = tr(labels.settings, "control_center.ssh_keys_type");
  // The kind column has one width for the whole history, so it does not move
  // while the list scrolls, and it leaves most of the row to the content.
  let kind_width = [Kind::Text, Kind::Link, Kind::Image, Kind::Binary]
    .map(|kind| display_width(tr(labels.clipboard, kind.label())))
    .into_iter()
    .chain([display_width(type_label)])
    .max()
    .unwrap_or(0)
    .min(usize::from(rows.width) / 3);
  if rows.height >= TABLE_HEADER_ROWS {
    let row = take_top(&mut rows);
    draw_table_header(frame, row, theme, labels, kind_width);
  }
  if state.results.is_empty() {
    let (key, color) = match state.status {
      Status::Loading => ("loading", theme.muted),
      Status::Failed(error) if state.records.is_empty() => (error, theme.error),
      _ if state.records.is_empty() => ("empty", theme.muted),
      _ => ("no_matches", theme.muted),
    };
    let message = Paragraph::new(tr(labels.clipboard, key))
      .style(Style::new().fg(color))
      .wrap(Wrap { trim: true });
    frame.render_widget(message, rows.inner(Margin::new(1, 0)));
    return;
  }
  let total = state.results.len();
  let visible = usize::from(rows.height);
  let first = first_visible(state.scroll, state.index, visible, total);
  regions.scroll = first;
  regions.list = rows;
  let last = (first + visible).min(total);
  for (index, row) in (first..last).zip(rows.rows()) {
    let record = &state.records[state.results[index]];
    let line = record_line(record, index, state, theme, labels, (kind_width, row.width));
    frame.render_widget(line, row);
    regions.targets.push((row, Target::Row(index)));
  }
}

/// Names of the columns, on bands separated by an unpainted column.
fn draw_table_header(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  labels: Labels,
  kind_width: usize,
) {
  let band = Style::new().fg(theme.foreground).bg(theme.surface).bold();
  let type_label = tr(labels.settings, "control_center.ssh_keys_type");
  let content_label = tr(labels.settings, "control_center.snippets_content");
  let type_cell = format!(
    "{}{} ",
    " ".repeat(MARKER_WIDTH),
    fit_to_width(type_label, kind_width)
  );
  let content_width = usize::from(area.width).saturating_sub(display_width(&type_cell) + 1);
  let content_cell = fit_to_width(&format!(" {content_label}"), content_width);
  let line = Line::from(vec![
    Span::styled(type_cell, band),
    Span::raw(" "),
    Span::styled(content_cell, band),
  ]);
  frame.render_widget(line, area);
}

/// One row of the table. Every other row is shaded; the shade belongs to the
/// entry, so it moves with it when the list scrolls.
fn record_line(
  record: &Record,
  index: usize,
  state: &State,
  theme: &Theme,
  labels: Labels,
  (kind_width, row_width): (usize, u16),
) -> Line<'static> {
  let is_selected = index == state.index;
  let row_style = if is_selected {
    picker::selected(theme)
  } else if index % 2 == 1 {
    Style::new().fg(theme.foreground).bg(theme.surface)
  } else {
    Style::new().fg(theme.foreground)
  };
  let kind_style = if is_selected {
    Style::new()
  } else {
    picker::accent(theme)
  };
  let marker = if is_selected { " › " } else { "   " };
  let kind = fit_to_width(tr(labels.clipboard, record.kind.label()), kind_width);
  let lead_width = MARKER_WIDTH + kind_width + COLUMN_GAP;
  let content_width = usize::from(row_width).saturating_sub(lead_width + 1);
  Line::from(vec![
    Span::raw(marker),
    Span::styled(kind, kind_style),
    Span::raw(" ".repeat(COLUMN_GAP)),
    Span::raw(ellipsize(record.preview(labels.clipboard), content_width)),
  ])
  .style(row_style)
}

fn draw_preview(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  labels: Labels,
  regions: &mut Regions,
) {
  let title = tr(labels.settings, "control_center.preview");
  let mut content = titled_panel(frame, area, theme, title);
  if content.height >= BUTTON_ROWS {
    let rows = if content.height >= FRAMED_BUTTON_ROWS {
      3
    } else {
      1
    };
    let buttons = take_bottom(&mut content, rows).inner(Margin::new(1, 0));
    draw_buttons(frame, buttons, theme, state, labels, regions);
  }
  // Without entries the list shows the status in place of its rows.
  if !state.results.is_empty() {
    draw_status(frame, &mut content, theme, state, labels);
  }
  if let Some(record) = state.selected() {
    draw_record(frame, content, theme, record, labels);
  }
}

/// Shows the status at the bottom of `area`, which loses the rows it takes.
fn draw_status(frame: &mut Frame, area: &mut Rect, theme: &Theme, state: &State, labels: Labels) {
  let (key, color) = match state.status {
    Status::Idle => return,
    Status::Loading => ("loading", theme.muted),
    Status::Failed(error) => (error, theme.error),
  };
  let width = usize::from(area.width.saturating_sub(2));
  let lines = wrap_words(tr(labels.clipboard, key), width);
  let rows = u16::try_from(lines.len()).unwrap_or(u16::MAX);
  let lines: Vec<_> = lines.into_iter().map(Line::from).collect();
  let message = Paragraph::new(lines).style(Style::new().fg(color));
  frame.render_widget(message, take_bottom(area, rows).inner(Margin::new(1, 0)));
}

/// The kind of the entry on a band above its content.
fn draw_record(frame: &mut Frame, mut area: Rect, theme: &Theme, record: &Record, labels: Labels) {
  let surface = Style::new().bg(theme.surface).fg(theme.foreground);
  if area.height >= 2 {
    let kind = tr(labels.clipboard, record.kind.label());
    let heading = Line::styled(format!(" {kind}"), picker::accent(theme));
    let row = take_top(&mut area);
    frame.render_widget(heading.style(picker::accent(theme).bg(theme.surface)), row);
  }
  let panel = area.inner(Margin::new(1, 0));
  frame.render_widget(Block::new().style(surface), panel);
  let paragraph = Paragraph::new(record.preview(labels.clipboard))
    .style(surface)
    .wrap(Wrap { trim: false });
  frame.render_widget(paragraph, panel);
}

fn draw_buttons(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  labels: Labels,
  regions: &mut Regions,
) {
  let texts = [
    format!("↵ {}", tr(labels.clipboard, "copy")),
    tr(labels.clipboard, "clear").to_owned(),
  ];
  let share = area.width.saturating_sub(BUTTON_GAP) / 2;
  // Equal buttons fill the row unless one of the labels needs more room.
  let widths = if texts
    .iter()
    .all(|text| display_width(text) + 2 <= usize::from(share))
  {
    vec![area.width.saturating_sub(BUTTON_GAP + share), share]
  } else {
    button_widths(&texts, area.width)
  };
  let buttons = [
    (
      Target::Copy,
      Focus::Copy,
      state.can_copy(),
      theme.foreground,
    ),
    (
      Target::Clear,
      Focus::Clear,
      state.can_clear(),
      theme.warning,
    ),
  ];
  let mut left = area.x;
  for (((target, focus, is_enabled, color), text), width) in
    buttons.into_iter().zip(&texts).zip(widths)
  {
    let button = Rect::new(left, area.y, width, area.height).intersection(area);
    let look = ButtonLook {
      is_filled: is_enabled && target == Target::Copy,
      is_focused: is_enabled && state.focus == focus,
      label_color: Some(if is_enabled { color } else { theme.muted }),
      is_emphasized: true,
    };
    draw_button(frame, button, theme, text, look);
    if is_enabled {
      regions.targets.push((button, target));
    }
    left = left.saturating_add(width + BUTTON_GAP);
  }
}

fn key_hints(state: &State, labels: Labels) -> Vec<(&'static str, &'static str)> {
  let navigate = ("↑↓", tr(labels.clipboard, "navigate"));
  if state.confirmation.is_some() {
    return vec![
      navigate,
      ("Enter", tr(labels.settings, "control_center.hint.select")),
      ("Esc", tr(labels.clipboard, "cancel")),
    ];
  }
  // Enter runs the focused button; from the list it copies.
  let enter_label = if state.focus == Focus::Clear {
    tr(labels.clipboard, "clear")
  } else {
    tr(labels.clipboard, "copy")
  };
  vec![
    navigate,
    ("Tab", tr(labels.launcher, "universal.buttons")),
    ("Enter", enter_label),
    ("Ctrl+D", tr(labels.clipboard, "clear")),
    ("Esc", tr(labels.clipboard, "close")),
  ]
}

/// Draws the "clear history" confirmation over `area`, with visible
/// `Clear history` and `Cancel` choices.
fn draw_clear_confirmation(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  labels: Labels,
  confirmation: &ConfirmState,
) {
  let clear = tr(labels.clipboard, "clear");
  draw_confirm(
    frame,
    area,
    theme,
    ConfirmDialog {
      title: clear,
      message: tr(labels.clipboard, "confirm_clear"),
      confirm: clear,
      cancel: tr(labels.clipboard, "cancel"),
      danger: true,
      deadline: None,
    },
    confirmation,
  );
}

#[cfg(test)]
mod tests;
