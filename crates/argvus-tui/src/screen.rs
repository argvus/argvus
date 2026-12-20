//! The one layout shared by every Control Center page.
//!
//! A page has a single outer frame. Thin rules split it into fixed strips, so
//! the same kind of information is always in the same place:
//!
//! ```text
//!  ARGVUS  Control Center
//! Packages > Official Repositories > Update      (or the global search field)
//! ───────────────────────────────────────────
//! Package updates   Administrator …     Filter   title, notices, local filter
//! ───────────────────────────────────────────
//! Package              Installed    Available    table header (tables only)
//! ───────────────────────────────────────────
//! …                                              body, drawn by the page
//! ───────────────────────────────────────────
//! [ Upgrade all ] [ Refresh ]   [OK] Refreshed   actions and status
//! ───────────────────────────────────────────
//! ↑/↓ Navigate   Enter Update   ? Help           footer
//! ```
//!
//! Pages describe their content with [`Screen`] and draw only the body.

use std::cell::RefCell;

use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use ratatui::{
  Frame,
  layout::{Alignment, Margin, Rect},
  style::{Color, Modifier, Style},
  text::{Line, Span},
  widgets::{Block, Paragraph},
};

use crate::action_buttons::{self, ActionButton};
use crate::components::{StatusMessage, status_color, status_symbol};
use crate::menu::is_right_to_left;
use crate::text::{display_width, ellipsize, wrap_words};

/// Separator between the segments of a breadcrumb.
const PATH_SEPARATOR: &str = " > ";
/// Cells between two pieces of text that share a line.
const INLINE_GAP: usize = 3;
/// Narrowest usable filter field; below it the notices move to their own line.
const FILTER_FIELD_WIDTH: usize = 20;
/// Below this body height the secondary rules are dropped, one at a time.
const COMFORTABLE_BODY_HEIGHT: u16 = 8;
/// The body keeps at least this height; long notices and messages are cut first.
const MINIMUM_BODY_HEIGHT: u16 = 3;
const FOOTER_GAP: usize = 3;
const FOOTER_NARROW_GAP: usize = 2;

thread_local! {
  static CONTROL_CENTER_CONTROLS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Draw all controls in this frame using the Control Center's theme.
pub fn with_control_center_controls<T>(draw: impl FnOnce() -> T) -> T {
  struct Restore(bool);
  impl Drop for Restore {
    fn drop(&mut self) {
      CONTROL_CENTER_CONTROLS.set(self.0);
    }
  }
  let _restore = Restore(CONTROL_CENTER_CONTROLS.replace(true));
  draw()
}

pub(crate) fn control_center_controls() -> bool {
  CONTROL_CENTER_CONTROLS.get()
}

/// The global search, which belongs to the application and not to the page.
#[derive(Debug, Clone, Default)]
pub struct GlobalSearch {
  /// Footer text of the shortcut, for example `/ Search`.
  pub hint: String,
  /// Area of the shortcut in the footer, where a click opens the search.
  pub area: Rect,
}

thread_local! {
  static GLOBAL_SEARCH: RefCell<Option<GlobalSearch>> = const { RefCell::new(None) };
}

/// Announces that the application has a global search while the page is drawn.
/// The page's own filter is then reached with `Ctrl+F`, since `/` is taken.
pub fn begin_global_search(hint: String) {
  GLOBAL_SEARCH.with_borrow_mut(|search| {
    *search = Some(GlobalSearch {
      hint,
      area: Rect::default(),
    });
  });
}

/// Ends the scope of [`begin_global_search`] and returns where the footer drew it.
pub fn end_global_search() -> Rect {
  GLOBAL_SEARCH
    .take()
    .map_or_else(Rect::default, |search| search.area)
}

/// Whether the page is drawn inside an application with a global search.
pub fn has_global_search() -> bool {
  GLOBAL_SEARCH.with_borrow(Option::is_some)
}

/// The page's local filter, at the right end of the title line.
#[derive(Debug, Clone, Copy)]
pub struct Filter<'a> {
  /// Translated name of the field, for example `Filter`.
  pub label: &'a str,
  pub query: &'a str,
  /// Whether the field receives the typed characters.
  pub focused: bool,
  /// Byte offset of the text cursor; the end of the query when `None`.
  pub cursor: Option<usize>,
}

