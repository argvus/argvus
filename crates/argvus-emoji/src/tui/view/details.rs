//! Details of the selected emoji and its actions.
use super::{Focus, Regions, State, Target, focus_color, list, outline, titled_panel};
use crate::catalog::Emoji;
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  picker,
  text::{display_width, ellipsize, wrap_words},
};
use ratatui::{
  Frame,
  layout::{Margin, Rect},
  style::Style,
  text::{Line, Span},
  widgets::Paragraph,
};

/// Interior height from which the buttons get a frame.
const ROWS_WITH_FRAMED_BUTTONS: u16 = 8;
/// Interior height from which the buttons fit below the text.
const ROWS_WITH_BUTTONS: u16 = 5;
/// Interior height from which the heading is separated from the fields.
const SPACED_ROWS: u16 = 10;
const BUTTON_GAP: u16 = 1;

struct Button {
  target: Target,
  /// Icon with the space after it; left out when the buttons do not fit.
  icon: String,
  label: &'static str,
}

pub(super) fn draw(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  lang: Lang,
  regions: &mut Regions,
) {
  let interior = if area.height >= 3 {
    let color = focus_color(theme, state.focus != Focus::List);
    titled_panel(frame, area, theme, tr(lang, "details"), color)
  } else {
    area
  };
  let mut text = interior.inner(Margin::new(1, 0));
  let spaced = text.height >= SPACED_ROWS;
  let choice = state.choice();
  if choice.is_some() && text.height >= ROWS_WITH_BUTTONS {
    let framed = text.height >= ROWS_WITH_FRAMED_BUTTONS;
    let height = if framed { 3 } else { 1 };
    text.height -= height;
    let row = Rect::new(text.x, text.bottom(), text.width, height);
    draw_buttons(frame, row, theme, state, lang, regions);
  }
  draw_status(frame, &mut text, theme, state, lang);
  if let Some(emoji) = choice {
    let mut lines = vec![heading(theme, state, emoji, usize::from(text.width))];
    if spaced {
      lines.push(Line::default());
    }
    lines.extend(fields(theme, lang, emoji, text, lines.len()));
    frame.render_widget(Paragraph::new(lines), text);
  }
}

/// Shows the status at the bottom of the text and takes its rows from it.
fn draw_status(frame: &mut Frame, text: &mut Rect, theme: &Theme, state: &State, lang: Lang) {
  if state.status.is_empty() {
    return;
  }
  let color = if matches!(state.status, "favorite_added" | "favorite_removed") {
    theme.success
  } else {
    theme.error
  };
  let lines = wrap_words(tr(lang, state.status), usize::from(text.width));
  let height = u16::try_from(lines.len())
    .unwrap_or(u16::MAX)
    .min(text.height);
  text.height -= height;
  let area = Rect::new(text.x, text.bottom(), text.width, height);
  let lines: Vec<_> = lines.into_iter().map(Line::from).collect();
  frame.render_widget(Paragraph::new(lines).style(Style::new().fg(color)), area);
}

/// The emoji, its name and, when it has skin tones, which one is chosen.
fn heading(theme: &Theme, state: &State, emoji: &Emoji, width: usize) -> Line<'static> {
  let tones = state.variants.len();
  let counter = if tones > 1 {
    format!("  {}/{tones}", state.variant.min(tones - 1) + 1)
  } else {
    String::new()
  };
  let lead = format!("{}  ", emoji.sequence);
  let room = width.saturating_sub(display_width(&lead) + display_width(&counter));
  Line::from(vec![
    Span::styled(
      format!("{lead}{}", ellipsize(&emoji.name, room)),
      picker::accent(theme),
    ),
    Span::styled(counter, Style::new().fg(theme.muted)),
  ])
}

/// Labeled values below the first `used` rows of `area`. A value that does not
/// fit in the rows left ends in an ellipsis.
fn fields(theme: &Theme, lang: Lang, emoji: &Emoji, area: Rect, used: usize) -> Vec<Line<'static>> {
  let fields = [
    (tr(lang, "unicode"), emoji.unicode.as_str()),
    (tr(lang, "category"), tr(lang, emoji.category)),
    (tr(lang, "keywords"), emoji.keywords.as_str()),
  ];
  let label_width = fields
    .iter()
    .map(|(label, _)| display_width(label))
    .max()
    .unwrap_or(0)
    + 2;
  let width = usize::from(area.width).saturating_sub(label_width).max(1);
  let rows = usize::from(area.height).saturating_sub(used);
  let mut lines = Vec::new();
  for (index, (label, value)) in fields.into_iter().enumerate() {
    // Each of the fields below keeps at least one row.
    let below = fields.len() - index - 1;
    let room = rows.saturating_sub(lines.len() + below);
    let mut values = wrap_words(value, width);
    if values.len() > room {
      values.truncate(room);
      if let Some(last) = values.last_mut() {
        *last = ellipsize(&format!("{last} …"), width);
      }
    }
    for (row, value) in values.into_iter().enumerate() {
      let label = if row == 0 { label } else { "" };
      let padding = " ".repeat(label_width - display_width(label));
      lines.push(Line::from(vec![
        Span::styled(format!("{label}{padding}"), Style::new().fg(theme.muted)),
        Span::styled(value, Style::new().fg(theme.foreground)),
      ]));
    }
  }
  lines
}

