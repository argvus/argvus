//! The three views of the forecast.
use super::{
  super::{Sky, Value, condition_text, degrees, hours, number, sky, temperature, value},
  Labels, MARKER, chart, digits, draw_message, draw_right, muted, panel, separator,
};
use argvus_i18n::tr;
use argvus_theme::Theme;
use argvus_tui::{
  announcements, icons, picker,
  text::{display_width, ellipsize},
};
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Rect},
  style::{Color, Style},
  text::{Line, Span, Text},
  widgets::{
    Block, Cell, HighlightSpacing, LineGauge, Paragraph, Row, Sparkline, Table, TableState,
  },
};

/// Body width from which the panels of the current weather sit side by side.
const SIDE_BY_SIDE_WIDTH: u16 = 76;
/// Tallest panels of the current weather; more rows would only be empty.
const NOW_ROWS: u16 = 15;
/// Rows of a panel with one line for each detail of the current weather.
const DETAILS_ROWS: u16 = 6;
/// Body rows from which the hourly tab also shows the temperature trend.
const TREND_BODY_ROWS: u16 = 14;
const TREND_ROWS: u16 = 4;
/// Table width from which the chance of rain also gets a bar.
const RAIN_BAR_TABLE_WIDTH: u16 = 48;
pub(super) const BAR: &str = "■";

fn sky_icon(sky: Sky) -> &'static str {
  match sky {
    Sky::Sun => icons::WEATHER_SUNNY,
    Sky::Moon => icons::WEATHER_NIGHT,
    Sky::Partly => icons::WEATHER,
    Sky::PartlyNight => icons::WEATHER_NIGHT_CLOUDY,
    Sky::Cloud => icons::WEATHER_CLOUDY,
    Sky::Fog => icons::WEATHER_FOG,
    Sky::Rain => icons::WEATHER_RAINY,
    Sky::Snow => icons::WEATHER_SNOWY,
    Sky::Storm => icons::WEATHER_STORMY,
    Sky::Unknown => icons::WEATHER_UNKNOWN,
  }
}

fn entries(list: &Value) -> &[Value] {
  list.as_array().map_or(&[], Vec::as_slice)
}

fn widest<'a>(texts: impl IntoIterator<Item = &'a str>) -> u16 {
  let width = texts.into_iter().map(display_width).max().unwrap_or(0);
  u16::try_from(width).unwrap_or(u16::MAX)
}

/// Bar of `ratio` blocks. A chance above zero always fills at least one.
fn gauge(ratio: f64, width: u16, filled: Style, unfilled: Style) -> LineGauge<'static> {
  // The gauge keeps one empty column for its label, which is not used here.
  let columns = f64::from(width.saturating_sub(1).max(1));
  let mut blocks = (ratio * columns).round();
  if ratio > 0.0 {
    blocks = blocks.max(1.0);
  }
  LineGauge::default()
    .label("")
    // Half a block protects the count from the rounding down of the widget.
    .ratio(((blocks + 0.5) / columns).min(1.0))
    .filled_symbol(BAR)
    .unfilled_symbol(BAR)
    .filled_style(filled)
    .unfilled_style(unfilled)
}

fn percentage(data: &Value) -> Option<f64> {
  number(data).map(|percent| (percent / 100.0).clamp(0.0, 1.0))
}

struct TableContent {
  header: Vec<Line<'static>>,
  /// Cells of each row, as many as the header has.
  rows: Vec<Vec<Line<'static>>>,
  widths: Vec<Constraint>,
}

/// Table with a marked selection and shaded alternate rows. Returns the area
/// of the rows, below the header.
fn draw_table(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  content: TableContent,
  state: &mut TableState,
) -> Rect {
  let count = u16::try_from(content.rows.len()).unwrap_or(u16::MAX);
  // The line below the header must not hide rows of a short list.
  let has_line = area.height >= count.min(8).saturating_add(2);
  let header_rows = 1 + u16::from(has_line);
  let header = Row::new(content.header)
    .style(muted(theme).bold())
    .bottom_margin(u16::from(has_line));
  let rows = content.rows.into_iter().enumerate().map(|(index, cells)| {
    let row = Row::new(cells.into_iter().map(Cell::from));
    if index % 2 == 1 {
      row.style(Style::new().bg(theme.surface))
    } else {
      row
    }
  });
  let table = Table::new(rows, content.widths)
    .header(header)
    .column_spacing(2)
    .highlight_symbol(MARKER)
    .highlight_spacing(HighlightSpacing::Always)
    .row_highlight_style(picker::selected(theme));
  frame.render_stateful_widget(table, area, state);
  if has_line {
    frame.render_widget(
      separator(theme),
      Rect::new(area.x, area.y + 1, area.width, 1),
    );
  }
  Rect::new(
    area.x,
    area.y + header_rows,
    area.width,
    area.height.saturating_sub(header_rows),
  )
}

