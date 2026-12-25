//! Layout and drawing of the terminal gallery.
use super::{Action, Card, Focus, Page, State, thumbnails, thumbnails::Thumbnails};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  announcements, chrome, filter_search, picker,
  text::{display_width, ellipsize},
};
use ratatui::{
  Frame,
  layout::{Alignment, Constraint, Layout, Margin, Position, Rect},
  style::{Color, Style, Stylize},
  text::{Line, Span},
  widgets::{Block, BorderType, Borders, Paragraph, Wrap},
};

/// Smallest terminal, in columns and rows, that shows the gallery.
const MIN_FRAME: (u16, u16) = (32, 16);
/// Rows from which the sections are separated by empty rows.
const SPACED_ROWS: u16 = 28;
const MAX_COLUMNS: u16 = 3;
/// Narrowest card before the grid drops a column.
const MIN_CARD_WIDTH: u16 = 26;
/// Shortest card: the frame, two rows of image and the label.
const MIN_CARD_HEIGHT: u16 = 5;
/// Empty columns between cards.
const CARD_GAP: u16 = 1;

/// What reacts to a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
  Search,
  /// Position of a card in the results.
  Card(usize),
}

/// Where the last frame drew what the keys and the pointer act on.
#[derive(Default)]
pub(super) struct Regions {
  targets: Vec<(Rect, Target)>,
  /// Columns and whole rows of cards on the screen.
  pub columns: usize,
  pub rows: usize,
  /// First row of cards shown.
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

/// Catalogs the gallery takes its texts from.
#[derive(Clone, Copy)]
pub(super) struct Labels {
  pub appearance: Lang,
  pub hints: Lang,
  pub settings: Lang,
}

/// How the cards divide the grid area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Grid {
  columns: u16,
  rows: u16,
  card_height: u16,
}

impl Grid {
  /// Picks the number of rows whose images come closest to 16:9, then shares
  /// the height among them. `cell` is the size of a terminal cell in pixels.
  fn fit(area: Rect, cell: (u16, u16)) -> Self {
    let columns = ((area.width + CARD_GAP) / (MIN_CARD_WIDTH + CARD_GAP)).clamp(1, MAX_COLUMNS);
    let card_width = (area.width - CARD_GAP * (columns - 1)) / columns;
    let image_width = u32::from(card_width.saturating_sub(2)) * u32::from(cell.0);
    let image_height = image_width * 9 / 16 / u32::from(cell.1);
    let ideal = u16::try_from(image_height)
      .unwrap_or(u16::MAX)
      .saturating_add(3)
      .max(MIN_CARD_HEIGHT);
    let rows = (area.height.saturating_add(ideal / 2) / ideal).max(1);
    Self {
      columns,
      rows,
      // A single row in a tall terminal keeps the shape of the images.
      card_height: (area.height / rows).min(ideal.saturating_add(ideal / 3)),
    }
  }
}

/// Moves `scroll` as little as possible to show `row` among `rows` rows.
fn scroll_to(row: usize, scroll: usize, rows: usize, total_rows: usize) -> usize {
  let scroll = scroll.min(total_rows.saturating_sub(rows));
  if row < scroll {
    row
  } else {
    scroll.max((row + 1).saturating_sub(rows))
  }
}

pub(super) fn draw(
  frame: &mut Frame,
  theme: &Theme,
  state: &State,
  thumbnails: &mut Thumbnails,
  labels: Labels,
) -> Regions {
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
    return Regions {
      scroll: state.page().scroll,
      ..Regions::default()
    };
  }
  // Kitty supplies the themed default background; keep it translucent.
  let background = if theme.high_contrast {
    base
  } else {
    Style::new().fg(theme.foreground)
  };
  frame.render_widget(Block::new().style(background), area);

  announcements::begin();
  let gap = u16::from(area.height >= SPACED_ROWS);
  let [header, search, _, status, body, _, footer] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(4),
    Constraint::Length(gap),
    Constraint::Length(u16::from(!state.status.is_empty())),
    Constraint::Min(MIN_CARD_HEIGHT),
    Constraint::Length(gap),
    Constraint::Length(2),
  ])
  .areas(area.inner(Margin::new(1, gap)));

  draw_header(frame, header, theme, state.page(), labels.appearance);
  if !state.status.is_empty() {
    let message = tr(labels.appearance, state.status);
    announcements::add(message);
    frame.render_widget(
      Paragraph::new(message).style(Style::new().fg(theme.error)),
      status,
    );
  }
  let mut regions = draw_grid(frame, body, theme, state, thumbnails, labels.appearance);
  draw_search(frame, search, theme, state, labels.appearance);
  regions.targets.push((search, Target::Search));
  draw_footer(frame, footer, theme, state, labels);
  announcements::finish();
  regions
}

