//! Layout and drawing of the terminal interface.
use super::{Action, Focus, FormFocus, FormPage, Page, Removal, State, Status};
use crate::{FIELDS, choice_label};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  confirm::{ConfirmDialog, draw_confirm},
  framed_picker::{
    BUTTON_GAP, ButtonLook, button_widths, draw_button, draw_header, draw_search, first_visible,
    separator, titled_panel,
  },
  icons, picker,
  text::{display_width, ellipsize, wrap_words},
};
use argvus_web_apps_core::{App, Icon};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Position, Rect},
  style::Style,
  text::{Line, Span},
  widgets::{Block, Paragraph, Wrap},
};

/// Smallest terminal, in columns and rows, that shows the interface.
const MIN_FRAME: (u16, u16) = (28, 12);
/// Rows from which the content keeps a margin above and below it.
const MARGIN_ROWS: u16 = 19;
/// Content rows from which the sections are separated by empty rows.
const SPACED_ROWS: u16 = 28;
/// Content rows from which the search field gets a caption and a frame.
const FRAMED_SEARCH_ROWS: u16 = 16;
/// Body width from which the details sit beside the list.
const SIDE_BY_SIDE_WIDTH: u16 = 76;
/// List rows from which the last one shows the position in the list.
const COUNTED_ROWS: u16 = 4;
/// List rows from which a line separates that position from the entries.
const SEPARATED_COUNT_ROWS: u16 = 9;
/// Panel rows from which its buttons get a frame.
const FRAMED_BUTTON_ROWS: u16 = 12;
/// Details rows from which the buttons fit below the name and the address.
const BUTTON_ROWS: u16 = 4;
/// Buttons side by side in the details.
const BUTTON_COLUMNS: usize = 2;
/// Rows of key hints at the bottom.
const MAX_HINT_ROWS: u16 = 2;
/// Rows the address may take in the details.
const URL_ROWS: usize = 3;

/// What reacts to a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
  Row(usize),
  Button(Action),
  Form(FormFocus),
}

/// Where the last frame drew what the pointer can reach.
#[derive(Default)]
pub(super) struct Regions {
  targets: Vec<(Rect, Target)>,
  /// Rows of the list, for the mouse wheel.
  pub list: Rect,
  /// First result shown by the list.
  pub scroll: usize,
}

impl Regions {
  pub(super) fn target(&self, position: Position) -> Option<Target> {
    self
      .targets
      .iter()
      .find(|(area, _)| area.contains(position))
      .map(|(_, target)| *target)
  }

  #[cfg(test)]
  pub(super) fn area_of(&self, target: Target) -> Option<Rect> {
    let found = self.targets.iter().find(|(_, other)| *other == target);
    found.map(|(area, _)| *area)
  }
}

/// Catalogs the interface takes its texts from.
#[derive(Clone, Copy)]
pub(super) struct Labels {
  web_apps: Lang,
  clipboard: Lang,
  launcher: Lang,
  settings: Lang,
}

impl Labels {
  pub(super) fn new(locale: &str, web_apps: Lang) -> Self {
    Self {
      web_apps,
      clipboard: Lang::for_domain(locale, "clipboard"),
      launcher: Lang::for_domain(locale, "launcher"),
      settings: Lang::for_domain(locale, "control-center"),
    }
  }

  fn text(self, key: &str) -> &'static str {
    tr(self.web_apps, key)
  }

  /// The application name without the brand, which the header shows apart.
  fn title(self) -> &'static str {
    let title = self.text("title");
    title.strip_prefix("ARGVUS ").unwrap_or(title)
  }

  fn action(self, action: Action) -> &'static str {
    self.text(match action {
      Action::Launch => "launch",
      Action::New => "new",
      Action::Edit => "edit",
      Action::Remove => "remove",
    })
  }
}

struct Sections {
  header: Rect,
  search: Rect,
  body: Rect,
  footer: Rect,
}

