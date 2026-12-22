//! Details of the selected device and its actions, or the pending question.
use super::{
  Labels, Pane, Regions, State, Target, device_status, first_visible, selection, titled_panel,
};
use crate::{
  actions::ActionKind,
  device::Device,
  gui::entries::{action_label, action_tooltip, device_title},
  i18n,
  text::human_bytes,
  tui::needs_confirmation,
};
use argvus_i18n::tr;
use argvus_theme::Theme;
use argvus_tui::{
  icons, picker,
  text::{display_width, ellipsize, pad_to_width, wrap_words},
};
use ratatui::{
  Frame,
  layout::Rect,
  style::Style,
  text::{Line, Span},
  widgets::Paragraph,
};

/// Rows of the question: title, description, device and answers.
const QUESTION_ROWS: u16 = 4;
/// Columns below which an action shows no description.
const MIN_DESCRIPTION_WIDTH: usize = 10;

/// Rows given to each part of the panel.
#[derive(Debug, Default, PartialEq, Eq)]
struct Rows {
  heading: u16,
  fields: u16,
  gap_before_fields: u16,
  gap_before_section: u16,
  gap_after_title: u16,
  /// Empty rows between two actions.
  action_gap: u16,
}

impl Rows {
  /// Fits the parts in `height`. The section below the fields, with a title and
  /// `section` rows, comes first; empty rows take only what is left over.
  fn fit(height: u16, fields: u16, section: u16, spaced_actions: bool) -> Self {
    let mut free = height.saturating_sub(section + 1);
    let mut take = |wanted: u16| {
      let granted = wanted.min(free);
      free -= granted;
      granted
    };
    let heading = take(2);
    let fields = take(fields);
    let gap_before_section = take(1);
    let gap_before_fields = take(1);
    let gap_after_title = take(1);
    let gaps = section.saturating_sub(1);
    let action_gap = u16::from(spaced_actions && gaps > 0 && take(gaps) == gaps);
    Self {
      heading,
      fields,
      gap_before_fields,
      gap_before_section,
      gap_after_title,
      action_gap,
    }
  }
}

/// Takes `height` rows from the top of `area`.
fn take_rows(area: &mut Rect, height: u16) -> Rect {
  let height = height.min(area.height);
  let taken = Rect { height, ..*area };
  area.y += height;
  area.height -= height;
  taken
}

pub(super) fn draw(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  labels: Labels,
  regions: &mut Regions,
) {
  let mut area = titled_panel(frame, area, theme, i18n::tr("view.details"));
  let Some(device) = state.device() else {
    return;
  };
  let actions = state.actions();
  let fields = fields(device);
  let section = if state.confirmation.is_some() {
    QUESTION_ROWS - 1
  } else {
    // The device keeps one row when the actions have to scroll.
    (actions.len() as u16).min(area.height.saturating_sub(2))
  };
  let rows = Rows::fit(
    area.height,
    fields.len() as u16,
    section,
    state.confirmation.is_none(),
  );
  draw_heading(frame, take_rows(&mut area, rows.heading), theme, device);
  take_rows(&mut area, rows.gap_before_fields);
  draw_fields(frame, take_rows(&mut area, rows.fields), theme, &fields);
  take_rows(&mut area, rows.gap_before_section);
  if let Some((device, kind)) = &state.confirmation {
    let title = take_rows(&mut area, 1);
    draw_section_title(frame, title, theme, action_label(*kind));
    take_rows(&mut area, rows.gap_after_title);
    draw_question(frame, area, theme, device, *kind, labels, regions);
  } else if !actions.is_empty() {
    let title = take_rows(&mut area, 1);
    draw_section_title(frame, title, theme, i18n::tr("view.actions"));
    take_rows(&mut area, rows.gap_after_title);
    draw_actions(
      frame,
      area,
      theme,
      state,
      &actions,
      rows.action_gap,
      regions,
    );
  }
}

fn draw_heading(frame: &mut Frame, area: Rect, theme: &Theme, device: &Device) {
  let room = usize::from(area.width).saturating_sub(5);
  let (status, color) = device_status(theme, device);
  let lines = vec![
    Line::from(vec![
      Span::raw(format!(" {}   ", icons::STORAGE)),
      Span::styled(ellipsize(&device.name, room), picker::accent(theme)),
    ]),
    Line::styled(format!("     {status}"), Style::new().fg(color).bold()),
  ];
  frame.render_widget(Paragraph::new(lines), area);
}