/// The global search field while it receives the typed characters.
#[derive(Debug, Clone, Copy)]
struct SearchField<'a> {
  label: &'a str,
  query: &'a str,
}

/// One extra line of information next to the title.
#[derive(Debug, Clone, Copy)]
struct Notice<'a> {
  text: &'a str,
  color: Color,
}

/// Areas the page needs after the frame was drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScreenAreas {
  /// Where the page draws its list or text.
  pub body: Rect,
  /// Where the table header goes; empty unless [`Screen::table_header`] was set.
  pub table_header: Rect,
  /// The local filter, for mouse clicks.
  pub filter: Rect,
}

/// Description of everything around the body of a page.
#[derive(Debug, Clone)]
pub struct Screen<'a> {
  theme: &'a Theme,
  lang: Lang,
  breadcrumb: &'a str,
  hints: &'a str,
  title: Option<&'a str>,
  has_heading: bool,
  search: Option<SearchField<'a>>,
  admin_required: bool,
  notices: Vec<Notice<'a>>,
  filter: Option<Filter<'a>>,
  has_table_header: bool,
  actions: &'a [ActionButton],
  focused_action: Option<usize>,
  status: Option<&'a StatusMessage>,
}

impl<'a> Screen<'a> {
  /// A page with its path and footer. The title is the last segment of the path.
  pub fn new(theme: &'a Theme, lang: Lang, breadcrumb: &'a str, hints: &'a str) -> Self {
    Self {
      theme,
      lang,
      breadcrumb,
      hints,
      title: None,
      has_heading: true,
      search: None,
      admin_required: false,
      notices: Vec::new(),
      filter: None,
      has_table_header: false,
      actions: &[],
      focused_action: None,
      status: None,
    }
  }

  /// Replaces the title taken from the breadcrumb, where that one is vague.
  pub fn title(mut self, title: &'a str) -> Self {
    self.title = Some(title);
    self
  }

  /// Leaves out the title line, for the Home, whose body has its own titles.
  pub fn without_heading(mut self) -> Self {
    self.has_heading = false;
    self
  }

  /// Puts the global search field on the line of the path, which comes back
  /// when the search ends.
  pub fn searching(mut self, label: &'a str, query: &'a str) -> Self {
    self.search = Some(SearchField { label, query });
    self
  }

  /// Shows that the changes of this page need administrator privileges.
  pub fn admin(mut self, required: bool) -> Self {
    self.admin_required = required;
    self
  }

  /// Adds dimmed context next to the title, such as the active filters.
  pub fn context(mut self, text: &'a str) -> Self {
    if !text.is_empty() {
      self.notices.push(Notice {
        text,
        color: self.theme.muted,
      });
    }
    self
  }

  pub fn filter(mut self, filter: Option<Filter<'a>>) -> Self {
    self.filter = filter;
    self
  }

  /// Reserves the line of the table header above the body.
  pub fn table_header(mut self, reserved: bool) -> Self {
    self.has_table_header = reserved;
    self
  }

  /// The page actions; `focused` is the button that holds the focus, if any.
  pub fn actions(mut self, buttons: &'a [ActionButton], focused: Option<usize>) -> Self {
    self.actions = buttons;
    self.focused_action = focused;
    self
  }

  pub fn status(mut self, status: Option<&'a StatusMessage>) -> Self {
    self.status = status;
    self
  }