/// Splits the terminal. Short ones lose the empty rows first and the frame of
/// the search field next, so the list stays usable. The form has no search.
fn sections(area: Rect, hints: &[KeyHint], has_search: bool) -> Sections {
  let area = area.inner(Margin::new(1, u16::from(area.height >= MARGIN_ROWS)));
  let gap = u16::from(area.height >= SPACED_ROWS);
  let search_rows = match area.height {
    _ if !has_search => 0,
    FRAMED_SEARCH_ROWS.. => 4,
    _ => 1,
  };
  let search_gap = if has_search { gap } else { 0 };
  // Without its empty rows, the footer takes every other row of the spaced one.
  let hint_columns = area.width.saturating_sub(2);
  let hint_rows = picker::spaced_footer_height(hints, hint_columns)
    .div_ceil(2)
    .min(MAX_HINT_ROWS);
  let [header, _, search, _, body, _, footer] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(gap),
    Constraint::Length(search_rows),
    Constraint::Length(search_gap),
    Constraint::Min(3),
    Constraint::Length(gap),
    Constraint::Length(hint_rows + 1),
  ])
  .areas(area);
  Sections {
    header,
    search,
    body,
    footer,
  }
}

pub(super) fn draw(frame: &mut Frame, theme: &Theme, state: &State, labels: Labels) -> Regions {
  let mut regions = Regions {
    scroll: state.scroll,
    ..Regions::default()
  };
  let area = frame.area();
  let base = Style::new().bg(theme.background).fg(theme.foreground);
  if area.width < MIN_FRAME.0 || area.height < MIN_FRAME.1 {
    let message = Paragraph::new(labels.text("small_terminal"))
      .style(base)
      .wrap(Wrap { trim: true });
    frame.render_widget(message, area);
    return regions;
  }
  // Kitty supplies the themed default background; keep it translucent.
  let background = if theme.high_contrast {
    base
  } else {
    Style::new().fg(theme.foreground)
  };
  frame.render_widget(Block::new().style(background), area);

  if let Page::Form(page) = &state.page {
    draw_form(frame, theme, state, page, labels, &mut regions);
    return regions;
  }
  let hints = list_hints(state, labels);
  let sections = sections(area, &hints, true);
  draw_header(frame, sections.header, theme, labels.title());
  let search_hint = labels.text("search");
  draw_search(frame, sections.search, theme, search_hint, &state.query);
  let [list, details] = if sections.body.width >= SIDE_BY_SIDE_WIDTH {
    Layout::horizontal([Constraint::Fill(7), Constraint::Fill(5)])
      .spacing(1)
      .areas(sections.body)
  } else {
    // The list keeps its frame and at least one row.
    let list_rows = (sections.body.height / 2).max(3);
    Layout::vertical([Constraint::Length(list_rows), Constraint::Fill(1)]).areas(sections.body)
  };
  draw_list(frame, list, theme, state, labels, &mut regions);
  draw_details(frame, details, theme, state, labels, &mut regions);
  draw_footer(frame, sections.footer, theme, &hints);
  if let Page::Confirm(removal) = &state.page {
    draw_removal(frame, theme, removal, labels);
  }
  regions
}

/// Removes up to `rows` rows from the bottom of `area` and returns them.
fn take_bottom(area: &mut Rect, rows: u16) -> Rect {
  let rows = rows.min(area.height);
  area.height -= rows;
  Rect::new(area.x, area.bottom(), area.width, rows)
}

fn wrapped(text: &str, width: usize, style: Style) -> impl Iterator<Item = Line<'static>> {
  wrap_words(text, width)
    .into_iter()
    .map(move |line| Line::styled(line, style))
}

/// The progress or the result of the last operation.
fn status_lines(theme: &Theme, state: &State, labels: Labels, width: usize) -> Vec<Line<'static>> {
  let (key, color) = match state.status {
    _ if state.is_busy => ("loading", theme.muted),
    Some(Status::Done(key)) => (key, theme.success),
    Some(Status::Failed(key)) => (key, theme.error),
    None => return Vec::new(),
  };
  wrapped(labels.text(key), width, Style::new().fg(color)).collect()
}

