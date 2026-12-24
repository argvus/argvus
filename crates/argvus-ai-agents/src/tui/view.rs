//! Layout and drawing of the AI agents selector.
use super::{Mode, State, Status};
use argvus_i18n::{I18n, Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  framed_picker::{
    ButtonLook, draw_button, draw_footer, draw_header, draw_search, first_visible, hints_width,
    separator, titled_panel,
  },
  picker,
  text::{display_width, ellipsize, wrap_words},
};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Position, Rect},
  style::Style,
  text::Line,
  widgets::{Block, Paragraph, Wrap},
};

/// Smallest terminal, in columns and rows, that shows the selector.
const MIN_FRAME: (u16, u16) = (28, 12);
/// Rows from which the content keeps a margin above and below it.
const MARGIN_ROWS: u16 = 19;
/// Content rows from which the sections are separated by empty rows. Below it
/// those rows would push some of the ten agents out of the list.
const SPACED_ROWS: u16 = 28;
/// Content rows from which the search field gets a caption and a frame.
const FRAMED_SEARCH_ROWS: u16 = 16;
/// Body width from which the details sit beside the list.
const SIDE_BY_SIDE_WIDTH: u16 = 76;
/// List rows from which the last one shows the number of agents.
const COUNTED_ROWS: u16 = 4;
/// List rows from which a line separates that number from the agents.
const SEPARATED_COUNT_ROWS: u16 = 9;
/// Details rows from which one button fits below the content.
const BUTTON_ROWS: u16 = 3;
/// Details rows from which the buttons get a frame. Two framed buttons have to
/// fit, so the main button keeps its height when the confirmation opens.
const FRAMED_BUTTON_ROWS: u16 = 9;

/// What reacts to a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
  Row(usize),
  /// The main button: launches, asks to uninstall or confirms it.
  Run,
  Cancel,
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

  #[cfg(test)]
  pub(super) fn area_of(&self, target: Target) -> Option<Rect> {
    let found = self.targets.iter().find(|(_, other)| *other == target);
    found.map(|(area, _)| *area)
  }
}

/// Translated texts of the selector.
pub(super) struct Labels<'a> {
  ai: &'a I18n,
  title: String,
  list_title: String,
  search: String,
  run: String,
  cancel: String,
  error: String,
  /// Shown when there is no agent to choose.
  empty: String,
  no_matches: String,
  details: &'static str,
  loading: &'static str,
  navigate: &'static str,
  close: &'static str,
  too_small: &'static str,
}

impl<'a> Labels<'a> {
  pub(super) fn new(ai: &'a I18n, mode: Mode) -> Self {
    let clipboard = Lang::for_domain(ai.locale(), "clipboard");
    let settings = Lang::for_domain(ai.locale(), "control-center");
    let list_title = ai.tr("title");
    let (title, run, empty) = match mode {
      Mode::Launch => (
        list_title.clone(),
        tr(settings, "control_center.hint.run").to_owned(),
        ai.tr("empty"),
      ),
      Mode::Uninstall => (
        ai.tr("uninstall_title"),
        ai.tr("confirm_uninstall"),
        ai.tr("no_managed_agents"),
      ),
    };
    Self {
      ai,
      title,
      list_title,
      search: ai.tr("selector.search"),
      run,
      cancel: ai.tr("cancel"),
      error: ai.tr("menu_error"),
      empty,
      no_matches: ai.tr("selector.no_matches"),
      details: tr(settings, "control_center.details"),
      loading: tr(clipboard, "loading"),
      navigate: tr(clipboard, "navigate"),
      close: tr(clipboard, "close"),
      too_small: tr(settings, "control_center.terminal_window_is_too_small"),
    }
  }

  /// Number of agents listed. The `ai` catalog belongs to the `argvus-ai`
  /// package, whose older versions only have the generic count.
  fn count(&self, count: usize) -> String {
    const KEY: &str = "selector.agents";
    let text = self
      .ai
      .tr_plural(KEY, i64::try_from(count).unwrap_or(i64::MAX));
    if text.starts_with(KEY) {
      return self
        .ai
        .tr_args("selector.count", [("count", count.to_string())]);
    }
    text
  }
}

struct Sections {
  header: Rect,
  search: Rect,
  list: Rect,
  details: Rect,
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
  let [list, details] = if body.width >= SIDE_BY_SIDE_WIDTH {
    Layout::horizontal([Constraint::Fill(7), Constraint::Fill(5)])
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
    details,
    footer,
  }
}

