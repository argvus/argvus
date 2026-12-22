//! Layout and drawing of the Snippets picker.
use super::{Action, Focus, Snippet, State};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  chrome, filter_search, icons, picker,
  text::{display_width, ellipsize, wrap_words},
};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Position, Rect},
  style::Style,
  text::{Line, Span},
  widgets::{Block, BorderType, Borders, Paragraph, Wrap},
};

/// Smallest terminal, in columns and rows, that shows the picker.
const MIN_FRAME: (u16, u16) = (28, 12);
/// Rows from which the content keeps a margin above and below it.
const MARGIN_ROWS: u16 = 19;
/// Content rows from which the sections are separated by empty rows.
const SPACED_ROWS: u16 = 22;
/// Content rows from which the search field gets a caption and a frame.
const FRAMED_SEARCH_ROWS: u16 = 16;
/// Body width from which the preview sits beside the list.
const SIDE_BY_SIDE_WIDTH: u16 = 76;
/// Panel height from which the title gets a row of its own.
const TITLED_ROWS: u16 = 9;
/// Preview rows from which the buttons get a frame.
const FRAMED_BUTTON_ROWS: u16 = 8;
/// Preview rows from which the buttons fit below the content.
const BUTTON_ROWS: u16 = 3;
/// Rows below the preview heading from which the content gets a frame.
const FRAMED_CONTENT_ROWS: u16 = 4;
/// List rows from which the last one shows the number of snippets.
const COUNTED_ROWS: u16 = 4;
const BUTTON_GAP: u16 = 2;
/// Columns around a label: the frame and the marks of the focused button.
const BUTTON_PADDING: usize = 6;

/// What reacts to a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
  Row(usize),
  Button(Action),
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
  pub launcher: Lang,
  pub clipboard: Lang,
  pub emoji: Lang,
  pub settings: Lang,
}

impl Labels {
  pub(super) fn new(locale: &str) -> Self {
    Self {
      launcher: Lang::for_domain(locale, "launcher"),
      clipboard: Lang::for_domain(locale, "clipboard"),
      emoji: Lang::for_domain(locale, "emoji"),
      settings: Lang::for_domain(locale, "control-center"),
    }
  }

  fn action(self, action: Action) -> &'static str {
    match action {
      Action::Insert => tr(self.emoji, "insert"),
      Action::Copy => tr(self.clipboard, "copy"),
    }
  }

  fn error(self, key: &'static str) -> &'static str {
    match key {
      "error.copy" => tr(self.clipboard, key),
      "insert_error" => tr(self.emoji, key),
      _ => tr(self.launcher, key),
    }
  }

  fn count(self, count: usize) -> String {
    let key = if count == 1 {
      "snippets.count_one"
    } else {
      "snippets.count_other"
    };
    tr(self.launcher, key).replace("{count}", &count.to_string())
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
  let search_rows = if area.height >= FRAMED_SEARCH_ROWS {
    4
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
    Layout::horizontal([Constraint::Fill(4), Constraint::Fill(5)])
      .spacing(1)
      .areas(body)
  } else {
    // The list keeps its frame and at least one row.
    let list_rows = (body.height * 2 / 5).max(3);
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
  regions
}

/// Frame in the accent color whose corners follow the desktop rounding.
fn outline(theme: &Theme) -> Block<'static> {
  let corners = if theme.rounded_corners {
    BorderType::Rounded
  } else {
    BorderType::Plain
  };
  Block::bordered()
    .border_type(corners)
    .border_style(Style::new().fg(theme.accent))
}

fn separator(theme: &Theme) -> Block<'static> {
  Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(theme.accent))
}