fn draw_list(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  labels: Labels,
  regions: &mut Regions,
) {
  let title_style = picker::accent(theme);
  let mut rows = titled_panel(frame, area, theme, labels.title(), title_style);
  let total = state.results.len();
  if total == 0 {
    // The apps are not known until the first operation ends.
    if state.is_busy {
      return;
    }
    let message = if state.apps.is_empty() {
      "empty"
    } else {
      "no_results"
    };
    let message = Paragraph::new(labels.text(message))
      .style(Style::new().fg(theme.muted))
      .wrap(Wrap { trim: true });
    frame.render_widget(message, rows.inner(Margin::new(1, 0)));
    return;
  }
  if rows.height >= COUNTED_ROWS {
    let has_separator = rows.height >= SEPARATED_COUNT_ROWS;
    let counter = format!("{} / {total}", state.index + 1);
    let counter_area = take_bottom(&mut rows, 1).inner(Margin::new(1, 0));
    frame.render_widget(
      Line::styled(counter, Style::new().fg(theme.muted)),
      counter_area,
    );
    if has_separator {
      let line = take_bottom(&mut rows, 1).inner(Margin::new(1, 0));
      frame.render_widget(separator(theme), line);
    }
  }
  let visible = usize::from(rows.height);
  let first = first_visible(state.scroll, state.index, visible, total);
  regions.scroll = first;
  regions.list = rows;
  let last = (first + visible).min(total);
  for (index, row) in (first..last).zip(rows.rows()) {
    let is_selected = index == state.index;
    // The shade belongs to the entry, so it moves with it when the list scrolls.
    let style = if is_selected {
      picker::selected(theme)
    } else if index % 2 == 0 {
      Style::new().fg(theme.foreground).bg(theme.surface)
    } else {
      Style::new().fg(theme.foreground)
    };
    let marker = if is_selected { "›" } else { " " };
    // Kitty lets a wide glyph overflow into the first space.
    let lead = format!(" {marker} {}  ", icons::WEB);
    let room = usize::from(row.width).saturating_sub(display_width(&lead) + 1);
    let name = ellipsize(&state.apps[state.results[index]].name, room);
    frame.render_widget(Paragraph::new(format!("{lead}{name}")).style(style), row);
    regions.targets.push((row, Target::Row(index)));
  }
}

fn draw_details(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  labels: Labels,
  regions: &mut Regions,
) {
  let title = tr(labels.settings, "control_center.details");
  let panel = titled_panel(frame, area, theme, title, picker::accent(theme));
  let mut content = panel.inner(Margin::new(1, 0));
  draw_actions(frame, &mut content, theme, state, labels, regions);
  let width = usize::from(content.width);
  let mut lines = status_lines(theme, state, labels, width);
  if let Some(app) = state.selected() {
    lines.extend(app_lines(app, theme, labels, width));
  }
  frame.render_widget(Paragraph::new(lines), content);
}

fn app_lines(app: &App, theme: &Theme, labels: Labels, width: usize) -> Vec<Line<'static>> {
  let mut lines = vec![Line::styled(
    ellipsize(&app.name, width),
    picker::accent(theme),
  )];
  lines.extend(wrapped(&app.url, width, Style::new()).take(URL_ROWS));
  lines.push(Line::default());
  let icon = match app.icon {
    Icon::Automatic => "auto",
    Icon::Generic => "generic",
    Icon::Theme(_) => "theme",
    Icon::File(_) => "file",
    Icon::Url(_) => "image_url",
  };
  let profile = if app.isolated { "isolated" } else { "shared" };
  let fields = [
    ("browser", app.browser.as_deref().unwrap_or("auto")),
    ("profile", profile),
    ("icon_kind", icon),
  ];
  let label_width = label_column(fields.map(|(key, _)| labels.text(key)), width);
  lines.extend(fields.map(|(key, value)| {
    let value = choice_label(labels.web_apps, value);
    Line::from(vec![
      Span::styled(
        column(labels.text(key), label_width),
        Style::new().fg(theme.muted),
      ),
      Span::raw(ellipsize(&value, width.saturating_sub(label_width))),
    ])
  }));
  lines
}

/// Width of the column that fits every label and a gap, up to three fifths of `width`.
fn label_column<const COUNT: usize>(labels: [&str; COUNT], width: usize) -> usize {
  let longest = labels.into_iter().map(display_width).max().unwrap_or(0);
  (longest + 2).min(width * 3 / 5)
}

