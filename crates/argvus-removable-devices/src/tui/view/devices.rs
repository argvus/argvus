//! Table of devices: name, capacity and state.
use super::{
  Pane, Regions, State, Status, Target, device_status, first_visible, selection, titled_panel,
};
use crate::{device::Device, i18n, text::human_bytes};
use argvus_theme::Theme;
use argvus_tui::{
  icons,
  text::{display_width, ellipsize, pad_to_width},
};
use ratatui::{
  Frame,
  layout::{Margin, Rect},
  style::Style,
  text::{Line, Span},
  widgets::Paragraph,
};

/// Selection marker, icon and the spaces around them.
const LEAD_WIDTH: usize = 6;
/// Columns before the first heading, the width of the selection marker.
const HEADING_INDENT: usize = 3;
const COLUMN_GAP: usize = 2;
/// Columns the name keeps before the capacity is left out.
const MIN_NAME_WIDTH: usize = 8;
/// Interior height from which the columns have a heading.
const ROWS_WITH_HEADING: u16 = 5;

struct Columns {
  name: usize,
  /// Zero when the capacity does not fit.
  capacity: usize,
  status: usize,
}

impl Columns {
  fn new(theme: &Theme, devices: &[Device], width: usize) -> Self {
    let widest = |heading: &str, cells: &mut dyn Iterator<Item = String>| {
      cells
        .map(|cell| display_width(&cell))
        .max()
        .unwrap_or(0)
        .max(display_width(heading))
    };
    let status = widest(
      i18n::tr("view.status"),
      &mut devices.iter().map(|device| device_status(theme, device).0),
    );
    let capacity = widest(
      i18n::tr("view.capacity"),
      &mut devices.iter().map(capacity_text),
    );
    let room = width.saturating_sub(LEAD_WIDTH + COLUMN_GAP + status + 1);
    match room.checked_sub(capacity + COLUMN_GAP) {
      Some(name) if name >= MIN_NAME_WIDTH => Self {
        name,
        capacity,
        status,
      },
      _ => Self {
        name: room,
        capacity: 0,
        status,
      },
    }
  }

  /// Name and capacity cells, up to the start of the state column.
  fn leading_cells(&self, name: &str, capacity: &str) -> String {
    let gap = " ".repeat(COLUMN_GAP);
    let name = pad_to_width(&ellipsize(name, self.name), self.name);
    if self.capacity == 0 {
      return format!("{name}{gap}");
    }
    let padding = " ".repeat(self.capacity.saturating_sub(display_width(capacity)));
    format!("{name}{gap}{padding}{capacity}{gap}")
  }
}

fn capacity_text(device: &Device) -> String {
  if device.capacity == 0 {
    return "—".to_owned();
  }
  human_bytes(device.capacity)
}

pub(super) fn draw(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  state: &State,
  regions: &mut Regions,
) {
  let mut rows = titled_panel(frame, area, theme, i18n::tr("view.devices"));
  if state.devices.is_empty() {
    if state.status != Status::Loading {
      let message = Paragraph::new(i18n::tr("device.no_removable_storage_devices"))
        .style(Style::new().fg(theme.muted))
        .wrap(ratatui::widgets::Wrap { trim: true });
      frame.render_widget(message, rows.inner(Margin::new(1, 0)));
    }
    return;
  }
  let columns = Columns::new(theme, &state.devices, usize::from(rows.width));
  if rows.height >= ROWS_WITH_HEADING {
    draw_heading(frame, rows, theme, &columns);
    rows.y += 2;
    rows.height -= 2;
  }
  let visible = usize::from(rows.height);
  let selected = state.index().unwrap_or(0);
  let first = first_visible(state.scroll, selected, visible, state.devices.len());
  regions.scroll = first;
  regions.lists.push((rows, Pane::Devices));
  for ((index, device), row) in state
    .devices
    .iter()
    .enumerate()
    .skip(first)
    .zip(rows.rows())
  {
    draw_row(
      frame,
      row,
      theme,
      &columns,
      device,
      (index == selected).then(|| selection(theme, state.pane == Pane::Devices)),
    );
    regions.targets.push((row, Target::Device(index)));
  }
}

fn draw_heading(frame: &mut Frame, area: Rect, theme: &Theme, columns: &Columns) {
  // The heading starts over the icons, so its first column is wider.
  let columns = Columns {
    name: columns.name + LEAD_WIDTH - HEADING_INDENT,
    ..*columns
  };
  let cells = columns.leading_cells(i18n::tr("view.device"), i18n::tr("view.capacity"));
  let indent = " ".repeat(HEADING_INDENT);
  let heading = format!("{indent}{cells}{}", i18n::tr("view.status"));
  let style = Style::new().fg(theme.muted);
  frame.render_widget(
    Line::styled(heading, style),
    Rect::new(area.x, area.y, area.width, 1),
  );
  let line = Rect::new(area.x, area.y + 1, area.width, 1).inner(Margin::new(1, 0));
  frame.render_widget(super::separator(theme), line);
}

fn draw_row(
  frame: &mut Frame,
  row: Rect,
  theme: &Theme,
  columns: &Columns,
  device: &Device,
  selected: Option<Style>,
) {
  let marker = if selected.is_some() { "›" } else { " " };
  let cells = columns.leading_cells(&device.name, &capacity_text(device));
  let (status, color) = device_status(theme, device);
  let status_style = if selected.is_some() {
    Style::new()
  } else {
    Style::new().fg(color)
  };
  let line = Line::from(vec![
    Span::raw(format!(" {marker} {}  {cells}", icons::STORAGE)),
    Span::styled(ellipsize(&status, columns.status), status_style),
  ]);
  let style = selected.unwrap_or(Style::new().fg(theme.foreground));
  frame.render_widget(Paragraph::new(line).style(style), row);
}