/// Draws a framed panel and returns its interior. The title sits above a line
/// joined to the frame; short panels show it on the frame itself.
fn titled_panel(frame: &mut Frame, area: Rect, theme: &Theme, title: &str) -> Rect {
  let block = outline(theme);
  let title = Line::styled(
    format!(" {title} "),
    Style::new().fg(theme.foreground).bold(),
  );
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

fn draw_header(frame: &mut Frame, area: Rect, theme: &Theme, labels: Labels) {
  let title = tr(labels.launcher, "picker.snippets");
  chrome::draw_live_header(frame, area, theme, title, None);
  let line = Rect::new(area.x, area.bottom() - 1, area.width, 1);
  frame.render_widget(separator(theme), line);
}

/// Search field. Where there is room, its hint is a caption above the frame;
/// otherwise the hint is the placeholder inside the field.
fn draw_search(frame: &mut Frame, area: Rect, theme: &Theme, state: &State, labels: Labels) {
  let hint = tr(labels.launcher, "snippets.search");
  let muted = Style::new().fg(theme.muted);
  let captioned = area.height >= 4;
  let field = if captioned {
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
  let text = if state.query.is_empty() && !captioned {
    Span::styled(hint, muted)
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
  let hidden = line.width().saturating_sub(usize::from(field.width));
  let hidden = u16::try_from(hidden).unwrap_or(u16::MAX);
  frame.render_widget(Paragraph::new(line).scroll((0, hidden)), field);
}

fn draw_list(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  labels: Labels,
  regions: &mut Regions,
) {
  let title = tr(labels.launcher, "picker.snippets");
  let mut rows = titled_panel(frame, area, theme, title).inner(Margin::new(1, 0));
  if state.results.is_empty() {
    let message = if state.snippets.is_empty() {
      tr(labels.settings, "control_center.snippets_empty")
    } else {
      tr(labels.clipboard, "no_matches")
    };
    let message = Paragraph::new(message)
      .style(Style::new().fg(theme.muted))
      .wrap(Wrap { trim: true });
    frame.render_widget(message, rows);
    return;
  }
  if rows.height >= COUNTED_ROWS {
    rows.height -= 1;
    let counter = Line::styled(
      labels.count(state.results.len()),
      Style::new().fg(theme.muted),
    );
    let counter_area = Rect::new(rows.x, rows.bottom(), rows.width, 1);
    frame.render_widget(counter.right_aligned(), counter_area);
  }
  let visible = usize::from(rows.height);
  let first = first_visible(state.scroll, state.index, visible, state.results.len());
  regions.scroll = first;
  regions.list = rows;
  let last = (first + visible).min(state.results.len());
  for (index, row) in (first..last).zip(rows.rows()) {
    let is_selected = index == state.index;
    let style = if is_selected {
      picker::selected(theme)
    } else {
      Style::new().fg(theme.foreground)
    };
    let marker = if is_selected { "›" } else { " " };
    let lead = format!(" {marker} {}  ", icons::DOCUMENT);
    let room = usize::from(row.width).saturating_sub(display_width(&lead) + 1);
    let name = ellipsize(&state.snippets[state.results[index]].name, room);
    frame.render_widget(Paragraph::new(format!("{lead}{name}")).style(style), row);
    regions.targets.push((row, Target::Row(index)));
  }
}

/// Moves the previous scroll position only as far as the selection requires,
/// without leaving empty rows below the last result.
fn first_visible(previous: usize, selected: usize, visible: usize, total: usize) -> usize {
  previous
    .clamp((selected + 1).saturating_sub(visible), selected)
    .min(total.saturating_sub(visible))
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
  let mut content = titled_panel(frame, area, theme, title).inner(Margin::new(1, 0));
  let snippet = state.selected();
  if snippet.is_some() && content.height >= BUTTON_ROWS {
    let rows = if content.height >= FRAMED_BUTTON_ROWS {
      3
    } else {
      1
    };
    let buttons = take_bottom(&mut content, rows);
    draw_buttons(frame, buttons, theme, state, labels, regions);
  }
  if let Some(status) = state.status {
    let lines = wrap_words(labels.error(status), usize::from(content.width));
    let rows = u16::try_from(lines.len()).unwrap_or(u16::MAX);
    let lines: Vec<_> = lines.into_iter().map(Line::from).collect();
    let message = Paragraph::new(lines).style(Style::new().fg(theme.error));
    frame.render_widget(message, take_bottom(&mut content, rows));
  }
  if let Some(snippet) = snippet {
    draw_snippet(frame, content, theme, snippet);
  }
}

/// Removes up to `rows` rows from the bottom of `area` and returns them.
fn take_bottom(area: &mut Rect, rows: u16) -> Rect {
  let rows = rows.min(area.height);
  area.height -= rows;
  Rect::new(area.x, area.bottom(), area.width, rows)
}

/// The name of the snippet above its content, which is cut at the last row.
fn draw_snippet(frame: &mut Frame, area: Rect, theme: &Theme, snippet: &Snippet) {
  let [heading, line, content] = Layout::vertical([
    Constraint::Length(1),
    Constraint::Length(u16::from(area.height > FRAMED_CONTENT_ROWS)),
    Constraint::Fill(1),
  ])
  .areas(area);
  let name = ellipsize(&snippet.name, usize::from(heading.width));
  frame.render_widget(Line::styled(name, picker::accent(theme)), heading);
  frame.render_widget(separator(theme), line);

  let surface = Style::new().bg(theme.surface).fg(theme.foreground);
  let interior = if content.height >= FRAMED_CONTENT_ROWS {
    let block = outline(theme);
    let interior = block.inner(content);
    frame.render_widget(block, content);
    interior
  } else {
    content
  };
  frame.render_widget(Block::new().style(surface), interior);
  let text = interior.inner(Margin::new(1, 0));
  let lines: Vec<_> = snippet
    .content
    .lines()
    // Terminal cells cannot hold a tab.
    .take(usize::from(text.height))
    .map(|line| Line::from(line.replace('\t', "    ")))
    .collect();
  let paragraph = Paragraph::new(lines)
    .style(surface)
    .wrap(Wrap { trim: false });
  frame.render_widget(paragraph, text);
}

/// Widths of the buttons: roomy ones when they fit in `room` columns, then
/// tight ones, and equal shares when a label has to be cut.
fn button_widths(labels: &[String], room: u16) -> Vec<u16> {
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

fn draw_buttons(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  labels: Labels,
  regions: &mut Regions,
) {
  let actions = state.actions();
  let texts: Vec<_> = actions
    .iter()
    .map(|action| {
      let label = labels.action(*action);
      match action {
        Action::Insert => format!("↵ {label}"),
        // Kitty lets the wide glyph overflow into the first space.
        Action::Copy => format!("{}  {label}", icons::COPY),
      }
    })
    .collect();
  let widths = button_widths(&texts, area.width);
  let mut left = area.x;
  for ((action, text), width) in actions.iter().zip(&texts).zip(widths) {
    let button = Rect::new(left, area.y, width, area.height).intersection(area);
    let is_focused = state.focus == Focus::Button(*action);
    let is_filled = state.enter_action() == *action;
    draw_button(frame, button, theme, text, (is_filled, is_focused));
    regions.targets.push((button, Target::Button(*action)));
    left = left.saturating_add(width + BUTTON_GAP);
  }
}

/// The button that Enter runs is filled; marks show that it has the focus.
fn draw_button(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  label: &str,
  (is_filled, is_focused): (bool, bool),
) {
  let is_framed = area.height >= 3;
  let style = if is_filled {
    picker::selected(theme)
  } else if is_framed {
    Style::new().fg(theme.foreground)
  } else {
    Style::new().fg(theme.foreground).bg(theme.surface)
  };
  let mut row = Rect::new(area.x, area.y + area.height / 2, area.width, 1);
  if is_framed && is_filled {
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
  let label = if is_focused && display_width(&marked) <= room {
    marked
  } else {
    ellipsize(label, room)
  };
  frame.render_widget(Paragraph::new(label).centered().style(style), row);
}

type KeyHint = (&'static str, &'static str);

fn key_hints(state: &State, labels: Labels) -> Vec<KeyHint> {
  let mut hints = vec![
    ("↑↓", tr(labels.clipboard, "navigate")),
    ("Tab", tr(labels.launcher, "universal.buttons")),
    ("Enter", labels.action(state.enter_action())),
  ];
  if state.actions().contains(&Action::Insert) {
    hints.push(("Ctrl+C", labels.action(Action::Copy)));
  }
  hints.push(("Esc", tr(labels.clipboard, "close")));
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
