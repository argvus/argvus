//! Rendering of the single vertical menu list.
//!
//! Every row uses the same columns so pages line up with icons on and off:
//!
//! ```text
//!  > [x] 󰂵 Blur ............................ 40% ›
//!  │ │ │ │   │ │                                 │   └ Submenu marker
//!  │ │ │ │   │ └ label                           └ detail (right-aligned)
//!  │ │ │ │   └ item icon (column dropped when icons are off)
//!  │ │ │ └ state marker: `[x]`/`[ ]` (Toggle) or `●` (Choice)
//!  │ │ └ default mark `●` (column only when a row is marked)
//!  │ └ cursor
//! ```

use argvus_theme::Theme;
use ratatui::{
  Frame,
  layout::{Margin, Rect},
  style::{Color, Modifier, Style},
  text::{Line, Span},
  widgets::Paragraph,
};
use std::cell::Cell;

use super::row::{Emphasis, Row, RowKind};
use super::state::MenuState;
use super::table::{self, TableHeader, TableLayout};
use crate::icons::ICON_TEXT_GAP;
use crate::text::{display_width, ellipsize};

const CURSOR: &str = ">";
const TOGGLE_ON: &str = "[x]";
const TOGGLE_OFF: &str = "[ ]";
const CHOICE_CURRENT: &str = "●";
const DEFAULT_MARK: &str = "●";
const SUBMENU_MARKER: &str = "›";
const SEPARATOR_GLYPH: &str = "─";
const COLLAPSED_GLYPH: &str = "▸";
const EXPANDED_GLYPH: &str = "▾";
thread_local! {
  static RIGHT_TO_LEFT: Cell<bool> = const { Cell::new(false) };
}

/// Sets the shared menu direction for the current process.
pub fn set_right_to_left(enabled: bool) {
  RIGHT_TO_LEFT.with(|right_to_left| right_to_left.set(enabled));
}

pub fn is_right_to_left() -> bool {
  RIGHT_TO_LEFT.with(Cell::get)
}

/// Presentation options that come from the application configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuStyle {
  /// Mirror of the Control Center "Icons" setting. When off, the icon
  /// column disappears from every row so labels stay aligned.
  pub icons: bool,
}

/// Column widths shared by all rows of one list.
#[derive(Debug, Clone, Copy)]
struct Columns {
  marker: usize,
  icon: bool,
  mark: bool,
}

impl Columns {
  fn for_rows<Id>(rows: &[Row<Id>], style: MenuStyle) -> Self {
    let checkbox_width = [true, false]
      .map(|on| display_width(state_marker(RowKind::Toggle { on })))
      .into_iter()
      .max()
      .unwrap_or_default();
    let marker = rows
      .iter()
      .map(|row| match row.kind() {
        RowKind::Toggle { .. } => checkbox_width,
        RowKind::Choice { .. } => display_width(CHOICE_CURRENT),
        _ => 0,
      })
      .max()
      .unwrap_or(0);
    let icon = style.icons && rows.iter().any(|row| row.icon_glyph().is_some());
    let mark = rows.iter().any(Row::is_marked);
    Self { marker, icon, mark }
  }

  /// Cells before the label: the cursor and the columns in use.
  fn prefix_width(self) -> usize {
    let marker = if self.marker == 0 { 0 } else { self.marker + 1 };
    let mark = if self.mark { 2 } else { 0 };
    let icon = if self.icon {
      1 + display_width(ICON_TEXT_GAP)
    } else {
      0
    };
    3 + mark + marker + icon
  }
}

/// Draws the list and updates the scroll position so the cursor stays
/// visible. Rendering performs no I/O and changes no selection.
pub fn draw_menu<Id>(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  rows: &[Row<Id>],
  state: &mut MenuState,
  style: MenuStyle,
) {
  draw_rows(
    frame,
    area,
    theme,
    rows,
    state,
    style,
    &TableLayout::default(),
  );
}

/// Draws the list with one column per [`Row::cells`] entry and the titles of
/// `header` in `header_area`. Rows without cells keep their label and detail.
#[allow(clippy::too_many_arguments)]
pub fn draw_table<Id>(
  frame: &mut Frame,
  header_area: Rect,
  area: Rect,
  theme: &Theme,
  header: &TableHeader,
  rows: &[Row<Id>],
  state: &mut MenuState,
  style: MenuStyle,
) {
  let columns = Columns::for_rows(rows, style);
  let width = usize::from(area.width.saturating_sub(2)).saturating_sub(columns.prefix_width());
  let layout = TableLayout::new(header, rows, width);
  table::draw_header(
    frame,
    header_area,
    theme,
    header,
    &layout,
    is_right_to_left(),
  );
  draw_rows(frame, area, theme, rows, state, style, &layout);
}

