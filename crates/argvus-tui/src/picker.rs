//! Themed layout for keyboard-driven desktop pickers.
use crate::text::display_width;
use argvus_theme::Theme;
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Rect},
  style::{Color, Style},
  text::{Line, Span},
  widgets::{Block, BorderType, List, ListState, Padding, Paragraph, Wrap},
};

pub struct PickerLayout {
  pub controls: Rect,
  pub results: Rect,
  pub preview: Rect,
  pub footer: Rect,
}

pub fn accent(theme: &Theme) -> Style {
  Style::new().fg(theme.accent).bold()
}

pub fn selected(theme: &Theme) -> Style {
  Style::new()
    .fg(theme.selected_foreground)
    .bg(theme.selected_background)
    .bold()
}

/// Panel with a one-cell inner margin, shared by results and preview. Its
/// corners follow the desktop: square in Sticky mode or with rounding off.
fn panel(theme: &Theme) -> Block<'static> {
  let corners = if theme.rounded_corners {
    BorderType::Rounded
  } else {
    BorderType::Plain
  };
  Block::bordered()
    .border_type(corners)
    .border_style(Style::new().fg(theme.border))
    .padding(Padding::horizontal(1))
}

pub fn layout(
  frame: &mut Frame,
  theme: &Theme,
  title: &str,
  controls_height: u16,
  too_small: &str,
) -> Option<PickerLayout> {
  let area = frame.area();
  layout_in(frame, area, theme, title, controls_height, too_small)
}

/// Like [`layout`], inside `area` instead of the whole frame.
pub fn layout_in(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  title: &str,
  controls_height: u16,
  too_small: &str,
) -> Option<PickerLayout> {
  let footer_height = if area.height >= 16 { 3 } else { 2 };
  layout_with_footer(
    frame,
    area,
    theme,
    title,
    controls_height,
    footer_height,
    too_small,
  )
}

/// Like [`layout_in`], with a footer of `footer_height` rows. See
/// [`spaced_footer_height`].
pub fn layout_with_footer(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  title: &str,
  controls_height: u16,
  footer_height: u16,
  too_small: &str,
) -> Option<PickerLayout> {
  let base = Style::new().bg(theme.background).fg(theme.foreground);
  if area.width < 28 || area.height < 12 {
    frame.render_widget(
      Paragraph::new(too_small)
        .style(base)
        .wrap(Wrap { trim: true }),
      area,
    );
    return None;
  }
  // Kitty supplies the themed default background and the compositor draws
  // the window frame. Leave default-background cells translucent.
  let background = if theme.high_contrast {
    base
  } else {
    Style::new().fg(theme.foreground)
  };
  frame.render_widget(Block::new().style(background), area);
  let inner = area.inner(Margin::new(1, u16::from(area.height >= 19)));
  // Breathing rows separate the controls from the grid and the grid from the
  // key hints. They are dropped on very short terminals to keep the grid usable.
  let breathing_row = u16::from(area.height >= 16);
  let [header, controls, _, body, _, footer] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(controls_height),
    Constraint::Length(breathing_row),
    Constraint::Min(3),
    Constraint::Length(breathing_row),
    Constraint::Length(footer_height),
  ])
  .areas(inner);
  let title = title.strip_prefix("ARGVUS ").unwrap_or(title);
  crate::chrome::draw_live_header(frame, header, theme, title, None);
  let [results, preview] = if body.width >= 76 {
    Layout::horizontal([Constraint::Fill(3), Constraint::Fill(2)])
      .spacing(1)
      .areas(body)
  } else {
    Layout::vertical([
      Constraint::Min(2),
      Constraint::Length(if body.height >= 7 { 3 } else { 1 }),
    ])
    .areas(body)
  };
  Some(PickerLayout {
    controls,
    results,
    preview,
    footer,
  })
}

/// Fill of a floating panel: the theme background, one step away in the blue
/// channel. Kitty treats a cell painted with its own default background color
/// as default background and gives it the backdrop opacity, so the panel needs
/// a color it can tell apart (see `transparent_background_colors`). One step is
/// not visible.
pub fn floating_panel_fill(theme: &Theme) -> Color {
  match theme.background {
    Color::Rgb(red, green, blue) => {
      Color::Rgb(red, green, if blue < u8::MAX { blue + 1 } else { blue - 1 })
    }
    other => other,
  }
}