/// Position of the visible rows in the list, such as `1–16 / 24`.
fn counter(state: &TableState, visible: u16, total: usize) -> String {
  let first = state.offset();
  let last = (first + usize::from(visible)).min(total);
  format!(" {}–{last} / {total} ", (first + 1).min(last))
}

/// The forecast and how to show it.
pub(super) struct Forecast<'a> {
  pub data: &'a Value,
  pub fahrenheit: bool,
  pub theme: &'a Theme,
  pub labels: Labels,
}

impl Forecast<'_> {
  fn label(&self, key: &str) -> &'static str {
    tr(self.labels.weather, key)
  }

  fn temperature(&self, data: &Value) -> String {
    temperature(data, self.fahrenheit)
  }

  fn condition(&self, entry: &Value) -> String {
    let code = entry["weatherCode"].as_i64().unwrap_or(-1);
    condition_text(self.labels.weather, code)
  }

  /// Icon and name of the weather, as a table cell.
  fn condition_cell(&self, entry: &Value) -> Line<'static> {
    // Kitty lets the wide glyph overflow into the first space.
    Line::raw(format!(
      "{}  {}",
      sky_icon(sky(entry)),
      self.condition(entry)
    ))
  }

  fn today(&self) -> &Value {
    &self.data["forecast"][0]
  }

  fn current(&self) -> &Value {
    &self.data["current_condition"][0]
  }

  fn details(&self) -> [(&'static str, String); 4] {
    [
      (
        self.label("weather.humidity"),
        value(&self.current()["humidity"], "%"),
      ),
      (
        self.label("weather.wind"),
        value(&self.current()["windspeedKmph"], " km/h"),
      ),
      (
        self.label("weather.sunrise"),
        hours(&self.today()["sunrise"]),
      ),
      (self.label("weather.sunset"), hours(&self.today()["sunset"])),
    ]
  }

  fn feels_like(&self) -> String {
    let temperature = self.temperature(&self.current()["FeelsLikeC"]);
    format!("{} {temperature}", self.label("weather.feels_like"))
  }

  fn range(&self) -> String {
    let low = self.temperature(&self.today()["minC"]);
    let high = self.temperature(&self.today()["maxC"]);
    format!("{} {low} / {high}", self.label("weather.range"))
  }

  /// Temperature and weather on one line, for lists and screen readers.
  fn summary(&self) -> String {
    let temperature = self.temperature(&self.current()["temp_C"]);
    format!("{temperature} · {}", self.condition(self.current()))
  }

  pub(super) fn draw_now(&self, frame: &mut Frame, area: Rect, state: &mut TableState) {
    let is_wide = area.width >= SIDE_BY_SIDE_WIDTH;
    let least_rows = if is_wide {
      DETAILS_ROWS
    } else {
      2 * DETAILS_ROWS - 1
    };
    if area.height < least_rows {
      self.draw_now_list(frame, area, state);
      return;
    }
    announcements::add(&self.summary());
    let [conditions, details] = if is_wide {
      let area = Rect {
        height: area.height.min(NOW_ROWS),
        ..area
      };
      Layout::horizontal([Constraint::Fill(1); 2])
        .spacing(1)
        .areas(area)
    } else {
      Layout::vertical([Constraint::Max(NOW_ROWS), Constraint::Length(DETAILS_ROWS)]).areas(area)
    };
    self.draw_conditions(frame, conditions);
    self.draw_details(frame, details);
  }

  /// Every value on its own row, for terminals too short for the panels.
  fn draw_now_list(&self, frame: &mut Frame, area: Rect, state: &mut TableState) {
    let mut lines = vec![
      format!("{}  {}", sky_icon(sky(self.current())), self.summary()),
      self.feels_like(),
      self.range(),
    ];
    let details = self.details();
    lines.extend(details.map(|(label, detail)| format!("{label} {detail}")));
    if let Some(line) = state.selected().and_then(|index| lines.get(index)) {
      announcements::add(line);
    }
    let count = lines.len();
    let table = Table::new(
      lines.into_iter().map(|line| Row::new([line])),
      [Constraint::Fill(1)],
    )
    .highlight_symbol(MARKER)
    .row_highlight_style(picker::selected(self.theme));
    let block = panel(self.theme, "");
    let interior = block.inner(area);
    frame.render_stateful_widget(table, interior, state);
    let counter = counter(state, interior.height, count);
    frame.render_widget(self.counted(block, counter), area);
  }

  fn counted(&self, block: Block<'static>, counter: String) -> Block<'static> {
    block.title_bottom(Line::styled(counter, muted(self.theme)).right_aligned())
  }

  fn draw_conditions(&self, frame: &mut Frame, area: Rect) {
    let theme = self.theme;
    let block = panel(theme, self.label("weather.conditions_now"));
    let interior = block.inner(area).inner(Margin::new(2, 0));
    frame.render_widget(block, area);
    let sky = sky(self.current());
    let icon_color = match sky {
      Sky::Sun | Sky::Partly | Sky::Storm => theme.warning,
      _ => theme.foreground,
    };
    let icon = Span::styled(sky_icon(sky), Style::new().fg(icon_color));
    let temperature = self.temperature(&self.current()["temp_C"]);
    let condition = Line::styled(
      self.condition(self.current()),
      Style::new().fg(theme.foreground).bold(),
    );
    let mut lines = Vec::new();
    match digits::large(&temperature) {
      Some(large)
        if interior.height >= digits::ROWS + 3
          && display_width(&large[0]) + 5 <= usize::from(interior.width) =>
      {
        for (index, digits) in large.into_iter().enumerate() {
          // The icon stands beside the middle row of the digits.
          let lead = if index == usize::from(digits::ROWS / 2) {
            icon.clone()
          } else {
            Span::raw(" ")
          };
          lines.push(Line::from(vec![
            lead,
            Span::raw("    "),
            Span::styled(digits, Style::new().fg(theme.accent)),
          ]));
        }
        lines.push(condition);
      }
      _ => {
        let mut line = vec![
          icon,
          Span::raw("  "),
          Span::styled(temperature, picker::accent(theme)),
          Span::raw(" · "),
        ];
        line.push(Span::styled(
          self.condition(self.current()),
          Style::new().bold(),
        ));
        lines.push(Line::from(line));
      }
    }
    lines.push(Line::raw(self.feels_like()));
    lines.push(Line::raw(self.range()));
    // Empty rows go above the digits and between the texts when they all fit.
    if usize::from(interior.height) >= lines.len() + 4 {
      let texts = lines.split_off(lines.len() - 3);
      lines.insert(0, Line::default());
      for text in texts {
        lines.push(Line::default());
        lines.push(text);
      }
    }
    frame.render_widget(Paragraph::new(lines), interior);
  }

  fn draw_details(&self, frame: &mut Frame, area: Rect) {
    let theme = self.theme;
    let block = panel(theme, self.label("weather.details"));
    let mut interior = block.inner(area).inner(Margin::new(2, 0));
    frame.render_widget(block, area);
    let details = self.details();
    let label_width = widest(details.iter().map(|(label, _)| *label)).min(interior.width / 2);
    let step = if interior.height >= 8 { 2 } else { 1 };
    if step == 2 {
      interior.y += 1;
      interior.height -= 1;
    }
    let rows = interior.rows().step_by(step);
    for (index, (row, (label, detail))) in rows.zip(&details).enumerate() {
      let [label_area, line, detail_area] = Layout::horizontal([
        Constraint::Length(label_width),
        Constraint::Length(1),
        Constraint::Fill(1),
      ])
      .spacing(2)
      .areas(row);
      let label = ellipsize(label, usize::from(label_width));
      frame.render_widget(Line::styled(label, muted(theme)), label_area);
      frame.render_widget(Line::styled("│", muted(theme)), line);
      frame.render_widget(Line::raw(detail.as_str()), detail_area);
      if index == 0
        && let Some(humidity) = percentage(&self.current()["humidity"])
      {
        let [_, bar] =
          Layout::horizontal([Constraint::Length(5), Constraint::Fill(1)]).areas(detail_area);
        frame.render_widget(self.rain_gauge(humidity, bar.width, false), bar);
      }
    }
  }

  /// Percentage bar; `is_selected` takes the colors of the selected row.
  fn rain_gauge(&self, ratio: f64, width: u16, is_selected: bool) -> LineGauge<'static> {
    let theme = self.theme;
    let (filled, unfilled) = if is_selected {
      let filled = Style::new().fg(theme.selected_foreground);
      (filled, filled.dim())
    } else {
      (Style::new().fg(theme.accent), Style::new().fg(theme.border))
    };
    gauge(ratio, width, filled, unfilled)
  }

  pub(super) fn draw_hourly(&self, frame: &mut Frame, area: Rect, state: &mut TableState) {
    let hourly = entries(&self.data["hourly"]);
    let title = self.label("weather.hourly_forecast");
    if hourly.is_empty() {
      let block = panel(self.theme, title);
      let message = self.label("weather.partial");
      draw_message(frame, block.inner(area), self.theme, message);
      frame.render_widget(block, area);
      return;
    }
    let trend_rows = if area.height >= TREND_BODY_ROWS {
      TREND_ROWS
    } else {
      0
    };
    let [trend, list] =
      Layout::vertical([Constraint::Length(trend_rows), Constraint::Fill(1)]).areas(area);
    if trend_rows > 0 {
      self.draw_trend(frame, trend, hourly);
    }
    let block = panel(self.theme, title);
    let interior = block.inner(list);
    let bar_width = if interior.width >= RAIN_BAR_TABLE_WIDTH {
      (interior.width / 5).max(8)
    } else {
      0
    };
    let rows = self.draw_hours(frame, interior, hourly, bar_width, state);
    let visible = hourly.iter().enumerate().skip(state.offset());
    for (row, (index, hour)) in rows.rows().zip(visible) {
      if bar_width > 0
        && let Some(rain) = percentage(&hour["rain"])
      {
        // The bars are the last column, which ends at the edge of the table.
        let bar = Rect::new(row.right() - bar_width, row.y, bar_width, 1);
        let is_selected = state.selected() == Some(index);
        frame.render_widget(self.rain_gauge(rain, bar_width, is_selected), bar);
      }
    }
    let counter = counter(state, rows.height, hourly.len());
    frame.render_widget(self.counted(block, counter), list);
  }

  fn draw_hours(
    &self,
    frame: &mut Frame,
    area: Rect,
    hourly: &[Value],
    bar_width: u16,
    state: &mut TableState,
  ) -> Rect {
    let titles = [
      "weather.time",
      "weather.conditions",
      "weather.temperature_short",
      "weather.precipitation_short",
    ]
    .map(|key| self.label(key));
    let mut content = TableContent {
      header: vec![
        Line::raw(titles[0]),
        Line::raw(titles[1]),
        Line::raw(titles[2]).right_aligned(),
        Line::raw(titles[3]).right_aligned(),
      ],
      rows: hourly
        .iter()
        .map(|hour| {
          vec![
            Line::raw(hours(&hour["time"])),
            self.condition_cell(hour),
            Line::raw(self.temperature(&hour["temp_C"])).right_aligned(),
            Line::raw(value(&hour["rain"], "%")).right_aligned(),
          ]
        })
        .collect(),
      widths: vec![
        Constraint::Length(widest([titles[0], "00:00"])),
        Constraint::Fill(1),
        Constraint::Length(widest([titles[2], "-00°C"])),
        Constraint::Length(widest([titles[3], "100%"])),
      ],
    };
    if bar_width > 0 {
      content.header.push(Line::default());
      for row in &mut content.rows {
        row.push(Line::default());
      }
      content.widths.push(Constraint::Length(bar_width));
    }
    self.draw_entries(frame, area, content, state)
  }

  /// Draws a table and announces its selected row.
  fn draw_entries(
    &self,
    frame: &mut Frame,
    area: Rect,
    content: TableContent,
    state: &mut TableState,
  ) -> Rect {
    if let Some(row) = state.selected().and_then(|index| content.rows.get(index)) {
      for cell in row {
        announcements::add(&cell.to_string());
      }
    }
    draw_table(frame, area, self.theme, content, state)
  }

  fn draw_trend(&self, frame: &mut Frame, area: Rect, hourly: &[Value]) {
    let block = panel(self.theme, self.label("weather.temperature_trend"));
    let interior = block.inner(area).inner(Margin::new(1, 0));
    frame.render_widget(block, area);
    let temperatures: Vec<_> = hourly.iter().map(|hour| number(&hour["temp_C"])).collect();
    // Labels come from the entries, so they match the rows of the table.
    let known = || {
      hourly
        .iter()
        .filter(|hour| number(&hour["temp_C"]).is_some())
    };
    let compare = |first: &&Value, second: &&Value| {
      let first = number(&first["temp_C"]).unwrap_or_default();
      first.total_cmp(&number(&second["temp_C"]).unwrap_or_default())
    };
    let (Some(low), Some(high)) = (known().min_by(compare), known().max_by(compare)) else {
      draw_message(frame, interior, self.theme, "—");
      return;
    };
    let limits = [high, low].map(|hour| self.temperature(&hour["temp_C"]));
    let limits_width = widest(limits.iter().map(String::as_str));
    let [limits_area, bars] =
      Layout::horizontal([Constraint::Length(limits_width), Constraint::Fill(1)])
        .spacing(2)
        .areas(interior);
    let limits = Text::from(limits.map(Line::from).to_vec()).right_aligned();
    frame.render_widget(limits.style(muted(self.theme)), limits_area);
    let heights = chart::trend(&temperatures, usize::from(bars.width));
    let sparkline = Sparkline::default()
      .data(heights)
      .max(chart::TREND_LEVELS)
      .absent_value_symbol(" ")
      .style(Style::new().fg(self.theme.accent));
    frame.render_widget(sparkline, bars);
  }

  pub(super) fn draw_daily(&self, frame: &mut Frame, area: Rect, state: &mut TableState) {
    let daily = entries(&self.data["forecast"]);
    let block = panel(self.theme, self.label("weather.daily_forecast"));
    if daily.is_empty() {
      let message = self.label("weather.error");
      draw_message(frame, block.inner(area), self.theme, message);
      frame.render_widget(block, area);
      return;
    }
    let days = u16::try_from(daily.len()).unwrap_or(u16::MAX);
    // Both parts share one frame: borders, header, the line between them, axis.
    let shared_rows = days.saturating_mul(2).saturating_add(5);
    let range_rows = if area.height >= shared_rows && area.width >= chart::MIN_WIDTH {
      days + 2
    } else {
      0
    };
    let interior = block.inner(area);
    let [list, range] =
      Layout::vertical([Constraint::Fill(1), Constraint::Length(range_rows)]).areas(interior);
    let rows = self.draw_days(frame, list, daily, state);
    if range_rows > 0 {
      frame.render_widget(block, area);
      let divider = Rect::new(area.x, range.y, area.width, 1);
      self.draw_ranges(frame, divider, range, daily);
    } else {
      let counter = counter(state, rows.height, daily.len());
      frame.render_widget(self.counted(block, counter), area);
    }
  }

  /// Weekday and day of the month, such as `Tue 22`.
  fn day(&self, entry: &Value) -> String {
    use chrono::Datelike as _;
    let date = entry["date"].as_str().unwrap_or("—");
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").map_or_else(
      |_| date.to_owned(),
      |date| {
        let weekday = date.weekday().number_from_sunday();
        let weekday = self.label(&format!("calendar.day.{weekday}"));
        format!("{weekday} {:>2}", date.day())
      },
    )
  }

  fn draw_days(
    &self,
    frame: &mut Frame,
    area: Rect,
    daily: &[Value],
    state: &mut TableState,
  ) -> Rect {
    let titles = [
      "weather.date",
      "weather.conditions",
      "weather.low",
      "weather.high",
      "weather.precipitation_short",
    ]
    .map(|key| self.label(key));
    let dates: Vec<_> = daily.iter().map(|day| self.day(day)).collect();
    let date_width = widest(dates.iter().map(String::as_str).chain([titles[0]]));
    // Wide tables spread the numbers, narrow ones leave room for the weather.
    let spread = if area.width >= SIDE_BY_SIDE_WIDTH {
      12
    } else {
      0
    };
    let content = TableContent {
      header: titles
        .into_iter()
        .enumerate()
        .map(|(column, title)| match column {
          0 | 1 => Line::raw(title),
          // The last column keeps a space before the frame.
          4 => Line::raw(format!("{title} ")).right_aligned(),
          _ => Line::raw(title).right_aligned(),
        })
        .collect(),
      rows: daily
        .iter()
        .zip(dates)
        .map(|(day, date)| {
          vec![
            Line::raw(date),
            self.condition_cell(day),
            Line::raw(self.temperature(&day["minC"])).right_aligned(),
            Line::raw(self.temperature(&day["maxC"])).right_aligned(),
            Line::raw(format!("{} ", value(&day["rain"], "%"))).right_aligned(),
          ]
        })
        .collect(),
      widths: vec![
        Constraint::Length(date_width),
        Constraint::Fill(1),
        Constraint::Length(widest([titles[2], "-00°C"]).max(spread)),
        Constraint::Length(widest([titles[3], "-00°C"]).max(spread)),
        Constraint::Length((widest([titles[4], "100%"]) + 1).max(spread)),
      ],
    };
    self.draw_entries(frame, area, content, state)
  }

  /// One bar from the low to the high of each day, on a scale they share.
  /// The title goes on `divider`, the line that closes the table above.
  fn draw_ranges(&self, frame: &mut Frame, divider: Rect, area: Rect, daily: &[Value]) {
    let theme = self.theme;
    let accent = Style::new().fg(theme.accent);
    let line = format!("├{}┤", "─".repeat(usize::from(divider.width) - 2));
    frame.render_widget(Line::styled(line, accent), divider);
    let title = format!(" {} ", self.label("weather.temperature_range"));
    let title_width = display_width(&title);
    let title_area = divider.inner(Margin::new(1, 0));
    frame.render_widget(Line::styled(title, picker::accent(theme)), title_area);

    let limits: Vec<_> = daily
      .iter()
      .map(|day| {
        let low = degrees(&day["minC"], self.fahrenheit)?;
        let high = degrees(&day["maxC"], self.fahrenheit)?;
        Some((low.min(high), low.max(high)))
      })
      .collect();
    let labels: Vec<_> = daily
      .iter()
      .map(|day| {
        let low = self.temperature(&day["minC"]);
        let high = self.temperature(&day["maxC"]);
        (self.day(day), format!("{low:>5} – {high:<5}"))
      })
      .collect();
    let [_, content] = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
    let [days, ranges, line, bars] = Layout::horizontal([
      Constraint::Length(widest(labels.iter().map(|(day, _)| day.as_str())) + 2),
      Constraint::Length(widest(labels.iter().map(|(_, range)| range.as_str()))),
      Constraint::Length(1),
      Constraint::Fill(1),
    ])
    .spacing(2)
    .areas(content);
    let label_rows = days.rows().zip(ranges.rows()).skip(1);
    for ((day_row, range_row), (day, range)) in label_rows.zip(labels) {
      // Aligned with the dates of the table, which follow the marker.
      frame.render_widget(Line::raw(format!("  {day}")), day_row);
      frame.render_widget(Line::styled(range, muted(theme)), range_row);
    }
    let Some(scale) = chart::Scale::new(limits.iter().flatten().copied(), bars.width) else {
      return;
    };
    let lines = vec![Line::styled("│", accent); usize::from(line.height) - 1];
    frame.render_widget(
      Paragraph::new(lines),
      Rect::new(line.x, line.y + 1, 1, line.height - 1),
    );
    let unit = if self.fahrenheit { "°F" } else { "°C" };
    let legend = format!(" {} = {}{unit} ", chart::BLOCK, scale.degrees_per_block);
    if title_width + display_width(&legend) + 2 < usize::from(title_area.width) {
      draw_right(frame, title_area, Line::styled(legend, muted(theme)));
    }

    let marks = scale.marks(unit);
    let mut rows = bars.rows();
    if let Some(axis) = rows.next() {
      for (column, mark) in &marks {
        let width = u16::try_from(display_width(mark)).unwrap_or(u16::MAX);
        let mark_area = Rect::new(axis.x + column, axis.y, width, 1).intersection(axis);
        frame.render_widget(Line::styled(mark.as_str(), muted(theme)), mark_area);
      }
    }
    for (row, limits) in rows.zip(limits) {
      for (column, _) in &marks {
        frame.buffer_mut()[(row.x + column, row.y)]
          .set_symbol("┊")
          .set_style(Style::new().fg(theme.border));
      }
      if let Some(limits) = limits {
        self.draw_range(frame, row, scale.blocks(limits), &scale, theme.accent);
      }
    }
  }

  fn draw_range(
    &self,
    frame: &mut Frame,
    row: Rect,
    blocks: std::ops::RangeInclusive<u16>,
    scale: &chart::Scale,
    color: Color,
  ) {
    for block in blocks {
      let left = row.x + block * scale.columns_per_block;
      let block_area = Rect::new(left, row.y, scale.filled_columns(), 1).intersection(row);
      for position in block_area.positions() {
        frame.buffer_mut()[position]
          .set_symbol(chart::BLOCK)
          .set_style(Style::new().fg(color));
      }
    }
  }
}