  /// Draws everything but the body and returns the areas left to the page.
  pub fn draw(self, frame: &mut Frame, area: Rect) -> ScreenAreas {
    let inner = draw_frame(frame, area, self.theme);
    let content = inner.inner(Margin::new(1, 0));
    if content.is_empty() {
      return ScreenAreas::default();
    }
    crate::announcements::add(self.breadcrumb);

    let notices = self.all_notices();
    let heading = Heading::new(self.heading_title(), &notices, self.filter, content.width);
    let strip = ActionStrip::new(self.actions, self.status, content.width);
    let plan = Plan::new(
      content,
      self.has_heading.then_some(heading.extra_lines.len()),
      self.has_table_header,
      strip.height(),
    );

    draw_brand(frame, plan.brand, self.theme);
    match self.search {
      Some(search) => draw_search_field(frame, plan.path, self.theme, search),
      None => draw_path(frame, plan.path, self.theme, self.breadcrumb),
    }
    for rule in plan.rules.iter().flatten() {
      draw_rule(frame, *rule, self.theme);
    }
    let filter = heading.draw(frame, plan.heading, self.theme);
    strip.draw(
      frame,
      plan.strip,
      self.theme,
      self.actions,
      self.focused_action,
    );
    draw_hints(frame, plan.footer, self.theme, self.hints);

    ScreenAreas {
      // The list draws its own one-cell margin, so the selected row spans the
      // same columns as the rules.
      body: Rect::new(inner.x, plan.body.y, inner.width, plan.body.height),
      table_header: Rect::new(
        inner.x,
        plan.table_header.y,
        inner.width,
        plan.table_header.height,
      ),
      filter,
    }
  }

  fn heading_title(&self) -> &'a str {
    self.title.unwrap_or_else(|| {
      self
        .breadcrumb
        .rsplit(PATH_SEPARATOR)
        .next()
        .unwrap_or_default()
    })
  }

  fn all_notices(&self) -> Vec<Notice<'a>> {
    let admin = self.admin_required.then(|| Notice {
      text: tr(self.lang, "control_center.admin_required"),
      color: self.theme.warning,
    });
    self.notices.iter().copied().chain(admin).collect()
  }
}

/// Draws the outer frame and returns the area inside it.
pub fn draw_frame(frame: &mut Frame, area: Rect, theme: &Theme) -> Rect {
  let block = Block::bordered()
    .border_style(Style::new().fg(theme.border_active))
    .style(Style::new().bg(theme.background).fg(theme.foreground));
  let inner = block.inner(area);
  frame.render_widget(block, area);
  inner
}

/// Draws the `ARGVUS  Control Center` line.
pub fn draw_brand(frame: &mut Frame, area: Rect, theme: &Theme) {
  draw_app_brand(frame, area, theme, "Control Center");
}

/// Draws a compact ARGVUS badge with the application's localized title.
pub fn draw_app_brand(frame: &mut Frame, area: Rect, theme: &Theme, title: &str) {
  let badge = Span::styled(
    " ARGVUS ",
    Style::new()
      .fg(theme.selected_foreground)
      .bg(theme.accent)
      .add_modifier(Modifier::BOLD),
  );
  let name = Span::styled(
    format!(" {title}"),
    Style::new()
      .fg(theme.foreground)
      .add_modifier(Modifier::BOLD),
  );
  frame.render_widget(
    Paragraph::new(Line::from(vec![badge, name])).alignment(start_alignment()),
    area,
  );
}

/// Draws a thin rule across `area`.
pub fn draw_rule(frame: &mut Frame, area: Rect, theme: &Theme) {
  frame.render_widget(
    Paragraph::new("─".repeat(usize::from(area.width)))
      .style(Style::new().fg(theme.border_active).bg(theme.background)),
    area,
  );
}

/// Draws the line under the brand: the path of the page. A path that does not
/// fit loses its first segments, since the last ones name the current page.
fn draw_path(frame: &mut Frame, area: Rect, theme: &Theme, breadcrumb: &str) {
  frame.render_widget(
    Paragraph::new(fit_path(breadcrumb, usize::from(area.width)))
      .alignment(start_alignment())
      .style(Style::new().fg(theme.muted).bg(theme.background)),
    area,
  );
}

fn draw_search_field(frame: &mut Frame, area: Rect, theme: &Theme, search: SearchField<'_>) {
  let label = format!("{}: ", search.label);
  let room = usize::from(area.width).saturating_sub(display_width(&label));
  let text = visible_query(
    Filter {
      label: search.label,
      query: search.query,
      focused: true,
      cursor: None,
    },
    room,
  );
  let spans = vec![
    Span::styled(
      label,
      Style::new().fg(theme.accent).add_modifier(Modifier::BOLD),
    ),
    Span::styled(text, Style::new().fg(theme.foreground)),
  ];
  frame.render_widget(
    Paragraph::new(ordered_line(spans)).alignment(start_alignment()),
    area,
  );
}