/// Draws the bordered panel of a picker that floats over a translucent backdrop.
/// The fill is explicit, so Kitty gives it the panel opacity instead of the
/// backdrop one. Returns the interior.
pub fn floating_panel(frame: &mut Frame, area: Rect, theme: &Theme) -> Rect {
  let corners = if theme.rounded_corners {
    BorderType::Rounded
  } else {
    BorderType::Plain
  };
  let block = Block::bordered()
    .border_type(corners)
    .border_style(Style::new().fg(theme.border))
    .style(
      Style::new()
        .bg(floating_panel_fill(theme))
        .fg(theme.foreground),
    );
  let inner = block.inner(area);
  frame.render_widget(block, area);
  inner
}

pub fn search<'a>(theme: &Theme, label: &'a str, query: &'a str) -> Line<'a> {
  let mut spans = vec![Span::styled("› ", accent(theme))];
  if query.is_empty() {
    spans.push(Span::styled(label, Style::new().fg(theme.muted)));
  } else {
    spans.push(Span::styled(
      query,
      Style::new().fg(theme.foreground).bold(),
    ));
  }
  spans.push(Span::styled("▏", accent(theme)));
  Line::from(spans)
}

/// Category tabs on one line; the active label is drawn as a filled pill.
pub fn tabs(
  theme: &Theme,
  labels: impl IntoIterator<Item = String>,
  active: usize,
) -> Line<'static> {
  let mut spans = Vec::new();
  for (index, label) in labels.into_iter().enumerate() {
    if index > 0 {
      spans.push(Span::raw("  "));
    }
    let style = if index == active {
      selected(theme)
    } else {
      Style::new().fg(theme.muted)
    };
    spans.push(Span::styled(format!(" {label} "), style));
  }
  Line::from(spans)
}

pub fn results<'a>(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  rows: impl IntoIterator<Item = Line<'a>>,
  index: Option<usize>,
) {
  results_titled(frame, area, theme, rows, index, String::new());
}

/// Like [`results`], with a counter such as `3 / 12` shown on the bottom edge.
pub fn results_titled<'a>(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  rows: impl IntoIterator<Item = Line<'a>>,
  index: Option<usize>,
  counter: String,
) {
  let mut block = panel(theme);
  if !counter.is_empty() {
    block = block.title_bottom(
      Line::from(Span::styled(counter, Style::new().fg(theme.muted))).right_aligned(),
    );
  }
  let list = List::new(rows)
    .block(block)
    .highlight_symbol("› ")
    .highlight_style(selected(theme));
  frame.render_stateful_widget(list, area, &mut ListState::default().with_selected(index));
}

pub fn preview(frame: &mut Frame, area: Rect, theme: &Theme, text: Vec<Line<'_>>) {
  let paragraph = Paragraph::new(text)
    .style(Style::new().fg(theme.foreground))
    .wrap(Wrap { trim: false });
  if area.height <= 2 {
    frame.render_widget(
      paragraph.style(Style::new().bg(theme.surface).fg(theme.foreground)),
      area,
    );
    return;
  }
  // The surface fills the whole interior of the border, padding included, so
  // the background meets the border; the border itself and the area outside
  // the box keep the default background, like the results list.
  let block = panel(theme);
  let text_area = block.inner(area);
  frame.render_widget(
    Block::new().style(Style::new().bg(theme.surface)),
    area.inner(Margin::new(1, 1)),
  );
  frame.render_widget(block, area);
  frame.render_widget(paragraph, text_area);
}

/// Key hints as keycaps (`Enter`) followed by their label; empty labels are omitted.
pub fn footer(frame: &mut Frame, area: Rect, theme: &Theme, actions: &[(&str, &str)]) {
  let mut spans = Vec::new();
  let muted = Style::new().fg(theme.muted);
  let keycap = Style::new().fg(theme.accent).bg(theme.surface).bold();
  for (key, label) in actions {
    if !spans.is_empty() {
      spans.push(Span::styled("  ", muted));
    }
    spans.push(Span::styled(format!(" {key} "), keycap));
    if !label.is_empty() {
      spans.push(Span::styled(format!(" {label}"), muted));
    }
  }
  frame.render_widget(
    Paragraph::new(Line::from(spans)).wrap(Wrap { trim: true }),
    area,
  );
}