/// Widths of buttons that share `room` columns, or `None` if a label would be
/// cut. The columns left over are divided between them.
fn button_widths(labels: &[String], room: u16) -> Option<Vec<u16>> {
  let count = u16::try_from(labels.len())
    .ok()
    .filter(|count| *count > 0)?;
  let widths: Vec<u16> = labels
    .iter()
    .map(|label| u16::try_from(display_width(label) + 2).unwrap_or(u16::MAX))
    .collect();
  let used = widths.iter().fold(BUTTON_GAP * (count - 1), |sum, width| {
    sum.saturating_add(*width)
  });
  let free = room.checked_sub(used)?;
  let share = |index: u16| free / count + u16::from(index < free % count);
  Some(
    (0..count)
      .zip(widths)
      .map(|(index, width)| width + share(index))
      .collect(),
  )
}

fn draw_buttons(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  lang: Lang,
  regions: &mut Regions,
) {
  let favorite = state.choice().is_some_and(|emoji| state.is_favorite(emoji));
  let buttons = [
    Button {
      target: Target::Insert,
      icon: "↵ ".to_owned(),
      label: tr(lang, "insert"),
    },
    Button {
      target: Target::Copy,
      icon: String::new(),
      label: tr(lang, "copy"),
    },
    Button {
      target: Target::Favorite,
      // Kitty lets the wide glyph overflow into the first space.
      icon: format!("{}  ", list::favorite_glyph(favorite)),
      label: tr(lang, "favorite"),
    },
  ];
  let full = buttons
    .each_ref()
    .map(|button| format!("{}{}", button.icon, button.label));
  let short = buttons.each_ref().map(|button| button.label.to_owned());
  let equal = (area.width.saturating_sub(2 * BUTTON_GAP) / 3).max(1);
  let (labels, widths) = if let Some(widths) = button_widths(&full, area.width) {
    (full, widths)
  } else if let Some(widths) = button_widths(&short, area.width) {
    (short, widths)
  } else {
    (short, vec![equal; buttons.len()])
  };
  let mut left = area.x;
  for ((button, label), width) in buttons.iter().zip(labels).zip(widths) {
    let button_area = Rect::new(left, area.y, width, area.height).intersection(area);
    let filled = button.target == state.focus.enter_target();
    let focused = filled && state.focus != Focus::List;
    draw_button(frame, button_area, theme, &label, filled, focused);
    regions.targets.push((button_area, button.target));
    left = left.saturating_add(width + BUTTON_GAP);
  }
}

/// The button that Enter runs is `filled`; the others are outlined. The focused
/// one also gets the `› ‹` marks where they fit.
fn draw_button(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  label: &str,
  filled: bool,
  focused: bool,
) {
  let framed = area.height >= 3;
  let style = if filled {
    picker::selected(theme)
  } else if framed {
    Style::new().fg(theme.foreground)
  } else {
    Style::new().fg(theme.foreground).bg(theme.surface)
  };
  if framed && filled {
    // Half rows give the filled button the height of the outlined ones.
    let width = usize::from(area.width);
    let edge = Style::new().fg(theme.selected_background);
    let edges = vec![
      Line::styled("▄".repeat(width), edge),
      Line::default(),
      Line::styled("▀".repeat(width), edge),
    ];
    frame.render_widget(Paragraph::new(edges), area);
  } else if framed {
    frame.render_widget(outline(theme, theme.muted), area);
  }
  let mut row = Rect::new(area.x, area.y + area.height / 2, area.width, 1);
  if framed && !filled {
    row = row.inner(Margin::new(1, 0));
  }
  let room = usize::from(row.width);
  let marked = format!("› {label} ‹");
  let label = if focused && display_width(&marked) <= room {
    marked
  } else {
    ellipsize(label, room)
  };
  frame.render_widget(Paragraph::new(label).centered().style(style), row);
}

#[cfg(test)]
mod tests {
  use super::button_widths;

  #[test]
  fn buttons_share_the_free_columns_or_report_that_they_do_not_fit() {
    let labels = ["Insert", "Copy", "Favorite"].map(str::to_owned);
    // 8 + 6 + 10 columns and two gaps.
    assert_eq!(button_widths(&labels, 26), Some(vec![8, 6, 10]));
    assert_eq!(button_widths(&labels, 30), Some(vec![10, 7, 11]));
    assert_eq!(button_widths(&labels, 25), None);
  }
}