fn fit_path(path: &str, width: usize) -> String {
  let mut shown = path;
  while display_width(shown) + 2 > width && shown.len() < path.len()
    || shown.len() == path.len() && display_width(shown) > width
  {
    let Some((_, rest)) = shown.split_once(PATH_SEPARATOR) else {
      break;
    };
    shown = rest;
  }
  if shown.len() == path.len() {
    ellipsize(path, width)
  } else {
    ellipsize(&format!("… {shown}"), width)
  }
}

/// Draws the footer, starting at the reading side. Without room for every
/// shortcut, the ones in the middle go first: Back, Help and the global search
/// always stay, and `?` lists all of them.
pub fn draw_hints(frame: &mut Frame, area: Rect, theme: &Theme, hints: &str) {
  let global = GLOBAL_SEARCH.with_borrow(|search| search.as_ref().map(|s| s.hint.clone()));
  let mut segments = hint_segments(hints);
  if let Some(global) = global.as_ref().filter(|hint| !segments.contains(hint)) {
    // Back and Help close the footer.
    let at = segments
      .iter()
      .position(|segment| closes_footer(segment))
      .unwrap_or(segments.len());
    segments.insert(at, global.clone());
  }
  let (segments, gap) = fit_segments(segments, global.as_deref(), usize::from(area.width));
  if let Some(global) = global {
    let area = segment_area(&segments, &global, gap, area);
    GLOBAL_SEARCH.with_borrow_mut(|search| {
      if let Some(search) = search {
        search.area = area;
      }
    });
  }
  frame.render_widget(
    Paragraph::new(segments.join(&" ".repeat(gap)))
      .alignment(start_alignment())
      .style(Style::new().fg(theme.muted).bg(theme.background)),
    area,
  );
}

/// Splits a footer into its shortcuts. The catalogs separate them with two or
/// more spaces, ` · ` or ` | `.
fn hint_segments(hints: &str) -> Vec<String> {
  hints
    .replace(" · ", "  ")
    .replace(" | ", "  ")
    .split("  ")
    .map(str::trim)
    .filter(|segment| !segment.is_empty())
    .map(str::to_owned)
    .collect()
}

fn closes_footer(segment: &str) -> bool {
  let keys = segment.split(' ').next().unwrap_or_default();
  keys == "?" || keys.split('/').any(|key| key == "Esc")
}

fn fit_segments(
  mut segments: Vec<String>,
  global: Option<&str>,
  width: usize,
) -> (Vec<String>, usize) {
  let total = |segments: &[String], gap: usize| {
    segments
      .iter()
      .map(|text| display_width(text))
      .sum::<usize>()
      + gap * segments.len().saturating_sub(1)
  };
  if total(&segments, FOOTER_GAP) <= width {
    return (segments, FOOTER_GAP);
  }
  // A single text stays and is cut at the edge: an empty footer says nothing.
  while segments.len() > 1 && total(&segments, FOOTER_NARROW_GAP) > width {
    let Some(index) = segments
      .iter()
      .rposition(|segment| !closes_footer(segment) && Some(segment.as_str()) != global)
    else {
      break;
    };
    segments.remove(index);
  }
  (segments, FOOTER_NARROW_GAP)
}

/// Where `wanted` was drawn in the footer, or an empty area.
fn segment_area(segments: &[String], wanted: &str, gap: usize, area: Rect) -> Rect {
  let Some(index) = segments.iter().position(|segment| segment == wanted) else {
    return Rect::default();
  };
  let before: usize = segments[..index]
    .iter()
    .map(|segment| display_width(segment) + gap)
    .sum();
  let width = display_width(wanted);
  let start = if is_right_to_left() {
    let total: usize = segments
      .iter()
      .map(|segment| display_width(segment))
      .sum::<usize>()
      + gap * segments.len().saturating_sub(1);
    usize::from(area.width).saturating_sub(total) + before
  } else {
    before
  };
  let cells = |value: usize| u16::try_from(value).unwrap_or(u16::MAX);
  Rect::new(area.x.saturating_add(cells(start)), area.y, cells(width), 1).intersection(area)
}