/// Columns between two key hints of a row.
const HINT_GAP: u16 = 2;

/// The place of every hint inside `width` columns: its row, column and width.
/// A key and its label are never separated.
fn place_hints(hints: &[(&str, &str)], width: u16) -> Vec<(u16, u16, u16)> {
  let (mut row, mut column) = (0, 0_u16);
  hints
    .iter()
    .map(|(key, label)| {
      let label_width = match display_width(label) {
        0 => 0,
        label => label + 1,
      };
      let hint = u16::try_from(display_width(key) + 2 + label_width).unwrap_or(u16::MAX);
      if column > 0 && column.saturating_add(hint) > width {
        row += 1;
        column = 0;
      }
      let place = (row, column, hint);
      column = column.saturating_add(hint).saturating_add(HINT_GAP);
      place
    })
    .collect()
}

/// Rows that [`spaced_footer`] needs for `hints` in `width` columns.
pub fn spaced_footer_height(hints: &[(&str, &str)], width: u16) -> u16 {
  let last = place_hints(hints, width).last().map_or(0, |(row, ..)| *row);
  last * 2 + 1
}

/// Key hints like [`footer`], with an empty row between two rows: without it
/// the backgrounds of the keys touch. A short `area` drops the empty rows.
/// Returns where each hint is, for the mouse; a hint without room has no area.
pub fn spaced_footer(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  hints: &[(&str, &str)],
) -> Vec<Rect> {
  let muted = Style::new().fg(theme.muted);
  let keycap = Style::new().fg(theme.accent).bg(theme.surface).bold();
  let step = if spaced_footer_height(hints, area.width) <= area.height {
    2
  } else {
    1
  };
  let places = place_hints(hints, area.width);
  hints
    .iter()
    .zip(places)
    .map(|((key, label), (row, column, width))| {
      let place = Rect::new(
        area.x.saturating_add(column),
        area.y.saturating_add(row * step),
        width,
        1,
      )
      .intersection(area);
      let mut spans = vec![Span::styled(format!(" {key} "), keycap)];
      if !label.is_empty() {
        spans.push(Span::styled(format!(" {label}"), muted));
      }
      frame.render_widget(Line::from(spans), place);
      place
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn spaced_footer_separates_its_rows_and_keeps_hints_whole() {
    let theme = argvus_theme::Theme::load_for_theme_name("argvus-dark");
    let hints = [("Enter", "Open"), ("Del", "Trash"), ("Esc", "")];
    // " Enter  Open" and " Del  Trash" take 12 and 11 columns.
    assert_eq!(spaced_footer_height(&hints, 40), 1);
    assert_eq!(spaced_footer_height(&hints, 20), 3);
    for (height, second_row) in [(3, 2), (2, 1)] {
      let mut terminal = Terminal::new(TestBackend::new(20, height)).unwrap();
      let mut places = Vec::new();
      terminal
        .draw(|frame| places = spaced_footer(frame, frame.area(), &theme, &hints))
        .unwrap();
      assert_eq!(places[0], Rect::new(0, 0, 12, 1));
      assert_eq!(places[1], Rect::new(0, second_row, 11, 1));
      assert_eq!(places[2], Rect::new(13, second_row, 5, 1));
      let buffer = terminal.backend().buffer();
      assert_eq!(buffer[(0, second_row)].bg, theme.surface);
      assert_eq!(buffer[(1, second_row)].symbol(), "D");
    }
  }

  #[test]
  fn floating_panel_fill_differs_from_the_background_by_one_step() {
    let mut theme = argvus_theme::Theme::load_for_theme_name("argvus-dark");
    theme.background = ratatui::style::Color::Rgb(0x11, 0x13, 0x16);
    assert_eq!(
      super::floating_panel_fill(&theme),
      ratatui::style::Color::Rgb(0x11, 0x13, 0x17)
    );
    theme.background = ratatui::style::Color::Rgb(0xff, 0xff, 0xff);
    assert_eq!(
      super::floating_panel_fill(&theme),
      ratatui::style::Color::Rgb(0xff, 0xff, 0xfe)
    );
  }

  use super::*;
  use ratatui::{Terminal, backend::TestBackend};

  #[test]
  fn picker_adapts_its_panels_and_applies_theme_colors() {
    for (width, height) in [(20, 6), (42, 16), (92, 24)] {
      for (name, color) in [("argvus-dark", "#3070c0"), ("argvus-light", "#763020")] {
        let theme = Theme::load_for_theme_name_and_accent(name, Some(color));
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let mut shown = None;
        terminal
          .draw(|frame| {
            if let Some(view) = layout(frame, &theme, "ARGVUS Emoji", 3, "Too small") {
              results(frame, view.results, &theme, [Line::from("Emoji")], Some(0));
              preview(frame, view.preview, &theme, vec![Line::from("Preview")]);
              shown = Some((view.results, view.preview));
            }
          })
          .unwrap();
        let buffer = terminal.backend().buffer();
        if let Some((results, preview)) = shown {
          let header_y = u16::from(height >= 19);
          assert_eq!(buffer[(3, header_y)].symbol(), "A");
          assert_eq!(buffer[(3, header_y)].bg, theme.accent);
          assert_eq!(buffer[(12, header_y)].symbol(), "E");
          assert_eq!(buffer[(12, header_y)].fg, theme.foreground);
          assert_eq!(buffer[(0, header_y)].bg, ratatui::style::Color::Reset);
          // Border at x, padding at x + 1, highlighted content from x + 2.
          assert_eq!(
            buffer[(results.x + 2, results.y + 1)].bg,
            theme.selected_background
          );
          if preview.height > 2 {
            // Border stays on the default background; the fill meets it,
            // padding column included.
            assert_ne!(buffer[(preview.x, preview.y)].bg, theme.surface);
            assert_eq!(buffer[(preview.x + 1, preview.y + 1)].bg, theme.surface);
            assert_eq!(
              buffer[(preview.x + preview.width - 2, preview.y + 1)].bg,
              theme.surface
            );
          } else {
            assert_eq!(buffer[(preview.x, preview.y)].bg, theme.surface);
          }
          assert_eq!(results.y == preview.y, width >= 80);
          if width >= 80 && height >= 16 {
            // The row under the grid is the breathing row before the key hints.
            assert_eq!(
              buffer[(results.x, results.y + results.height)].symbol(),
              " "
            );
          }
        } else {
          assert_eq!(buffer[(0, 0)].symbol(), "T");
        }
      }
    }
  }

  #[test]
  fn tabs_fill_only_the_active_category() {
    let theme = Theme::load_for_theme_name_and_accent("argvus-dark", Some("#3070c0"));
    let mut terminal = Terminal::new(TestBackend::new(40, 1)).unwrap();
    terminal
      .draw(|frame| {
        let line = tabs(&theme, ["All".to_owned(), "Apps".to_owned()], 1);
        frame.render_widget(Paragraph::new(line), frame.area());
      })
      .unwrap();
    let buffer = terminal.backend().buffer();
    // " All " occupies columns 0..5, two spaces follow, then " Apps " starts at 7.
    assert_eq!(buffer[(1, 0)].bg, ratatui::style::Color::Reset);
    assert_eq!(buffer[(8, 0)].symbol(), "A");
    assert_eq!(buffer[(8, 0)].bg, theme.selected_background);
  }

  #[test]
  fn panel_corners_follow_the_desktop_rounding() {
    for (rounded_corners, corner) in [(false, "┌"), (true, "╭")] {
      let mut theme = Theme::load_for_theme_name_and_accent("argvus-dark", Some("#3070c0"));
      theme.rounded_corners = rounded_corners;
      let mut terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
      terminal
        .draw(|frame| preview(frame, frame.area(), &theme, vec![Line::from("Text")]))
        .unwrap();
      assert_eq!(terminal.backend().buffer()[(0, 0)].symbol(), corner);
    }
  }
}