fn fields(device: &Device) -> Vec<(&'static str, String)> {
  let mut fields = vec![(i18n::tr("view.device"), device.block.clone())];
  if device.capacity > 0 {
    fields.push((i18n::tr("view.capacity"), human_bytes(device.capacity)));
  }
  if !device.mount_point.is_empty() {
    fields.push((i18n::tr("view.mount_point"), device.mount_point.clone()));
  }
  fields
}

fn draw_fields(frame: &mut Frame, area: Rect, theme: &Theme, fields: &[(&str, String)]) {
  let label_width = fields
    .iter()
    .map(|(label, _)| display_width(label))
    .max()
    .unwrap_or(0)
    + 4;
  let room = usize::from(area.width).saturating_sub(label_width + 1);
  let lines: Vec<_> = fields
    .iter()
    .map(|(label, value)| {
      Line::from(vec![
        Span::styled(
          format!(" {}", pad_to_width(label, label_width)),
          Style::new().fg(theme.muted),
        ),
        Span::raw(ellipsize(value, room)),
      ])
    })
    .collect();
  frame.render_widget(Paragraph::new(lines), area);
}

/// Title followed by a line up to the end of the row.
fn draw_section_title(frame: &mut Frame, area: Rect, theme: &Theme, title: &str) {
  let title = format!(" {title} ");
  let line = "─".repeat(usize::from(area.width).saturating_sub(display_width(&title)));
  let title = Line::from(vec![
    Span::styled(title, picker::accent(theme)),
    Span::styled(line, Style::new().fg(theme.accent)),
  ]);
  frame.render_widget(title, area);
}

fn action_icon(kind: ActionKind) -> &'static str {
  match kind {
    ActionKind::Open => "↵",
    ActionKind::Mount => icons::STORAGE,
    ActionKind::Unmount | ActionKind::Eject => icons::EJECT,
    ActionKind::PowerOff => icons::POWER,
    ActionKind::Lock => icons::LOCK,
    ActionKind::Unlock => icons::LOCK_OPEN,
    ActionKind::Copy => icons::COPY,
  }
}

fn draw_actions(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  actions: &[ActionKind],
  gap: u16,
  regions: &mut Regions,
) {
  let selected = actions
    .iter()
    .position(|kind| Some(*kind) == state.action)
    .unwrap_or(0);
  let step = usize::from(gap) + 1;
  let visible = usize::from(area.height).div_ceil(step);
  let first = first_visible(0, selected, visible, actions.len());
  let label_width = actions
    .iter()
    .map(|kind| display_width(action_label(*kind)))
    .max()
    .unwrap_or(0);
  regions.lists.push((area, Pane::Actions));
  let has_focus = state.pane == Pane::Actions;
  for (index, row) in (first..actions.len()).zip(area.rows().step_by(step)) {
    let kind = actions[index];
    let is_selected = index == selected;
    let mut style = ActionStyle::new(theme, kind, is_selected.then_some(has_focus));
    style.label_width = label_width;
    // A long description continues on the empty row below. Only the filled
    // selection stands out from the action that follows it.
    let max_rows = if is_selected && has_focus { gap + 1 } else { 1 };
    let room = Rect {
      height: max_rows.min(area.bottom() - row.y),
      ..row
    };
    let drawn = draw_action(frame, room, kind, &style);
    regions.targets.push((drawn, Target::Action(kind)));
  }
}

struct ActionStyle {
  base: Style,
  label: Style,
  description: Style,
  label_width: usize,
}

impl ActionStyle {
  /// `selected` tells whether the panel of a selected action has the keyboard.
  fn new(theme: &Theme, kind: ActionKind, selected: Option<bool>) -> Self {
    let muted = Style::new().fg(theme.muted).not_bold();
    let base = selected.map_or(
      Style::new().fg(theme.foreground).bg(theme.surface),
      |has_focus| selection(theme, has_focus),
    );
    Self {
      base,
      label: if selected.is_none() && needs_confirmation(kind) {
        Style::new().fg(theme.warning).bold()
      } else {
        Style::new().bold()
      },
      description: if selected == Some(true) {
        Style::new().not_bold()
      } else {
        muted
      },
      label_width: 0,
    }
  }
}

