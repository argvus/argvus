use super::State;
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::picker;
use ratatui::{
  Frame,
  style::Style,
  text::{Line, Span},
  widgets::Paragraph,
};

pub(super) fn draw(
  frame: &mut Frame,
  theme: &Theme,
  state: &State,
  lang: Lang,
  hints: Lang,
  settings: Lang,
) {
  let Some(view) = picker::layout(
    frame,
    theme,
    tr(lang, "universal.grid_title"),
    3,
    tr(settings, "control_center.terminal_window_is_too_small"),
  ) else {
    return;
  };
  let category = if state.submenu {
    tr(lang, "universal.choose_device")
  } else if state.category.is_empty() {
    tr(lang, "universal.all")
  } else {
    tr(lang, &format!("universal.source_{}", state.category))
  };
  frame.render_widget(
    Paragraph::new(vec![
      Line::default(),
      picker::search(theme, tr(lang, "universal.placeholder"), &state.query),
      Line::from(Span::styled(
        format!(" {category} "),
        picker::selected(theme),
      )),
    ]),
    view.controls,
  );
  let index = state.index();
  let rows = state.entries.iter().map(|entry| {
    let favorite = state
      .settings
      .as_ref()
      .is_some_and(|settings| settings.favorites.contains(&entry.id));
    Line::from(format!(
      "{} {}",
      if favorite { "★" } else { " " },
      entry.title
    ))
  });
  picker::results(frame, view.results, theme, rows, index);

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
    if !entry.description.is_empty() {
      detail.push(Line::from(entry.description.as_str()));
    }
    if !state.submenu {
      detail.push(Line::styled(
        tr(lang, &format!("universal.source_{}", entry.category)),
        Style::new().fg(theme.muted),
      ));
    }
  } else if detail.is_empty() {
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
