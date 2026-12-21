//! Layout and drawing of the Launcher panel.
mod details;
mod list;

use super::{Focus, State, frame::PixelFrame};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{chrome, icons, picker, text::display_width};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Position, Rect},
  style::{Color, Style},
  text::{Line, Span},
  widgets::{Block, BorderType, Borders, Paragraph, Wrap},
};

/// Size of the Launcher panel in cells: 27 rows show eight results.
const PANEL_WIDTH: u16 = 115;
const PANEL_HEIGHT: u16 = 27;
/// Smallest frame that still gets a floating panel; below it the panel fills
/// the frame, like any other picker.
const MIN_FRAME: (u16, u16) = (28, 12);
/// Interior height from which the sections are separated by empty rows.
const SPACED_ROWS: u16 = 23;
/// Interior height from which the search field and the key hints get lines.
const FRAMED_ROWS: u16 = 16;
/// Body width from which the details sit beside the results.
const SIDE_BY_SIDE_WIDTH: u16 = 76;
const TAB_GAP: u16 = 2;

/// What a position of the frame stands for when it is clicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
  /// Outside the panel.
  Backdrop,
  /// Inside the panel, on nothing that reacts.
  Panel,
  Category(&'static str),
  Row(usize),
  RowFavorite(usize),
  Open,
  Favorite,
}

/// Where the last frame drew what the pointer can reach.
#[derive(Default)]
pub(super) struct Regions {
  panel: Rect,
  targets: Vec<(Rect, Target)>,
  /// Frames whose border cells are empty, to be drawn in pixels.
  pub pixel_frames: Vec<PixelFrame>,
  /// First entry shown by the list.
  pub scroll: usize,
}

impl Regions {
  /// Whether the frame had room and an entry for the Open and Favorite buttons.
  pub(super) fn has_buttons(&self) -> bool {
    self
      .targets
      .iter()
      .any(|(_, target)| *target == Target::Open)
  }

  pub(super) fn target(&self, position: Position) -> Target {
    if !self.panel.contains(position) {
      return Target::Backdrop;
    }
    self
      .targets
      .iter()
      .find(|(area, _)| area.contains(position))
      .map_or(Target::Panel, |(_, target)| *target)
  }
}

struct Sections {
  header: Rect,
  search: Rect,
  tabs: Rect,
  results: Rect,
  details: Rect,
  footer: Rect,
}

/// Where the panel sits in a frame: centered horizontally, with a third of the
/// free vertical space above it. The window covers the monitor, so the rest is
/// the blurred backdrop.
fn panel_area(frame: Rect) -> Rect {
  if frame.width < MIN_FRAME.0 || frame.height < MIN_FRAME.1 {
    return frame;
  }
  let width = PANEL_WIDTH.min(frame.width.saturating_sub(2));
  let height = PANEL_HEIGHT.min(frame.height.saturating_sub(2));
  Rect::new(
    frame.x + (frame.width - width) / 2,
    frame.y + (frame.height - height) / 3,
    width,
    height,
  )
}

/// Splits the panel interior. Short panels lose the empty rows first and the
/// lines around the search field and the hints next, so the results stay usable.
fn sections(interior: Rect, hints_width: usize) -> Sections {
  let gap = u16::from(interior.height >= SPACED_ROWS);
  let framed = interior.height >= FRAMED_ROWS;
  let area = interior.inner(Margin::new(1, gap));
  let hint_rows = hints_width
    .div_ceil(usize::from(area.width.saturating_sub(2)).max(1))
    .clamp(1, 2) as u16;
  let [header, _, search, _, tabs, _, body, _, footer] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(gap),
    Constraint::Length(if framed { 3 } else { 1 }),
    Constraint::Length(gap),
    Constraint::Length(1),
    Constraint::Length(gap),
    Constraint::Min(3),
    Constraint::Length(gap),
    Constraint::Length(hint_rows + u16::from(framed)),
  ])
  .areas(area);
  let [results, details] = if body.width >= SIDE_BY_SIDE_WIDTH {
    Layout::horizontal([Constraint::Fill(5), Constraint::Fill(3)])
      .spacing(1)
      .areas(body)
  } else {
    Layout::vertical([
      Constraint::Min(2),
      Constraint::Length(if body.height >= 7 { 3 } else { 1 }),
    ])
    .areas(body)
  };
  Sections {
    header,
    search,
    tabs,
    results,
    details,
    footer,
  }
}