/// Draws an action at the top of `area` and returns the rows it uses.
fn draw_action(frame: &mut Frame, area: Rect, kind: ActionKind, style: &ActionStyle) -> Rect {
  let label = format!(
    " {}  {}  ",
    action_icon(kind),
    pad_to_width(action_label(kind), style.label_width)
  );
  let indent = display_width(&label);
  let room = usize::from(area.width).saturating_sub(indent);
  let description = if room < MIN_DESCRIPTION_WIDTH {
    vec![String::new()]
  } else {
    let rows = wrap_words(action_tooltip(kind), room);
    if rows.len() <= usize::from(area.height) {
      rows
    } else {
      vec![ellipsize(action_tooltip(kind), room)]
    }
  };
  let used = Rect {
    height: description.len() as u16,
    ..area
  };
  let lines: Vec<_> = description
    .into_iter()
    .enumerate()
    .map(|(index, text)| {
      let lead = if index == 0 {
        label.clone()
      } else {
        " ".repeat(indent)
      };
      Line::from(vec![
        Span::styled(lead, style.label),
        Span::styled(text, style.description),
      ])
    })
    .collect();
  frame.render_widget(Paragraph::new(lines).style(style.base), used);
  used
}

fn draw_question(
  frame: &mut Frame,
  mut area: Rect,
  theme: &Theme,
  device: &Device,
  kind: ActionKind,
  labels: Labels,
  regions: &mut Regions,
) {
  let width = usize::from(area.width).saturating_sub(2);
  // The device and the answers keep their rows; the description uses the rest.
  let room = usize::from(area.height.saturating_sub(2)).max(1);
  let mut lines = wrap_words(action_tooltip(kind), width);
  if lines.len() > room {
    lines = vec![ellipsize(action_tooltip(kind), width)];
  }
  let mut lines: Vec<_> = lines
    .into_iter()
    .map(|line| Line::styled(format!(" {line}"), Style::new().fg(theme.warning).bold()))
    .collect();
  lines.push(Line::raw(format!(
    " {}",
    ellipsize(&device_title(device), width)
  )));
  let text = take_rows(&mut area, lines.len() as u16);
  frame.render_widget(Paragraph::new(lines), text);
  if area.height > 1 {
    take_rows(&mut area, 1);
  }
  let confirm = tr(labels.controls, "control_center.hint.confirm");
  let cancel = tr(labels.hints, "cancel");
  let mut answers = [format!(" ↵ {confirm} "), format!(" Esc {cancel} ")];
  if answers
    .iter()
    .map(|label| display_width(label))
    .sum::<usize>()
    >= usize::from(area.width)
  {
    // The key hints below the panels still name the keys.
    answers = [format!(" {confirm} "), format!(" {cancel} ")];
  }
  let [confirm, cancel] = answers;
  let mut row = take_rows(&mut area, 1);
  let plain = Style::new().fg(theme.foreground).bg(theme.surface);
  for (label, style, target) in [
    (confirm, picker::selected(theme), Target::Confirm),
    (cancel, plain, Target::Cancel),
  ] {
    let width = u16::try_from(display_width(&label)).unwrap_or(u16::MAX);
    let button = Rect {
      width: width.min(row.width),
      ..row
    };
    frame.render_widget(Paragraph::new(label).style(style), button);
    regions.targets.push((button, target));
    let used = (button.width + 1).min(row.width);
    row.x += used;
    row.width -= used;
  }
}

#[cfg(test)]
mod tests {
  use super::Rows;

  #[test]
  fn empty_rows_are_the_first_to_go() {
    let roomy = Rows::fit(30, 3, 5, true);
    assert_eq!((roomy.heading, roomy.fields, roomy.action_gap), (2, 3, 1));
    let tight = Rows::fit(12, 3, 5, true);
    assert_eq!((tight.heading, tight.fields, tight.action_gap), (2, 3, 0));
    assert_eq!((tight.gap_before_section, tight.gap_before_fields), (1, 0));
    assert_eq!(Rows::fit(6, 3, 5, true), Rows::default());
  }
}
