//! Columns of a menu list that shows the same facts about every row.
//!
//! The row label is the first column; [`Row::cells`] holds the others. Widths
//! come from the whole list and not from the visible rows, so the columns do
//! not move while scrolling.

use argvus_theme::Theme;
use ratatui::{
  Frame,
  layout::{Margin, Rect},
  style::{Modifier, Style},
  text::{Line, Span},
  widgets::Paragraph,
};

use super::row::Row;
use crate::text::{display_width, ellipsize};

/// Cells between two columns.
const COLUMN_GAP: usize = 3;
/// The label keeps at least this share of the line before columns shrink.
const LABEL_SHARE: usize = 3;
/// A shrunk column never gets narrower than this.
const MINIMUM_COLUMN_WIDTH: usize = 4;

/// Side of the column its text sticks to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ColumnAlign {
  #[default]
  Left,
  Right,
}

/// Title and alignment of one column after the label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
  title: String,
  align: ColumnAlign,
}

impl Column {
  pub fn left(title: impl Into<String>) -> Self {
    Self {
      title: title.into(),
      align: ColumnAlign::Left,
    }
  }

  pub fn right(title: impl Into<String>) -> Self {
    Self {
      title: title.into(),
      align: ColumnAlign::Right,
    }
  }
}

/// Titles of a table: the label column and the ones after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableHeader {
  label: String,
  columns: Vec<Column>,
}

impl TableHeader {
  pub fn new(label: impl Into<String>, columns: Vec<Column>) -> Self {
    Self {
      label: label.into(),
      columns,
    }
  }
}

/// Computed widths of one table.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct TableLayout {
  columns: Vec<(usize, ColumnAlign)>,
}

impl TableLayout {
  /// Measures `header` and every row, and fits the result into `width` cells.
  pub(super) fn new<Id>(header: &TableHeader, rows: &[Row<Id>], width: usize) -> Self {
    let mut widths: Vec<usize> = header
      .columns
      .iter()
      .enumerate()
      .map(|(index, column)| {
        rows
          .iter()
          .filter_map(|row| row.cell(index))
          .map(display_width)
          .max()
          .unwrap_or(0)
          .max(display_width(&column.title))
      })
      .collect();
    let gaps = COLUMN_GAP * widths.len();
    let label_width = rows
      .iter()
      .map(|row| display_width(row.label()))
      .max()
      .unwrap_or(0)
      .min(width / LABEL_SHARE);
    let budget = width.saturating_sub(gaps + label_width);
    // The widest column gives up cells first, so short ones stay whole.
    while widths.iter().sum::<usize>() > budget {
      let Some(widest) = widths.iter_mut().max_by_key(|width| **width) else {
        break;
      };
      if *widest <= MINIMUM_COLUMN_WIDTH {
        break;
      }
      *widest -= 1;
    }
    Self {
      columns: widths
        .into_iter()
        .zip(&header.columns)
        .map(|(width, column)| (width, column.align))
        .collect(),
    }
  }

  /// Formats `cells` as one text of constant width, gaps included.
  pub(super) fn format<'cell>(&self, cell: impl Fn(usize) -> Option<&'cell str>) -> String {
    let mut text = String::new();
    for (index, (width, align)) in self.columns.iter().enumerate() {
      let content = ellipsize(cell(index).unwrap_or_default(), *width);
      let fill = " ".repeat(width.saturating_sub(display_width(&content)));
      text.push_str(&" ".repeat(COLUMN_GAP));
      match align {
        ColumnAlign::Left => text.extend([content, fill]),
        ColumnAlign::Right => text.extend([fill, content]),
      }
    }
    text
  }

  pub(super) fn is_empty(&self) -> bool {
    self.columns.is_empty()
  }
}

/// Draws the titles above the list, aligned with its columns.
pub(super) fn draw_header(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  header: &TableHeader,
  layout: &TableLayout,
  right_to_left: bool,
) {
  let area = area.inner(Margin::new(1, 0));
  if area.is_empty() {
    return;
  }
  let width = usize::from(area.width);
  let cells = layout.format(|index| {
    header
      .columns
      .get(index)
      .map(|column| column.title.as_str())
  });
  let label = ellipsize(
    &format!(" {}", header.label),
    width.saturating_sub(display_width(&cells)),
  );
  let fill = " ".repeat(width.saturating_sub(display_width(&label) + display_width(&cells)));
  let text = if right_to_left {
    format!("{cells}{fill}{label}")
  } else {
    format!("{label}{fill}{cells}")
  };
  frame.render_widget(
    Paragraph::new(Line::from(Span::styled(
      text,
      Style::new()
        .fg(theme.accent)
        .bg(theme.background)
        .add_modifier(Modifier::BOLD),
    ))),
    area,
  );
}