/// Catalogs the panel takes its texts from.
#[derive(Clone, Copy)]
pub(super) struct Labels {
  pub lang: Lang,
  pub hints: Lang,
  pub settings: Lang,
}

/// Draws the panel. With `pixel_frames`, the caller draws the frames of the
/// panel and of the search field that the returned regions list.
pub(super) fn draw(
  frame: &mut Frame,
  theme: &Theme,
  state: &State,
  labels: Labels,
  pixel_frames: bool,
) -> Regions {
  let Labels {
    lang,
    hints,
    settings,
  } = labels;
  let area = panel_area(frame.area());
  let fill = picker::floating_panel_fill(theme);
  let mut panel_frame = None;
  let mut search_frame = None;
  let interior = if area == frame.area() {
    area
  } else {
    picker::floating_panel(frame, area, theme);
    frame.render_widget(outline(theme, theme.border_active), area);
    let line = theme.border_active;
    panel_frame = PixelFrame::new(area, line, fill, None, theme.rounded_corners);
    area.inner(Margin::new(1, 1))
  };
  let mut regions = Regions {
    panel: area,
    ..Regions::default()
  };
  if interior.width < MIN_FRAME.0 || interior.height < MIN_FRAME.1 {
    let message = tr(settings, "control_center.terminal_window_is_too_small");
    frame.render_widget(Paragraph::new(message).wrap(Wrap { trim: true }), interior);
  } else {
    let actions = key_hints(state, lang, hints, settings);
    let sections = sections(interior, hints_width(&actions));
    let title = tr(lang, "universal.grid_title");
    draw_header(frame, sections.header, theme, title);
    draw_search(frame, sections.search, theme, state);
    search_frame = PixelFrame::new(
      sections.search,
      theme.accent,
      theme.surface,
      Some(fill),
      theme.rounded_corners,
    );
    draw_tabs(frame, sections.tabs, theme, state, lang, &mut regions);
    list::draw(frame, sections.results, theme, state, lang, &mut regions);
    details::draw(frame, sections.details, theme, state, &labels, &mut regions);
    draw_footer(frame, sections.footer, theme, &actions);
  }
  make_opaque(frame, area, theme);
  if pixel_frames {
    regions.pixel_frames = panel_frame.into_iter().chain(search_frame).collect();
    for outline in &regions.pixel_frames {
      clear_border(frame, outline.area);
    }
  }
  regions
}

/// Empties the border cells of a frame, so the images behind them show.
fn clear_border(frame: &mut Frame, area: Rect) {
  let interior = area.inner(Margin::new(1, 1));
  let buffer = frame.buffer_mut();
  for position in area.positions() {
    if !interior.contains(position) {
      buffer[position].reset();
    }
  }
}

/// Kitty draws a cell painted with its own default background fully
/// transparent, whatever widget painted it. The panel must cover the blurred
/// backdrop, so those cells take the panel fill, one step away from it.
fn make_opaque(frame: &mut Frame, area: Rect, theme: &Theme) {
  let fill = picker::floating_panel_fill(theme);
  let buffer = frame.buffer_mut();
  for position in area.positions() {
    let cell = &mut buffer[position];
    if cell.bg == Color::Reset || cell.bg == theme.background {
      cell.bg = fill;
    }
  }
}

/// Frame whose corners follow the layout mode: square in Sticky, rounded in
/// Spaced unless the window rounding is off.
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

fn titled_outline(theme: &Theme, title: &str) -> Block<'static> {
  outline(theme, theme.accent).title(Line::from(vec![
    Span::styled("─", Style::new().fg(theme.accent)),
    Span::styled(format!(" {title} "), picker::accent(theme)),
  ]))
}