fn draw_rows<Id>(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  rows: &[Row<Id>],
  state: &mut MenuState,
  style: MenuStyle,
  table: &TableLayout,
) {
  let area = area.inner(Margin::new(1, 0));
  let right_to_left = is_right_to_left();
  let viewport = usize::from(area.height);
  if viewport == 0 || area.width == 0 {
    return;
  }
  state.fit_viewport(rows, viewport);
  if let Some(row) = state.selected_index().and_then(|index| rows.get(index)) {
    crate::announcements::add(row.label());
    if let RowKind::Toggle { on } = row.kind()
      && crate::announcements::active()
    {
      let key = if on {
        "control_center.enabled"
      } else {
        "control_center.disabled"
      };
      crate::announcements::add(argvus_i18n::tr(argvus_i18n::Lang::detect(), key));
    }
    if matches!(row.kind(), RowKind::Value { .. })
      && let Some(value) = row.detail_text()
    {
      crate::announcements::add(value);
    }
  }
  let columns = Columns::for_rows(rows, style);
  let width = usize::from(area.width);
  let lines = rows
    .iter()
    .enumerate()
    .skip(state.offset())
    .take(viewport)
    .map(|(index, row)| {
      let is_selected = state.selected_index() == Some(index);
      row_line(
        row,
        is_selected,
        columns,
        table,
        width,
        theme,
        right_to_left,
      )
    })
    .collect::<Vec<_>>();
  frame.render_widget(
    Paragraph::new(lines).style(Style::new().bg(theme.background)),
    area,
  );
}

fn row_line<Id>(
  row: &Row<Id>,
  is_selected: bool,
  columns: Columns,
  table: &TableLayout,
  width: usize,
  theme: &Theme,
  right_to_left: bool,
) -> Line<'static> {
  if let RowKind::CollapsibleSection { collapsed } = row.kind() {
    return collapsible_line(row, collapsed, is_selected, width, theme, right_to_left);
  }
  if row.is_section() {
    return section_line(row, width, theme, right_to_left);
  }
  if row.kind() == RowKind::Separator {
    return Line::from(Span::styled(
      SEPARATOR_GLYPH.repeat(width),
      Style::new().fg(theme.border).bg(theme.background),
    ));
  }

  let base = row_style(row, is_selected, theme);
  let cursor = if is_selected {
    if right_to_left { "<" } else { CURSOR }
  } else {
    " "
  };
  // The mark column is dropped entirely when no row of the list is marked.
  let mark = if columns.mark {
    mark_cell(row.is_marked())
  } else {
    String::new()
  };
  let marker = marker_cell(row.kind(), columns.marker);
  let icon = if columns.icon {
    // Rows without an icon keep the column blank to stay aligned.
    format!("{}{ICON_TEXT_GAP}", row.icon_glyph().unwrap_or(" "))
  } else {
    String::new()
  };
  let prefix = format!(" {cursor} {mark}{marker}{icon}");

  let suffix = if row.kind() == RowKind::Submenu {
    format!(" {}", if right_to_left { "‹" } else { SUBMENU_MARKER })
  } else {
    String::new()
  };
  let available = width.saturating_sub(display_width(&prefix) + display_width(&suffix));
  let (label, detail) = if !table.is_empty() && row.cell(0).is_some() {
    // Cells already have a constant width, so only the label is shortened.
    let cells = table.format(|index| row.cell(index));
    let room = available.saturating_sub(display_width(&cells));
    (ellipsize(row.label(), room), cells)
  } else {
    fit_label_and_detail(
      row.label(),
      row.detail_text().unwrap_or_default(),
      available,
    )
  };
  let padding = available.saturating_sub(display_width(&label) + display_width(&detail));

  // Info labels are dimmed while their values keep the regular foreground,
  // so read-only pages stay legible without looking selectable.
  let detail_style = if row.kind() == RowKind::Info && !is_selected {
    Style::new().fg(theme.foreground).bg(theme.background)
  } else {
    base
  };
  let marker_style = if crate::screen::control_center_controls()
    && matches!(row.kind(), RowKind::Toggle { on: true })
    && !is_selected
    && row.is_selectable()
  {
    base.fg(theme.accent)
  } else {
    base
  };
  let prefix_spans = [
    Span::styled(format!(" {cursor} {mark}"), base),
    Span::styled(marker, marker_style),
    Span::styled(icon, base),
  ];
  let mut spans = if right_to_left {
    vec![
      Span::styled(suffix, base),
      Span::styled(detail, detail_style),
      Span::styled(" ".repeat(padding), base),
      Span::styled(label, base),
    ]
  } else {
    vec![
      Span::styled(label, base),
      Span::styled(" ".repeat(padding), base),
      Span::styled(detail, detail_style),
      Span::styled(suffix, base),
    ]
  };
  if right_to_left {
    spans.extend(prefix_spans);
  } else {
    spans.splice(0..0, prefix_spans);
  }
  Line::from(spans).style(base)
}

