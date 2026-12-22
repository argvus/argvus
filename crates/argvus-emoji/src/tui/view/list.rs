//! List of emojis: one striped row per result with its favorite mark.
use super::{Focus, Regions, State, Target, focus_color, titled_panel};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  icons, picker,
  text::{display_width, ellipsize, pad_to_width},
};
use ratatui::{
  Frame,
  layout::{Margin, Rect},
  style::Style,
  text::Line,
  widgets::Paragraph,
};

/// Columns of the favorite mark: the glyph and the space around it.
const MARK_WIDTH: u16 = 4;
/// Columns of an emoji; some symbols are drawn in only one.
const EMOJI_WIDTH: usize = 2;

pub(super) fn draw(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  lang: Lang,
  regions: &mut Regions,
) {
  let color = focus_color(theme, state.focus == Focus::List);
  let rows = titled_panel(frame, area, theme, tr(lang, "emojis"), color);
  if state.results.is_empty() {
    let message = Line::styled(tr(lang, "empty"), Style::new().fg(theme.muted));
    frame.render_widget(message, rows.inner(Margin::new(1, 0)));
    return;
  }
  let visible = usize::from(rows.height);
  let first = first_visible(state.scroll, state.index, visible, state.results.len());
  regions.scroll = first;
  regions.list = rows;
  let last = (first + visible).min(state.results.len());
  for (index, row) in (first..last).zip(rows.rows()) {
    draw_row(frame, row, theme, state, index);
    regions
      .targets
      .push((mark_area(row), Target::RowFavorite(index)));
    regions.targets.push((row, Target::Row(index)));
  }
}

fn draw_row(frame: &mut Frame, row: Rect, theme: &Theme, state: &State, index: usize) {
  let emoji = &state.items[state.results[index]];
  let selected = index == state.index;
  let base = if selected {
    picker::selected(theme)
  } else if index % 2 == 1 {
    Style::new().fg(theme.foreground)
  } else {
    Style::new().fg(theme.foreground).bg(theme.surface)
  };
  let marker = if selected { " › " } else { "   " };
  let glyph = pad_to_width(&emoji.sequence, EMOJI_WIDTH);
  let lead = format!("{marker}{glyph}  ");
  let room = usize::from(row.width.saturating_sub(MARK_WIDTH)).saturating_sub(display_width(&lead));
  let text = format!("{lead}{}", ellipsize(&emoji.name, room));
  frame.render_widget(Paragraph::new(text).style(base), row);

  // The mark of the selected row follows the chosen skin tone, like the button.
  let marked = if selected {
    state.choice().unwrap_or(emoji)
  } else {
    emoji
  };
  let favorite = state.is_favorite(marked);
  if selected || favorite {
    let style = if selected {
      base
    } else {
      base.fg(theme.warning)
    };
    let mark = format!(" {}", favorite_glyph(favorite));
    frame.render_widget(Paragraph::new(mark).style(style), mark_area(row));
  }
}

fn mark_area(row: Rect) -> Rect {
  let width = MARK_WIDTH.min(row.width);
  Rect::new(row.right() - width, row.y, width, 1)
}

pub(super) fn favorite_glyph(favorite: bool) -> &'static str {
  if favorite {
    icons::STAR
  } else {
    icons::STAR_OUTLINE
  }
}

/// Moves the previous scroll position only as far as the selection requires,
/// without leaving empty rows below the last result.
fn first_visible(previous: usize, selected: usize, visible: usize, total: usize) -> usize {
  previous
    .clamp((selected + 1).saturating_sub(visible), selected)
    .min(total.saturating_sub(visible))
}

#[cfg(test)]
mod tests {
  use super::first_visible;

  #[test]
  fn list_scrolls_only_when_the_selection_leaves_it() {
    assert_eq!(first_visible(0, 7, 8, 100), 0);
    assert_eq!(first_visible(0, 8, 8, 100), 1);
    assert_eq!(first_visible(5, 6, 8, 100), 5);
    assert_eq!(first_visible(5, 2, 8, 100), 2);
    assert_eq!(first_visible(90, 0, 8, 3), 0);
  }
}
