//! Results list: one striped row per entry with its icon and favorite mark.
use super::{Focus, Regions, State, Target, category_label, titled_outline};
use crate::launcher_tui::icons::glyph;
use argvus_i18n::{Lang, tr};
use argvus_launcher_core::search::Entry;
use argvus_theme::Theme;
use argvus_tui::{
  icons, picker,
  text::{display_width, ellipsize},
};
use ratatui::{
  Frame,
  layout::{Alignment, Rect},
  style::Style,
  text::{Line, Span},
  widgets::Paragraph,
};

/// Columns of the favorite mark: the glyph and a space on each side.
const MARK_WIDTH: u16 = 4;
/// Interior height from which the counter gets a row of its own.
const COUNTER_ROWS: u16 = 5;

pub(super) fn draw(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  lang: Lang,
  regions: &mut Regions,
) {
  let title = if state.submenu {
    tr(lang, "universal.choose_device").to_owned()
  } else {
    category_label(lang, &state.category)
  };
  let mut block = titled_outline(theme, &title);
  let mut rows = block.inner(area);
  let counter_row = rows.height >= COUNTER_ROWS;
  rows.height -= u16::from(counter_row);

  let visible = usize::from(rows.height);
  let selected = state.index();
  let first = first_visible(state.scroll, selected, visible, state.entries.len());
  let counter = counter(first, visible, state.entries.len());
  let counter = Line::styled(counter, Style::new().fg(theme.muted)).alignment(Alignment::Right);
  if counter_row {
    let line = Rect::new(rows.x, rows.bottom(), rows.width, 1);
    frame.render_widget(Paragraph::new(counter), line);
  } else {
    block = block.title_bottom(counter);
  }
  frame.render_widget(block, area);

  regions.scroll = first;
  let entries = state.entries.iter().enumerate().skip(first).take(visible);
  for ((index, entry), row) in entries.zip(rows.rows()) {
    draw_row(frame, row, theme, state, lang, (index, entry));
    let mark = mark_area(row);
    regions.targets.push((mark, Target::RowFavorite(index)));
    regions.targets.push((row, Target::Row(index)));
  }
}

fn draw_row(
  frame: &mut Frame,
  row: Rect,
  theme: &Theme,
  state: &State,
  lang: Lang,
  (index, entry): (usize, &Entry),
) {
  let selected = state.selected.as_deref() == Some(&entry.id);
  let base = if selected {
    picker::selected(theme)
  } else if index % 2 == 1 {
    Style::new().fg(theme.foreground)
  } else {
    Style::new().fg(theme.foreground).bg(theme.surface)
  };
  let show_icons = state
    .settings
    .as_ref()
    .is_none_or(|settings| settings.show_icons);
  let marker = if selected && state.focus == Focus::List {
    " › "
  } else {
    "   "
  };
  // The glyph is followed by spaces, which Kitty lets a wide icon overflow into.
  let lead = if show_icons {
    format!("{marker} {}   ", glyph(entry))
  } else {
    marker.to_owned()
  };
  let room = usize::from(row.width.saturating_sub(MARK_WIDTH)).saturating_sub(display_width(&lead));
  let title = ellipsize(&entry.title, room);
  let mut spans = vec![Span::raw(lead)];
  if !state.submenu && state.category.is_empty() {
    let category = format!("  {}", category_label(lang, &entry.category));
    let category = ellipsize(&category, room.saturating_sub(display_width(&title)));
    let style = if selected {
      Style::new()
    } else {
      Style::new().fg(theme.muted)
    };
    spans.extend([Span::raw(title), Span::styled(category, style)]);
  } else {
    spans.push(Span::raw(title));
  }
  frame.render_widget(Paragraph::new(Line::from(spans)).style(base), row);

  let favorite = is_favorite(state, entry);
  let mark_style = match (selected, favorite) {
    (true, _) => base,
    (false, true) => base.fg(theme.warning),
    (false, false) => base.fg(theme.muted),
  };
  let mark = format!(" {}", favorite_glyph(favorite));
  frame.render_widget(Paragraph::new(mark).style(mark_style), mark_area(row));
}

fn mark_area(row: Rect) -> Rect {
  let width = MARK_WIDTH.min(row.width);
  Rect::new(row.right() - width, row.y, width, 1)
}

pub(super) fn is_favorite(state: &State, entry: &Entry) -> bool {
  state
    .settings
    .as_ref()
    .is_some_and(|settings| settings.favorites.contains(&entry.id))
}

pub(super) fn favorite_glyph(favorite: bool) -> &'static str {
  if favorite {
    icons::STAR
  } else {
    icons::STAR_OUTLINE
  }
}

/// Moves the previous scroll position only as far as the selection requires,
/// without leaving empty rows below the last entry.
fn first_visible(previous: usize, selected: Option<usize>, visible: usize, total: usize) -> usize {
  let mut first = previous;
  if let Some(selected) = selected {
    first = first.clamp((selected + 1).saturating_sub(visible), selected);
  }
  first.min(total.saturating_sub(visible))
}

/// Range of visible entries and their total, such as `1–8 / 100`.
fn counter(first: usize, visible: usize, total: usize) -> String {
  if total == 0 {
    return String::new();
  }
  let last = (first + visible).min(total);
  format!(" {}–{last} / {total} ", first + 1)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn list_scrolls_only_when_the_selection_leaves_it() {
    assert_eq!(first_visible(0, Some(7), 8, 100), 0);
    assert_eq!(first_visible(0, Some(8), 8, 100), 1);
    assert_eq!(first_visible(5, Some(6), 8, 100), 5);
    assert_eq!(first_visible(5, Some(2), 8, 100), 2);
    assert_eq!(first_visible(90, Some(0), 8, 3), 0);
    assert_eq!(first_visible(4, None, 8, 0), 0);
  }

  #[test]
  fn counter_shows_the_visible_range() {
    assert_eq!(counter(0, 8, 100), " 1–8 / 100 ");
    assert_eq!(counter(92, 8, 100), " 93–100 / 100 ");
    assert_eq!(counter(0, 8, 3), " 1–3 / 3 ");
    assert_eq!(counter(0, 8, 0), "");
  }
}
