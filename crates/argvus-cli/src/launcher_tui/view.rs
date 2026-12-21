use super::State;
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::picker;
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Rect},
  style::Style,
  text::{Line, Span},
  widgets::Paragraph,
};

/// Size of the Launcher panel in cells.
const PANEL_WIDTH: u16 = 115;
const PANEL_HEIGHT: u16 = 25;
/// Smallest frame that still gets a floating panel; below it the panel fills
/// the frame, like any other picker.
const MIN_FRAME: (u16, u16) = (28, 12);

/// Where the panel sits in a frame: centered horizontally, with a third of the
/// free vertical space above it. The window covers the monitor, so the rest is
/// the blurred backdrop.
pub(super) fn panel_area(frame: Rect) -> Rect {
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

pub(super) fn draw(
  frame: &mut Frame,
  theme: &Theme,
  state: &State,
  lang: Lang,
  hints: Lang,
  settings: Lang,
) {
  // Four rows: gap, search, gap, category tabs. The gaps keep the search
  // field from touching the tabs or the list.
  let area = panel_area(frame.area());
  let interior = if area == frame.area() {
    area
  } else {
    picker::floating_panel(frame, area, theme)
  };
  let Some(view) = picker::layout_in(
    frame,
    interior,
    theme,
    tr(lang, "universal.grid_title"),
    4,
    tr(settings, "control_center.terminal_window_is_too_small"),
  ) else {
    return;
  };
  let [_, search, _, tabs] = Layout::vertical([Constraint::Length(1); 4]).areas(view.controls);
  frame.render_widget(
    Paragraph::new(picker::search(
      theme,
      tr(lang, "universal.placeholder"),
      &state.query,
    ))
    .style(Style::new().bg(theme.surface)),
    search,
  );
  let (labels, active) = if state.submenu {
    (vec![tr(lang, "universal.choose_device").to_string()], 0)
  } else {
    let categories = state.categories();
    let active = categories
      .iter()
      .position(|category| *category == state.category)
      .unwrap_or(0);
    let labels = categories
      .iter()
      .map(|category| category_label(lang, category))
      .collect::<Vec<_>>();
    (labels, active)
  };
  frame.render_widget(Paragraph::new(picker::tabs(theme, labels, active)), tabs);

  let index = state.index();
  let showing_all = !state.submenu && state.category.is_empty();
  let rows = state.entries.iter().map(|entry| {
    let favorite = state
      .settings
      .as_ref()
      .is_some_and(|settings| settings.favorites.contains(&entry.id));
    let mut spans = vec![
      Span::styled(
        if favorite { "★ " } else { "  " },
        Style::new().fg(if favorite { theme.warning } else { theme.muted }),
      ),
      Span::raw(entry.title.as_str()),
    ];
    if showing_all {
      spans.push(Span::styled(
        format!("  {}", category_label(lang, &entry.category)),
        Style::new().fg(theme.muted),
      ));
    }
    Line::from(spans)
  });
  let counter = index
    .map(|index| format!(" {} / {} ", index + 1, state.entries.len()))
    .unwrap_or_default();
  picker::results_titled(frame, view.results, theme, rows, index, counter);

  let mut detail = Vec::new();
  if !state.status.is_empty() {
    detail.push(Line::styled(
      state.status.as_str(),
      Style::new().fg(theme.error),
    ));
  }
  if state.settings.is_none() || state.shown_sequence != state.sequence || state.activating {
    detail.push(Line::styled(
      tr(lang, "universal.loading"),
      Style::new().fg(theme.muted),
    ));
  } else if let Some(entry) = index.and_then(|index| state.entries.get(index)) {
    detail.push(Line::styled(entry.title.as_str(), picker::accent(theme)));
    if !state.submenu {
      detail.push(Line::from(Span::styled(
        format!(" {} ", category_label(lang, &entry.category)),
        Style::new()
          .fg(theme.selected_foreground)
          .bg(theme.accent)
          .bold(),
      )));
    }
    if !entry.description.is_empty() {
      detail.push(Line::default());
      detail.push(Line::from(entry.description.as_str()));
    }
  } else {
    detail.push(Line::styled(
      tr(lang, "universal.empty"),
      Style::new().fg(theme.muted),
    ));
  }
  picker::preview(frame, view.preview, theme, detail);
  let actions = [
    (
      if state.submenu {
        "↑↓"
      } else {
        "↑↓/Tab"
      },
      tr(hints, "navigate"),
    ),
    ("Enter", tr(settings, "control_center.hint.open")),
    ("Ctrl+F", tr(lang, "universal.favorite")),
    ("Ctrl+S", tr(lang, "universal.configure")),
    (
      "Esc",
      if state.submenu {
        tr(settings, "control_center.hint.back")
      } else {
        tr(hints, "close")
      },
    ),
  ];
  picker::footer(frame, view.footer, theme, &actions);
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
mod tests {
  use super::*;
  use ratatui::{Terminal, backend::TestBackend};

  #[test]
  fn search_field_keeps_a_gap_above_and_below_the_category_tabs() {
    let theme = Theme::load_for_theme_name_and_accent("argvus-dark", Some("#3070c0"));
    let lang = Lang::for_domain("en-US", "launcher");
    let state = State::new();
    let mut terminal = Terminal::new(TestBackend::new(92, 24)).unwrap();
    terminal
      .draw(|frame| draw(frame, &theme, &state, lang, lang, lang))
      .unwrap();
    let buffer = terminal.backend().buffer();
    // Inside the panel border, the header takes two rows; then come the gap,
    // the search field, a gap and the category tabs.
    let panel = panel_area(Rect::new(0, 0, 92, 24));
    let (x, top) = (panel.x + 2, panel.y + 2);
    assert_eq!(buffer[(x, top + 3)].symbol(), "›");
    assert_eq!(buffer[(x, top + 2)].symbol(), " ");
    assert_eq!(buffer[(x, top + 4)].symbol(), " ");
    assert_eq!(buffer[(x, top + 5)].bg, theme.selected_background);
  }

  #[test]
  fn panel_is_centered_with_a_third_of_the_free_height_above() {
    let panel = panel_area(Rect::new(0, 0, 240, 70));
    assert_eq!((panel.width, panel.height), (115, 25));
    assert_eq!(panel.x, (240 - 115) / 2);
    assert_eq!(panel.y, (70 - 25) / 3);
  }

  #[test]
  fn panel_shrinks_with_the_frame_and_fills_a_tiny_one() {
    let panel = panel_area(Rect::new(0, 0, 60, 20));
    assert_eq!(
      (panel.x, panel.y, panel.width, panel.height),
      (1, 0, 58, 18)
    );
    let tiny = Rect::new(0, 0, 20, 8);
    assert_eq!(panel_area(tiny), tiny);
  }

  #[test]
  fn backdrop_cells_keep_the_default_background() {
    let theme = Theme::load_for_theme_name_and_accent("argvus-dark", Some("#3070c0"));
    let lang = Lang::for_domain("en-US", "launcher");
    let state = State::new();
    let mut terminal = Terminal::new(TestBackend::new(140, 40)).unwrap();
    terminal
      .draw(|frame| draw(frame, &theme, &state, lang, lang, lang))
      .unwrap();
    let buffer = terminal.backend().buffer();
    let panel = panel_area(Rect::new(0, 0, 140, 40));
    assert_eq!(buffer[(0, 0)].bg, ratatui::style::Color::Reset);
    let corner = if theme.rounded_corners { "╭" } else { "┌" };
    assert_eq!(buffer[(panel.x, panel.y)].symbol(), corner);
    assert_eq!(
      buffer[(panel.x + 2, panel.y + 1)].bg,
      picker::floating_panel_fill(&theme)
    );
    assert_ne!(picker::floating_panel_fill(&theme), theme.background);
  }
}