pub(super) fn draw(frame: &mut Frame, theme: &Theme, state: &State, labels: &Labels) -> Regions {
  let mut regions = Regions {
    scroll: state.scroll,
    ..Regions::default()
  };
  let area = frame.area();
  let base = Style::new().bg(theme.background).fg(theme.foreground);
  if area.width < MIN_FRAME.0 || area.height < MIN_FRAME.1 {
    let message = Paragraph::new(labels.too_small)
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
  draw_header(frame, sections.header, theme, &labels.title);
  draw_search(frame, sections.search, theme, &labels.search, &state.query);
  draw_list(frame, sections.list, theme, state, labels, &mut regions);
  draw_details(frame, sections.details, theme, state, labels, &mut regions);
  draw_footer(frame, sections.footer, theme, &hints);
  regions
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
  labels: &Labels,
  regions: &mut Regions,
) {
  let title_style = picker::accent(theme);
  let mut rows = titled_panel(frame, area, theme, &labels.list_title, title_style);
  let total = state.results.len();
  if rows.height >= COUNTED_ROWS {
    let has_separator = rows.height >= SEPARATED_COUNT_ROWS;
    let counter = Line::styled(labels.count(total), Style::new().fg(theme.muted));
    let counter_area = take_bottom(&mut rows, 1).inner(Margin::new(1, 0));
    frame.render_widget(counter, counter_area);
    if has_separator {
      let line = take_bottom(&mut rows, 1).inner(Margin::new(1, 0));
      frame.render_widget(separator(theme), line);
    }
  }
  if total == 0 {
    let message = if state.agents.is_empty() {
      &labels.empty
    } else {
      &labels.no_matches
    };
    let message = Paragraph::new(message.as_str())
      .style(Style::new().fg(theme.muted))
      .wrap(Wrap { trim: true });
    frame.render_widget(message, rows.inner(Margin::new(1, 0)));
    return;
  }
  let visible = usize::from(rows.height);
  let first = first_visible(state.scroll, state.index, visible, total);
  regions.scroll = first;
  regions.list = rows;
  let last = (first + visible).min(total);
  for (index, row) in (first..last).zip(rows.rows()) {
    let agent = &state.agents[state.results[index]];
    let is_selected = index == state.index;
    // The shade belongs to the entry, so it moves with it when the list scrolls.
    let style = if is_selected {
      picker::selected(theme)
    } else if index % 2 == 0 {
      Style::new().fg(theme.foreground).bg(theme.surface)
    } else {
      Style::new().fg(theme.foreground)
    };
    let marker = if is_selected { "›" } else { " " };
    // Kitty lets a wide glyph overflow into the first space.
    let lead = format!(" {marker} {}  ", agent.glyph);
    let room = usize::from(row.width).saturating_sub(display_width(&lead) + 1);
    let name = ellipsize(agent.name, room);
    frame.render_widget(Paragraph::new(format!("{lead}{name}")).style(style), row);
    regions.targets.push((row, Target::Row(index)));
  }
}

fn draw_details(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  labels: &Labels,
  regions: &mut Regions,
) {
  let title_style = picker::accent(theme);
  let panel = titled_panel(frame, area, theme, labels.details, title_style);
  let mut content = panel.inner(Margin::new(1, 0));
  // Without agents the list shows the message in place of its rows.
  let Some(agent) = state.selected() else {
    return;
  };
  draw_buttons(frame, &mut content, theme, state, labels, regions);
  let accent = picker::accent(theme);
  let width = usize::from(content.width);
  let mut lines = Vec::new();
  match state.status {
    Status::Failed => lines.extend(wrapped(&labels.error, width, Style::new().fg(theme.error))),
    Status::Running => lines.push(Line::styled(labels.loading, Style::new().fg(theme.muted))),
    Status::Confirming => lines.extend(wrapped(&labels.run, width, accent)),
    Status::Idle => {}
  }
  lines.push(Line::styled(ellipsize(agent.name, width), accent));
  if state.status != Status::Confirming {
    lines.extend(wrapped(&agent.description, width, Style::new()));
  }
  frame.render_widget(Paragraph::new(lines), content);
}

fn wrapped(text: &str, width: usize, style: Style) -> impl Iterator<Item = Line<'static>> {
  wrap_words(text, width)
    .into_iter()
    .map(move |line| Line::styled(line, style))
}

/// Draws the buttons at the bottom of `area`, which loses the rows they take.
/// The confirmation puts Cancel where the main button was, so a double click
/// on that button never uninstalls an agent.
fn draw_buttons(
  frame: &mut Frame,
  area: &mut Rect,
  theme: &Theme,
  state: &State,
  labels: &Labels,
  regions: &mut Regions,
) {
  let run = (Target::Run, labels.run.as_str());
  let cancel = (Target::Cancel, labels.cancel.as_str());
  let buttons = if state.status == Status::Confirming {
    vec![cancel, run]
  } else {
    vec![run]
  };
  if area.height < BUTTON_ROWS {
    return;
  }
  let rows = if area.height >= FRAMED_BUTTON_ROWS {
    3
  } else {
    1
  };
  let is_enabled = state.status != Status::Running;
  for (target, label) in buttons {
    let button = take_bottom(area, rows);
    let look = ButtonLook {
      is_filled: is_enabled && target == Target::Run,
      label_color: (!is_enabled).then_some(theme.muted),
      ..ButtonLook::default()
    };
    draw_button(frame, button, theme, label, look);
    if is_enabled {
      regions.targets.push((button, target));
    }
  }
}

fn key_hints<'a>(state: &State, labels: &'a Labels) -> Vec<(&'static str, &'a str)> {
  if state.status == Status::Confirming {
    return vec![
      ("Enter", labels.run.as_str()),
      ("Esc", labels.cancel.as_str()),
    ];
  }
  vec![
    ("↑↓", labels.navigate),
    ("Enter", labels.run.as_str()),
    ("Esc", labels.close),
  ]
}

#[cfg(test)]
mod tests;