fn draw_header(frame: &mut Frame, area: Rect, theme: &Theme, page: &Page, lang: Lang) {
  let title = tr(lang, "wallpapers.title");
  let title = page
    .theme
    .as_ref()
    .map_or_else(|| title.to_owned(), |name| format!("{title} › {name}"));
  announcements::add(&title);
  chrome::draw_live_header(frame, area, theme, &title, None);
  let line = Rect::new(area.x, area.bottom() - 1, area.width, 1);
  frame.render_widget(separator(theme), line);
}

fn separator(theme: &Theme) -> Block<'static> {
  Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(theme.accent))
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

fn text_alignment(state: &State) -> Alignment {
  if state.right_to_left {
    Alignment::Right
  } else {
    Alignment::Left
  }
}

/// Search field below its label.
fn draw_search(frame: &mut Frame, area: Rect, theme: &Theme, state: &State, lang: Lang) {
  let [label, field] = Layout::vertical([Constraint::Length(1), Constraint::Length(3)]).areas(area);
  let focused = state.focus == Focus::Search;
  let text = format!("{}…", tr(lang, "wallpapers.search"));
  frame.render_widget(
    Paragraph::new(text)
      .style(Style::new().fg(theme.muted))
      .alignment(text_alignment(state)),
    label,
  );
  let border = if focused { theme.accent } else { theme.border };
  let block = outline(theme, border);
  let inner = block.inner(field);
  frame.render_widget(block, field);
  let query = &state.page().query;
  let mut line = Line::from(vec![
    Span::raw(" "),
    Span::styled(query.as_str(), Style::new().fg(theme.foreground).bold()),
  ]);
  if focused {
    announcements::add(&format!("{} {query}", tr(lang, "wallpapers.search")));
    line.push_span(Span::styled(filter_search::cursor(), picker::accent(theme)));
  }
  // The end of a long query stays visible, because that is where text is typed.
  let hidden = line.width().saturating_sub(usize::from(inner.width));
  let hidden = u16::try_from(hidden).unwrap_or(u16::MAX);
  frame.render_widget(Paragraph::new(line).scroll((0, hidden)), inner);
}

fn draw_grid(
  frame: &mut Frame,
  mut area: Rect,
  theme: &Theme,
  state: &State,
  thumbnails: &mut Thumbnails,
  lang: Lang,
) -> Regions {
  let page = state.page();
  if page.is_empty() {
    let message = tr(lang, "wallpapers.empty");
    announcements::add(message);
    frame.render_widget(
      Paragraph::new(message)
        .style(Style::new().fg(theme.muted))
        .alignment(text_alignment(state)),
      Rect { height: 1, ..area },
    );
    area.y += 1;
    area.height -= 1;
  }
  let grid = Grid::fit(area, thumbnails::cell_size());
  let columns = usize::from(grid.columns);
  let rows = usize::from(grid.rows);
  let total_rows = page.results.len().div_ceil(columns);
  let scroll = scroll_to(page.index / columns, page.scroll, rows, total_rows);
  let mut regions = Regions {
    targets: Vec::new(),
    columns,
    rows,
    scroll,
  };

  // The next screen is read too, so that scrolling finds its images ready.
  let first = scroll * columns;
  let wanted = page.results.iter().skip(first).take(2 * rows * columns);
  thumbnails.request(wanted.filter_map(|&card| page.cards[card].image.as_deref()));

  let column_areas = Layout::horizontal(vec![Constraint::Fill(1); columns])
    .spacing(CARD_GAP)
    .split(area);
  let visible = page.results.iter().enumerate().skip(first);
  for (index, &card) in visible.take(rows * columns) {
    let slot = index - first;
    let column = if state.right_to_left {
      columns - 1 - slot % columns
    } else {
      slot % columns
    };
    let row = u16::try_from(slot / columns).unwrap_or(u16::MAX);
    let card_area = Rect {
      y: area.y + row * grid.card_height,
      height: grid.card_height,
      ..column_areas[column]
    }
    .intersection(area);
    draw_card(
      frame,
      card_area,
      theme,
      &page.cards[card],
      index == page.index,
      state.right_to_left,
      thumbnails,
      lang,
    );
    regions.targets.push((card_area, Target::Card(index)));
  }
  regions
}