fn start_alignment() -> Alignment {
  if is_right_to_left() {
    Alignment::Right
  } else {
    Alignment::Left
  }
}

/// Vertical position of every strip of the screen.
#[derive(Debug)]
struct Plan {
  brand: Rect,
  path: Rect,
  heading: Rect,
  table_header: Rect,
  body: Rect,
  strip: Rect,
  footer: Rect,
  rules: [Option<Rect>; 5],
}

impl Plan {
  /// `extra_heading` counts the lines below the title; `None` leaves out the
  /// whole heading.
  fn new(content: Rect, extra_heading: Option<usize>, has_table: bool, strip_height: u16) -> Self {
    let title_height = u16::from(extra_heading.is_some());
    let has_strip = strip_height > 0;
    let mut table_rule = has_table;
    let mut footer_rule = true;
    let table_height = u16::from(has_table);
    // Brand, path, rule and footer are always there; the title brings a rule.
    let fixed = 4 + 2 * title_height + table_height + u16::from(has_strip);
    let available = content.height.saturating_sub(fixed + MINIMUM_BODY_HEIGHT);
    let strip_height = strip_height.min(available);
    let extra_heading = u16::try_from(extra_heading.unwrap_or(0))
      .unwrap_or(u16::MAX)
      .min(available.saturating_sub(strip_height));
    let used = fixed + strip_height + extra_heading;
    let body_height = |table_rule: bool, footer_rule: bool| {
      content
        .height
        .saturating_sub(used + u16::from(table_rule) + u16::from(footer_rule))
    };
    if body_height(table_rule, footer_rule) < COMFORTABLE_BODY_HEIGHT {
      table_rule = false;
    }
    // Without a strip this rule is the only one between the body and the footer.
    if has_strip && body_height(table_rule, footer_rule) < COMFORTABLE_BODY_HEIGHT {
      footer_rule = false;
    }
    let body = body_height(table_rule, footer_rule);

    let mut y = content.y;
    let mut take = |height: u16| {
      let area = Rect::new(content.x, y, content.width, height).intersection(content);
      y = y.saturating_add(height);
      area
    };
    let brand = take(1);
    let path = take(1);
    let path_rule = take(1);
    let heading = take(title_height + extra_heading);
    let heading_rule = (title_height > 0).then(|| take(1));
    let table_header = take(table_height);
    let table_rule = table_rule.then(|| take(1));
    let body = take(body);
    let strip_rule = has_strip.then(|| take(1));
    let strip = take(strip_height);
    let footer_rule = footer_rule.then(|| take(1));
    let footer = take(1);
    Self {
      brand,
      path,
      heading,
      table_header,
      body,
      strip,
      footer,
      rules: [
        Some(path_rule),
        heading_rule,
        table_rule,
        strip_rule,
        footer_rule,
      ],
    }
  }
}

/// The title line: title, notices and the local filter.
struct Heading<'a> {
  title: &'a str,
  inline: Vec<Notice<'a>>,
  /// Notices that did not fit beside the title, already wrapped.
  extra_lines: Vec<(String, Color)>,
  filter: Option<Filter<'a>>,
}