/// Section title: accent and bold, starting in the cursor column so the
/// section's rows read as indented under it. The optional detail is dimmed
/// and right-aligned like an Info value.
fn section_line<Id>(
  row: &Row<Id>,
  width: usize,
  theme: &Theme,
  right_to_left: bool,
) -> Line<'static> {
  let title_style = Style::new()
    .fg(theme.accent)
    .bg(theme.background)
    .add_modifier(Modifier::BOLD);
  let detail_style = Style::new().fg(theme.muted).bg(theme.background);
  let prefix = " ";
  let available = width.saturating_sub(display_width(prefix));
  let detail = row.detail_text().unwrap_or_default();
  let (label, detail) = fit_label_and_detail(row.label(), detail, available);
  let padding = available.saturating_sub(display_width(&label) + display_width(&detail));
  if right_to_left {
    Line::from(vec![
      Span::styled(detail, detail_style),
      Span::styled(" ".repeat(padding), detail_style),
      Span::styled(label, title_style),
      Span::styled(prefix, title_style),
    ])
  } else {
    Line::from(vec![
      Span::styled(prefix, title_style),
      Span::styled(label, title_style),
      Span::styled(" ".repeat(padding), detail_style),
      Span::styled(detail, detail_style),
    ])
  }
}

/// A collapsible section title: the cursor, a chevron that shows the state, and
/// the title in the accent color. It keeps the highlight of a selected row.
fn collapsible_line<Id>(
  row: &Row<Id>,
  collapsed: bool,
  is_selected: bool,
  width: usize,
  theme: &Theme,
  right_to_left: bool,
) -> Line<'static> {
  let chevron = if collapsed {
    if right_to_left {
      "◂"
    } else {
      COLLAPSED_GLYPH
    }
  } else {
    EXPANDED_GLYPH
  };
  let cursor = if is_selected { CURSOR } else { " " };
  // A selected row keeps the selection colors: the accent would disappear on the
  // selection background when the two colors are the same.
  let style = if is_selected {
    row_style(row, true, theme)
  } else {
    Style::new()
      .fg(theme.accent)
      .bg(theme.background)
      .add_modifier(Modifier::BOLD)
  };
  let text = if right_to_left {
    ellipsize(&format!("{} {chevron} {cursor}", row.label()), width)
  } else {
    ellipsize(&format!("{cursor} {chevron} {}", row.label()), width)
  };
  let padding = width.saturating_sub(display_width(&text));
  Line::from(vec![
    Span::styled(text, style),
    Span::styled(" ".repeat(padding), style),
  ])
}

/// The default mark: `● ` on a marked row, blank otherwise.
fn mark_cell(marked: bool) -> String {
  if marked {
    format!("{DEFAULT_MARK} ")
  } else {
    "  ".to_owned()
  }
}

fn marker_cell(kind: RowKind, width: usize) -> String {
  if width == 0 {
    return String::new();
  }
  let marker = state_marker(kind);
  let fill = width.saturating_sub(display_width(marker));
  format!("{marker}{} ", " ".repeat(fill))
}

/// Checkbox symbol used by the themed settings controls.
pub fn checkbox_mark(on: bool) -> &'static str {
  if on { "󰱒" } else { "󰄱" }
}

fn state_marker(kind: RowKind) -> &'static str {
  match kind {
    RowKind::Toggle { on } if crate::screen::control_center_controls() => checkbox_mark(on),
    RowKind::Toggle { on: true } => TOGGLE_ON,
    RowKind::Toggle { on: false } => TOGGLE_OFF,
    RowKind::Choice { current: true } => CHOICE_CURRENT,
    _ => "",
  }
}

fn row_style<Id>(row: &Row<Id>, is_selected: bool, theme: &Theme) -> Style {
  if is_selected {
    return Style::new()
      .fg(theme.selected_foreground)
      .bg(theme.selected_background)
      .add_modifier(Modifier::BOLD);
  }
  let foreground: Color = if row.kind() == RowKind::Info || !row.is_enabled() {
    theme.muted
  } else {
    match row.emphasis_kind() {
      Emphasis::Normal => theme.foreground,
      Emphasis::Primary => theme.accent,
      Emphasis::Danger => theme.error,
    }
  };
  Style::new().fg(foreground).bg(theme.background)
}

/// Fits label and detail into `available` cells with at least one space
/// between them. The label keeps priority up to half of the width; the
/// detail is shortened first, then the label.
fn fit_label_and_detail(label: &str, detail: &str, available: usize) -> (String, String) {
  let label_width = display_width(label);
  let detail_width = display_width(detail);
  if detail_width == 0 {
    return (ellipsize(label, available), String::new());
  }
  if label_width + 1 + detail_width <= available {
    return (label.to_owned(), detail.to_owned());
  }
  let label_budget = label_width.min(available / 2);
  let detail_budget = available.saturating_sub(label_budget + 1);
  let detail = ellipsize(detail, detail_budget);
  let label_budget = available.saturating_sub(display_width(&detail) + 1);
  (ellipsize(label, label_budget), detail)
}

#[cfg(test)]
mod tests;