#[expect(
  clippy::too_many_arguments,
  reason = "a card needs its place, its state and the shared drawing context"
)]
fn draw_card(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  card: &Card,
  selected: bool,
  right_to_left: bool,
  thumbnails: &mut Thumbnails,
  lang: Lang,
) {
  let block = if selected {
    Block::bordered()
      .border_type(BorderType::Thick)
      .border_style(Style::new().fg(theme.accent))
  } else {
    outline(theme, theme.accent_alpha)
  };
  let inner = block.inner(area);
  frame.render_widget(block, area);
  if selected {
    announcements::add(&card.label);
  }
  if inner.is_empty() {
    return;
  }
  if card.action == Action::ChooseFile {
    let label = ellipsize(&card.label, usize::from(inner.width));
    let middle = Rect::new(inner.x, inner.y + inner.height / 2, inner.width, 1);
    frame.render_widget(Line::raw(label).bold().centered(), middle);
    return;
  }
  let [picture, caption] =
    Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);
  if let Some(path) = &card.image {
    thumbnails.draw(path, picture, frame.buffer_mut());
  }
  draw_caption(frame, caption, theme, card, selected, right_to_left, lang);
}

/// Name of the card, with the mark of the active wallpaper on the other side.
fn draw_caption(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  card: &Card,
  selected: bool,
  right_to_left: bool,
  lang: Lang,
) {
  let mark = if card.active {
    let mark = format!("● {}", tr(lang, "selector.active"));
    if selected {
      announcements::add(tr(lang, "selector.active"));
    }
    mark
  } else {
    String::new()
  };
  // On light themes the accent tint would hide the green mark.
  let background = if selected && !theme.is_light {
    theme.accent_alpha
  } else {
    theme.surface
  };
  frame.render_widget(Block::new().style(Style::new().bg(background)), area);
  let area = area.inner(Margin::new(1, 0));
  let mark_width = u16::try_from(display_width(&mark)).unwrap_or(u16::MAX);
  let (name_area, mark_area) = if right_to_left {
    let [mark, name] =
      Layout::horizontal([Constraint::Length(mark_width), Constraint::Fill(1)]).areas(area);
    (name, mark)
  } else {
    let [name, mark] =
      Layout::horizontal([Constraint::Fill(1), Constraint::Length(mark_width)]).areas(area);
    (name, mark)
  };
  let room = usize::from(name_area.width).saturating_sub(usize::from(card.active));
  let name = Line::styled(
    ellipsize(&card.label, room),
    Style::new().fg(theme.foreground),
  );
  let name = if right_to_left {
    name.right_aligned()
  } else {
    name
  };
  frame.render_widget(name, name_area);
  frame.render_widget(
    Line::styled(mark, Style::new().fg(theme.success).bold()),
    mark_area,
  );
}

fn draw_footer(frame: &mut Frame, area: Rect, theme: &Theme, state: &State, labels: Labels) {
  let [line, hints] = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
  frame.render_widget(separator(theme), line);
  let escape = if state.collection.is_some() {
    "wallpapers.back"
  } else {
    "selector.close"
  };
  picker::footer(
    frame,
    hints.inner(Margin::new(1, 0)),
    theme,
    &[
      ("← ↑ ↓ →", tr(labels.hints, "navigate")),
      ("/", tr(labels.hints, "search_hint")),
      ("Enter", tr(labels.appearance, "accent.select")),
      ("Esc", tr(labels.appearance, escape)),
    ],
  );
}

#[cfg(test)]
mod tests;