fn draw_header(frame: &mut Frame, area: Rect, theme: &Theme, title: &str) {
  let title = title.strip_prefix("ARGVUS ").unwrap_or(title);
  chrome::draw_live_header(frame, area, theme, title, None);
  let line = Rect::new(area.x, area.bottom() - 1, area.width, 1);
  frame.render_widget(separator(theme), line);
}

fn separator(theme: &Theme) -> Block<'static> {
  Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(theme.accent))
}

fn draw_search(frame: &mut Frame, area: Rect, theme: &Theme, state: &State) {
  let field = if area.height >= 3 {
    let block = outline(theme, theme.accent);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
  } else {
    area
  };
  frame.render_widget(Block::new().style(Style::new().bg(theme.surface)), field);
  let line = Line::from(vec![
    Span::styled(
      format!(" {}  ", icons::SEARCH),
      Style::new().fg(theme.foreground),
    ),
    Span::styled(
      state.query.as_str(),
      Style::new().fg(theme.foreground).bold(),
    ),
    Span::styled("▏", picker::accent(theme)),
  ]);
  // The end of a long query stays visible, because that is where text is typed.
  let hidden = line.width().saturating_sub(usize::from(field.width));
  let hidden = u16::try_from(hidden).unwrap_or(u16::MAX);
  frame.render_widget(Paragraph::new(line).scroll((0, hidden)), field);
}

fn draw_tabs(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  lang: Lang,
  regions: &mut Regions,
) {
  if state.submenu {
    let title = tr(lang, "universal.choose_device").to_owned();
    frame.render_widget(Paragraph::new(picker::tabs(theme, [title], 0)), area);
    return;
  }
  let mut x = area.x;
  for category in state.categories() {
    let label = format!(" {} ", category_label(lang, category));
    let width = u16::try_from(display_width(&label)).unwrap_or(u16::MAX);
    let tab = Rect::new(x, area.y, width, 1).intersection(area);
    if tab.is_empty() {
      break;
    }
    let style = if category == state.category {
      picker::selected(theme)
    } else {
      Style::new().fg(theme.foreground)
    };
    frame.render_widget(Paragraph::new(label).style(style), tab);
    regions.targets.push((tab, Target::Category(category)));
    x = x.saturating_add(width).saturating_add(TAB_GAP);
  }
}

type KeyHint<'a> = (&'a str, &'a str);

fn key_hints(state: &State, lang: Lang, hints: Lang, settings: Lang) -> [KeyHint<'static>; 6] {
  let (navigate, escape) = if state.submenu {
    ("↑↓", tr(settings, "control_center.hint.back"))
  } else {
    ("↑↓←→", tr(hints, "close"))
  };
  [
    (navigate, tr(hints, "navigate")),
    ("Enter", tr(settings, "control_center.hint.open")),
    ("Tab", tr(lang, "universal.buttons")),
    ("Ctrl+F", tr(lang, "universal.favorite_button")),
    ("Ctrl+S", tr(lang, "universal.configure")),
    ("Esc", escape),
  ]
}

/// Columns `picker::footer` needs to show the hints on one row.
fn hints_width(actions: &[KeyHint]) -> usize {
  let hint_widths = actions
    .iter()
    .map(|(key, label)| display_width(key) + 2 + 1 + display_width(label));
  hint_widths.sum::<usize>() + 2 * actions.len().saturating_sub(1)
}

fn draw_footer(frame: &mut Frame, area: Rect, theme: &Theme, actions: &[KeyHint]) {
  let mut hints = area;
  if area.height >= 2 {
    frame.render_widget(separator(theme), Rect { height: 1, ..area });
    hints.y += 1;
    hints.height -= 1;
  }
  picker::footer(frame, hints.inner(Margin::new(1, 0)), theme, actions);
}

/// Localized name of a category key; the empty key means "all sources".
fn category_label(lang: Lang, category: &str) -> String {
  if category.is_empty() {
    tr(lang, "universal.all").to_string()
  } else {
    tr(lang, &format!("universal.source_{category}")).to_string()
  }
}

#[cfg(test)]
mod tests;