/// `label` cut or padded to `width` columns, with a space after it.
fn column(label: &str, width: usize) -> String {
  let label = ellipsize(label, width.saturating_sub(1));
  let padding = width.saturating_sub(display_width(&label));
  format!("{label}{}", " ".repeat(padding))
}

/// Draws the buttons at the bottom of `area`, which loses the rows they take.
fn draw_actions(
  frame: &mut Frame,
  area: &mut Rect,
  theme: &Theme,
  state: &State,
  labels: Labels,
  regions: &mut Regions,
) {
  if area.height < BUTTON_ROWS {
    return;
  }
  let button_rows = if area.height >= FRAMED_BUTTON_ROWS {
    3
  } else {
    1
  };
  // The last row comes first because rows are taken from the bottom.
  for actions in state.actions().chunks(BUTTON_COLUMNS).rev() {
    let row = take_bottom(area, button_rows);
    let cells = Layout::horizontal(vec![Constraint::Fill(1); actions.len()])
      .spacing(BUTTON_GAP)
      .split(row);
    for (action, cell) in actions.iter().zip(cells.iter()) {
      let look = ButtonLook {
        is_filled: !state.is_busy && state.enter_action() == Some(*action),
        is_focused: state.focus == Focus::Button(*action),
        label_color: state.is_busy.then_some(theme.muted),
        ..ButtonLook::default()
      };
      draw_button(frame, *cell, theme, labels.action(*action), look);
      if !state.is_busy {
        regions.targets.push((*cell, Target::Button(*action)));
      }
    }
  }
}

fn draw_form(
  frame: &mut Frame,
  theme: &Theme,
  state: &State,
  page: &FormPage,
  labels: Labels,
  regions: &mut Regions,
) {
  let hints = form_hints(page, labels);
  let sections = sections(frame.area(), &hints, false);
  draw_header(frame, sections.header, theme, labels.title());
  let title = labels.text(if page.form.previous.is_some() {
    "edit"
  } else {
    "new"
  });
  let panel = titled_panel(frame, sections.body, theme, title, picker::accent(theme));
  let mut content = panel.inner(Margin::new(1, 0));
  draw_form_buttons(frame, &mut content, theme, state, page, labels, regions);
  let status = status_lines(theme, state, labels, usize::from(content.width));
  // The fields keep at least half of the rows.
  let status_rows = u16::try_from(status.len())
    .unwrap_or(u16::MAX)
    .min(content.height / 2);
  let status_area = take_bottom(&mut content, status_rows);
  frame.render_widget(Paragraph::new(status), status_area);
  draw_fields(frame, content, theme, state, page, labels, regions);
  draw_footer(frame, sections.footer, theme, &hints);
  if let Some(editor) = &page.editor {
    editor.draw(frame, frame.area(), theme, labels.text("editor_hint"));
  }
}

fn draw_fields(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  page: &FormPage,
  labels: Labels,
  regions: &mut Regions,
) {
  // Rows from one field to the next; a tall panel separates them.
  let step = if usize::from(area.height) >= FIELDS.len() * 2 {
    2
  } else {
    1
  };
  let visible = usize::from(area.height) / step;
  let focused = page.focus.position().min(FIELDS.len() - 1);
  let first = first_visible(0, focused, visible, FIELDS.len());
  let width = usize::from(area.width);
  // The marker of the focused field takes two columns.
  let label_width = label_column(FIELDS.map(|key| labels.text(key)), width.saturating_sub(2));
  let rows = area.rows().step_by(step).take(visible);
  for (field, row) in (first..FIELDS.len()).zip(rows) {
    let is_focused = page.focus == FormFocus::Field(field);
    let value = &page.form.values[field];
    let has_choices = !page.form.choices(field).is_empty();
    let value = if value.is_empty() {
      "—".to_owned()
    } else if has_choices {
      format!("‹ {} ›", choice_label(labels.web_apps, value))
    } else {
      value.clone()
    };
    let (row_style, label_style) = if is_focused {
      let selected = picker::selected(theme);
      (selected, selected)
    } else {
      (
        Style::new().fg(theme.foreground),
        Style::new().fg(theme.muted),
      )
    };
    let marker = if is_focused { "› " } else { "  " };
    let room = width.saturating_sub(label_width + 2);
    let line = Line::from(vec![
      Span::raw(marker),
      Span::styled(column(labels.text(FIELDS[field]), label_width), label_style),
      Span::raw(ellipsize(&value, room)),
    ]);
    frame.render_widget(Paragraph::new(line).style(row_style), row);
    if !state.is_busy {
      let target = Target::Form(FormFocus::Field(field));
      regions.targets.push((row, target));
    }
  }
}