impl<'a> Heading<'a> {
  fn new(title: &'a str, notices: &[Notice<'a>], filter: Option<Filter<'a>>, width: u16) -> Self {
    let width = usize::from(width);
    // The idle label and the focused field reserve the same room, so focusing
    // the filter never moves the notices to another line.
    let filter_width = filter.map_or(0, |filter| {
      idle_filter_label(filter.label)
        .width()
        .max(FILTER_FIELD_WIDTH)
        + INLINE_GAP
    });
    let notices_width: usize = notices
      .iter()
      .map(|notice| INLINE_GAP + display_width(notice.text))
      .sum();
    let fits = display_width(title) + notices_width + filter_width <= width;
    let (inline, extra_lines) = if fits {
      (notices.to_vec(), Vec::new())
    } else {
      let lines = notices
        .iter()
        .flat_map(|notice| {
          wrap_words(notice.text, width)
            .into_iter()
            .map(|line| (line, notice.color))
        })
        .collect();
      (Vec::new(), lines)
    };
    Self {
      title,
      inline,
      extra_lines,
      filter,
    }
  }

  /// Draws the line and returns the area of the filter.
  fn draw(&self, frame: &mut Frame, area: Rect, theme: &Theme) -> Rect {
    if area.is_empty() {
      return Rect::default();
    }
    crate::announcements::add(self.title);
    let line = Rect { height: 1, ..area };
    let width = usize::from(line.width);
    let title = ellipsize(self.title, width);
    let mut used = display_width(&title);
    let mut spans = vec![Span::styled(
      title,
      Style::new()
        .fg(theme.foreground)
        .add_modifier(Modifier::BOLD),
    )];
    for notice in &self.inline {
      crate::announcements::add(notice.text);
      spans.push(Span::raw(" ".repeat(INLINE_GAP)));
      spans.push(Span::styled(
        notice.text.to_owned(),
        Style::new().fg(notice.color),
      ));
      used += INLINE_GAP + display_width(notice.text);
    }
    frame.render_widget(
      Paragraph::new(ordered_line(spans)).alignment(start_alignment()),
      line,
    );
    let extra = Rect {
      y: area.y + 1,
      height: area.height - 1,
      ..area
    };
    let lines: Vec<Line> = self
      .extra_lines
      .iter()
      .map(|(text, color)| {
        crate::announcements::add(text);
        Line::styled(text.clone(), Style::new().fg(*color))
      })
      .collect();
    frame.render_widget(Paragraph::new(lines).alignment(start_alignment()), extra);
    self.filter.map_or_else(Rect::default, |filter| {
      draw_filter(
        frame,
        line,
        width.saturating_sub(used + INLINE_GAP),
        theme,
        filter,
      )
    })
  }
}

fn idle_filter_label(label: &str) -> Line<'static> {
  let key = if has_global_search() { "Ctrl+F" } else { "/" };
  Line::from(format!("{key} {label}"))
}

/// Draws the filter in the last `available` cells of the title line: the
/// shortcut while it is empty and idle, otherwise the typed text.
fn draw_filter(
  frame: &mut Frame,
  line: Rect,
  available: usize,
  theme: &Theme,
  filter: Filter<'_>,
) -> Rect {
  let accent = Style::new().fg(theme.accent);
  let is_idle = !filter.focused && filter.query.is_empty();
  let text = if is_idle {
    idle_filter_label(filter.label).style(accent)
  } else {
    let label = format!("{}: ", filter.label);
    let room = available.saturating_sub(display_width(&label));
    Line::from(vec![
      Span::styled(label, accent.add_modifier(Modifier::BOLD)),
      Span::styled(
        visible_query(filter, room),
        Style::new().fg(theme.foreground),
      ),
    ])
  };
  // A focused field keeps its width while typing, so its label does not move.
  let width = if is_idle {
    text.width().min(available)
  } else {
    available
  };
  let width = u16::try_from(width).unwrap_or(line.width).min(line.width);
  let x = if is_right_to_left() {
    line.x
  } else {
    line.right() - width
  };
  let area = Rect::new(x, line.y, width, 1);
  frame.render_widget(Paragraph::new(text), area);
  area
}

/// The part of the query around the cursor that fits in `width` cells.
fn visible_query(filter: Filter<'_>, width: usize) -> String {
  if !filter.focused {
    return ellipsize(filter.query, width);
  }
  let cursor = filter.cursor.unwrap_or(filter.query.len());
  let (mut before, after) = filter
    .query
    .split_at_checked(cursor)
    .unwrap_or((filter.query, ""));
  while display_width(before) + 1 > width {
    let Some(character) = before.chars().next() else {
      break;
    };
    before = &before[character.len_utf8()..];
  }
  let room = width.saturating_sub(display_width(before) + 1);
  format!(
    "{before}{}{}",
    crate::filter_search::cursor(),
    crate::text::truncate_to_width(after, room)
  )
}

/// Puts the spans of a line in reading order for the current direction.
fn ordered_line(mut spans: Vec<Span<'static>>) -> Line<'static> {
  if is_right_to_left() {
    spans.reverse();
  }
  Line::from(spans)
}

/// The strip above the footer: page actions on one side, the status on the other.
struct ActionStrip<'a> {
  buttons_height: u16,
  status: Option<&'a StatusMessage>,
  /// Whether the status shares the line of the buttons.
  inline: bool,
  /// The status on lines of its own, above the buttons.
  lines: Vec<String>,
}

impl<'a> ActionStrip<'a> {
  fn new(actions: &[ActionButton], status: Option<&'a StatusMessage>, width: u16) -> Self {
    let buttons_height = action_buttons::height(actions, width);
    let width = usize::from(width);
    let buttons_width = action_buttons::single_line_width(actions);
    let gap = if actions.is_empty() { 0 } else { INLINE_GAP };
    let (inline, lines) = match status {
      None => (false, Vec::new()),
      Some(status) => {
        let text = format!("{} {}", status_symbol(status.kind), status.text);
        let fits = buttons_height <= 1
          && !text.contains('\n')
          && buttons_width + gap + display_width(&text) <= width;
        let lines = if fits {
          Vec::new()
        } else {
          wrap_words(&text, width)
        };
        (fits, lines)
      }
    };
    Self {
      buttons_height,
      status,
      inline,
      lines,
    }
  }

  fn height(&self) -> u16 {
    let lines = u16::try_from(self.lines.len()).unwrap_or(u16::MAX);
    lines.saturating_add(self.buttons_height.max(u16::from(self.inline)))
  }

  fn draw(
    &self,
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    actions: &[ActionButton],
    focused: Option<usize>,
  ) {
    if area.is_empty() {
      return;
    }
    let bar_height = self
      .buttons_height
      .max(u16::from(self.inline))
      .min(area.height);
    let message = Rect {
      height: area.height - bar_height,
      ..area
    };
    let bar = Rect {
      y: message.bottom(),
      height: bar_height,
      ..area
    };
    if let Some(button) = focused.and_then(|index| actions.get(index)) {
      crate::announcements::add(&button.label);
    }
    action_buttons::draw_aligned_transparent(
      frame,
      bar,
      actions,
      focused.unwrap_or(usize::MAX),
      theme,
      start_alignment(),
    );
    let Some(status) = self.status else {
      return;
    };
    crate::announcements::add(&status.text);
    if self.inline {
      let text = format!("{} {}", status_symbol(status.kind), status.text);
      let width = u16::try_from(display_width(&text)).unwrap_or(bar.width);
      let x = if is_right_to_left() {
        bar.x
      } else {
        bar.right().saturating_sub(width)
      };
      let area = Rect::new(x, bar.y, width, 1).intersection(bar);
      frame.render_widget(Paragraph::new(status_line(status, &text, theme)), area);
    } else {
      let visible = usize::from(message.height);
      let mut lines: Vec<Line> = self
        .lines
        .iter()
        .take(visible)
        .enumerate()
        .map(|(index, text)| {
          if index == 0 {
            status_line(status, text, theme)
          } else {
            Line::from(text.clone())
          }
        })
        .collect();
      if self.lines.len() > visible
        && let Some(last) = lines.last_mut()
      {
        last.push_span("…");
      }
      frame.render_widget(Paragraph::new(lines).alignment(start_alignment()), message);
    }
  }
}

/// Colors the symbol that opens `text`; the message keeps the normal color.
fn status_line(status: &StatusMessage, text: &str, theme: &Theme) -> Line<'static> {
  let symbol = status_symbol(status.kind);
  let message = text.strip_prefix(symbol).unwrap_or(text).to_owned();
  Line::from(vec![
    Span::styled(
      symbol,
      Style::new()
        .fg(status_color(status.kind, theme))
        .add_modifier(Modifier::BOLD),
    ),
    Span::styled(message, Style::new().fg(theme.foreground)),
  ])
}

#[cfg(test)]
mod tests;