/// Draws the buttons at the bottom of `area`, which loses the rows they take.
fn draw_form_buttons(
  frame: &mut Frame,
  area: &mut Rect,
  theme: &Theme,
  state: &State,
  page: &FormPage,
  labels: Labels,
  regions: &mut Regions,
) {
  let rows = if area.height >= FRAMED_BUTTON_ROWS {
    3
  } else {
    1
  };
  let row = take_bottom(area, rows);
  let buttons = [(FormFocus::Save, "save"), (FormFocus::Cancel, "cancel")];
  let texts = buttons.map(|(_, key)| labels.text(key).to_owned());
  let widths = button_widths(&texts, row.width);
  let mut left = row.x;
  for (((focus, _), text), width) in buttons.iter().zip(&texts).zip(widths) {
    let button = Rect::new(left, row.y, width, row.height).intersection(row);
    let is_focused = page.focus == *focus;
    let look = ButtonLook {
      is_filled: !state.is_busy && is_focused,
      is_focused,
      label_color: state.is_busy.then_some(theme.muted),
      ..ButtonLook::default()
    };
    draw_button(frame, button, theme, text, look);
    if !state.is_busy {
      regions.targets.push((button, Target::Form(*focus)));
    }
    left = left.saturating_add(width + BUTTON_GAP);
  }
}

fn draw_removal(frame: &mut Frame, theme: &Theme, removal: &Removal, labels: Labels) {
  let (question, confirm) = if removal.purge {
    ("confirm_profile", "remove_profile")
  } else if removal.app.isolated {
    ("confirm_remove_isolated", "remove")
  } else {
    ("confirm_remove", "remove")
  };
  let message = format!("{}\n{}", labels.text(question), removal.app.name);
  let dialog = ConfirmDialog {
    title: labels.text("remove"),
    message: &message,
    confirm: labels.text(confirm),
    cancel: labels.text("cancel"),
    danger: true,
    deadline: None,
  };
  draw_confirm(frame, frame.area(), theme, dialog, &removal.confirm);
}

type KeyHint = (&'static str, &'static str);

/// Draws the key hints below a separator line. A key and its label stay together.
fn draw_footer(frame: &mut Frame, area: Rect, theme: &Theme, hints: &[KeyHint]) {
  let [line, rows] = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
  frame.render_widget(separator(theme), line);
  picker::spaced_footer(frame, rows.inner(Margin::new(1, 0)), theme, hints);
}

fn list_hints(state: &State, labels: Labels) -> Vec<KeyHint> {
  let mut hints = vec![
    ("↑↓", tr(labels.clipboard, "navigate")),
    ("Tab", tr(labels.launcher, "universal.buttons")),
  ];
  if let Some(action) = state.enter_action() {
    hints.push(("Enter", labels.action(action)));
  }
  hints.push(("Ctrl+N", labels.text("new")));
  if state.selected().is_some() {
    hints.push(("Ctrl+E", labels.text("edit")));
    hints.push(("Ctrl+Del", labels.text("remove")));
  }
  hints.push(("Esc", tr(labels.clipboard, "close")));
  hints
}

fn form_hints(page: &FormPage, labels: Labels) -> Vec<KeyHint> {
  let enter = match page.focus {
    FormFocus::Field(_) => "change",
    FormFocus::Save => "save",
    FormFocus::Cancel => "cancel",
  };
  vec![
    ("Tab", labels.text("navigate")),
    ("Enter", labels.text(enter)),
    ("Ctrl+S", labels.text("save")),
    ("Esc", labels.text("cancel")),
  ]
}

#[cfg(test)]
mod tests;
