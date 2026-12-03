//! Terminal UI rendering and interaction.
use argvus_control_center_core::config::AppConfig;
use argvus_control_center_core::navigation::HomeCardId;
use argvus_i18n::tr;
use argvus_tui::chrome::{draw_control_center_header, draw_footer, draw_help, draw_too_small};
use argvus_tui::scroll::thumb_position;
use argvus_tui::text::ellipsize;
use argvus_tui::{MIN_HEIGHT, MIN_WIDTH};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
  Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget,
  Widget,
};

use crate::app::{App, Route};
use crate::home::{HomeCategory, HomeDestination, HomeRow};

pub fn draw(app: &mut App, frame: &mut Frame) {
  argvus_tui::menu::set_right_to_left(
    app.lang.direction() == argvus_i18n::TextDirection::RightToLeft,
  );
  argvus_tui::filter_search::set_cursor_visible(app.search_cursor_visible);
  let area = frame.area();
  app.search_area = Rect::default();
  app.resize(area.width, area.height);
  if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
    draw_too_small(
      frame,
      area,
      &app.theme,
      tr(app.lang, "control_center.terminal_window_is_too_small"),
      tr(app.lang, "control_center.minimum_size"),
      tr(app.lang, "control_center.current_size"),
    );
    return;
  }

  let search_available = app.has_global_search();
  let compact = search_available && app.route != Route::Home;
  let content = if compact {
    let [header, content] =
      Layout::vertical([Constraint::Length(7), Constraint::Min(0)]).areas(area);
    frame.render_widget(
      Block::bordered()
        .border_style(Style::new().fg(app.theme.border_active))
        .bg(app.theme.background),
      header,
    );
    let inner = header.inner(Margin::new(1, 1));
    let [title, subtitle, field] = Layout::vertical([
      Constraint::Length(1),
      Constraint::Length(1),
      Constraint::Length(3),
    ])
    .areas(inner);
    draw_control_center_header(frame, title, &app.theme, "", None);
    frame.render_widget(
      Paragraph::new(tr(app.lang, "control_center.home_subtitle"))
        .style(Style::new().fg(app.theme.muted)),
      subtitle.inner(Margin::new(1, 0)),
    );
    draw_search(app, frame, field.inner(Margin::new(1, 0)));
    content
  } else {
    area
  };
  argvus_tui::chrome::set_compact_control_center_header(compact);
  argvus_tui::chrome::set_control_center_search_hint(
    search_available.then(|| format!("/ {}", tr(app.lang, "control_center.search_2c43ee"))),
  );
  match app.route {
    Route::Welcome => crate::welcome::draw_in(app, frame, content),
    Route::Home => draw_home(app, frame),
    Route::AppSettings => app
      .settings_hub
      .draw_in(frame, app.lang, &app.theme, content),
    Route::Config => app.config.draw_in(frame, content),
    Route::Launcher => app.launcher.draw_in(frame, app.lang, &app.theme, content),
    Route::Accessibility | Route::AssistiveTools => {
      let page = if app.route == Route::Accessibility {
        crate::assistive::Page::Accessibility
      } else {
        crate::assistive::Page::AssistiveTools
      };
      app
        .assistive
        .draw(page, frame, app.lang, &app.theme, content);
    }
    Route::Settings => {
      argvus_control_center_settings::ui::draw_in(&mut app.settings, frame, content)
    }
    #[cfg(feature = "about")]
    Route::About => argvus_control_center_about::ui::draw_in(&mut app.about, frame, content),
    #[cfg(feature = "hardware")]
    Route::Hardware => app.hardware.draw_in(frame, content),
    #[cfg(feature = "services")]
    Route::Services => app.services.draw_in(frame, content),
    #[cfg(feature = "dev-services")]
    Route::DevServices => app.dev_services.draw_in(frame, content),
    #[cfg(feature = "network")]
    Route::Network => app.network.draw_in(frame, content),
    #[cfg(feature = "audio")]
    Route::Audio => app.audio.draw_in(frame, content),
    #[cfg(feature = "bluetooth")]
    Route::Bluetooth => app.bluetooth.draw_in(frame, content),
    #[cfg(feature = "boot")]
    Route::Boot => app.boot.draw_in(frame, content),
    #[cfg(feature = "packages")]
    Route::Packages => app.packages.draw_in(frame, content),
    #[cfg(feature = "storage")]
    Route::Storage => app.storage.draw_in(frame, content),
    #[cfg(feature = "snapshot")]
    Route::Snapshot => app.snapshot.draw_in(frame, content),
    #[cfg(feature = "diagnostics")]
    Route::Diagnostics => app.diagnostics.draw_in(frame, content),
    #[cfg(feature = "power")]
    Route::Power => app.power.draw_in(frame, content),
    #[cfg(feature = "session")]
    Route::Session => app.session.draw_in(frame, content),
    #[cfg(feature = "displays")]
    Route::Displays => app.displays.draw_in(frame, content),
    #[cfg(feature = "appearance")]
    Route::Appearance => app.appearance.draw_in(frame, content),
    Route::Hyprland => crate::hyprland::draw_in(app, frame, content),
  }
  argvus_tui::chrome::set_control_center_search_hint(None);
  argvus_tui::chrome::set_compact_control_center_header(false);
  if app.welcome.active && app.route != Route::Welcome {
    let hint = tr(app.lang, "control_center.welcome_active_hint")
      .replace("{step}", &(app.welcome.selected + 1).to_string())
      .replace("{total}", &app.welcome.steps.len().to_string());
    frame.render_widget(
      Paragraph::new(hint).style(
        Style::default()
          .fg(app.theme.accent)
          .bg(app.theme.background),
      ),
      Rect::new(area.x + 1, area.y, area.width.saturating_sub(2), 1),
    );
  }
  if app.welcome.active && app.route != Route::Welcome {
    frame.render_widget(
      Paragraph::new(tr(
        app.lang,
        if app.welcome.next_blocked {
          "control_center.welcome_next_blocked"
        } else {
          "control_center.welcome_next"
        },
      ))
      .style(
        Style::default()
          .fg(app.theme.accent)
          .bg(app.theme.background),
      ),
      Rect::new(area.x, area.bottom().saturating_sub(1), area.width, 1),
    );
  }
  if search_available && app.route != Route::Home && app.search_active {
    frame.render_widget(ratatui::widgets::Clear, content);
    draw_results(app, frame, content);
  }
  if app.help {
    draw_help(
      frame,
      area,
      &app.theme,
      tr(app.lang, "control_center.help"),
      &app.help_lines(),
    );
  }
  if app.quit_blocked && app.has_pending_action() {
    frame.render_widget(
      Paragraph::new(tr(app.lang, "control_center.quit_operation_pending")).style(
        Style::default()
          .fg(app.theme.accent)
          .bg(app.theme.background),
      ),
      Rect::new(area.x, area.bottom().saturating_sub(1), area.width, 1),
    );
  }
}

fn draw_home(app: &mut App, frame: &mut Frame) {
  let area = frame.area();
  Block::new()
    .borders(Borders::ALL)
    .border_style(Style::new().fg(app.theme.border_active))
    .bg(app.theme.background)
    .render(area, frame.buffer_mut());
  let inner = area.inner(Margin::new(1, 1));
  let rows = Layout::vertical([
    Constraint::Length(1),
    Constraint::Length(1),
    Constraint::Length(3),
    Constraint::Min(1),
    Constraint::Length(1),
    Constraint::Length(1),
  ])
  .split(inner);
  draw_control_center_header(frame, rows[0], &app.theme, "", None);
  frame.render_widget(
    Paragraph::new(Line::from(Span::styled(
      tr(app.lang, "control_center.home_subtitle"),
      Style::new().fg(app.theme.muted),
    ))),
    rows[1].inner(Margin::new(1, 0)),
  );
  draw_search(app, frame, rows[2]);
  if app.search_active && !app.search_query.is_empty() {
    draw_results(app, frame, rows[3]);
  } else {
    draw_home_grid(app, frame, rows[3]);
  }
  draw_standalone_home_entries(app, frame, rows[4]);
  draw_footer(
    frame,
    rows[5],
    &app.theme,
    None,
    if app.search_active {
      tr(app.lang, "control_center.search_navigation_help")
    } else {
      tr(app.lang, "control_center.home_navigation_search_help")
    },
  );
}

fn draw_home_grid(app: &mut App, frame: &mut Frame, area: Rect) {
  draw_home_cards(app, frame, area);
}

fn draw_home_cards(app: &mut App, frame: &mut Frame, area: Rect) {
  let content = area.inner(Margin::new(1, 0));
  let columns = App::home_grid_columns(content.width);
  let cards = home_cards(app);
  let mut rows: Vec<Vec<&HomeCard>> = Vec::new();
  let mut current = Vec::new();
  for card in &cards {
    current.push(card);
    if current.len() == columns {
      rows.push(current);
      current = Vec::new();
    }
  }
  if !current.is_empty() {
    rows.push(current);
  }

  let row_heights: Vec<u16> = rows
    .iter()
    .map(|row| row.iter().map(|card| card_height(card)).max().unwrap_or(1))
    .collect();
  let selected_row = rows
    .iter()
    .position(|row| {
      row.iter().any(|card| {
        card
          .items
          .iter()
          .any(|(index, _, _)| *index == app.home_selected)
      })
    })
    .unwrap_or(0);
  let visible_height = content.height.max(1);
  let mut scroll = app.home_scroll.min(rows.len().saturating_sub(1));
  while selected_row < scroll {
    scroll = scroll.saturating_sub(1);
  }
  while selected_row > scroll
    && row_heights[scroll..=selected_row]
      .iter()
      .map(|height| *height as usize)
      .sum::<usize>()
      > visible_height as usize
  {
    scroll += 1;
  }
  app.home_scroll = scroll.min(rows.len().saturating_sub(1));

  let mut y = content.y;
  for (row_index, row) in rows.iter().enumerate().skip(app.home_scroll) {
    let height = row_heights[row_index];
    if y >= content.bottom() || y + height > content.bottom() {
      break;
    }
    let row_area = Rect::new(content.x, y, content.width, height);
    let constraints = vec![Constraint::Ratio(1, row.len() as u32); row.len()];
    for (card_area, card) in Layout::horizontal(constraints)
      .split(row_area)
      .iter()
      .zip(row)
    {
      draw_home_card(app, frame, *card_area, card);
    }
    y += height;
  }

  let total_height: usize = row_heights.iter().map(|height| *height as usize).sum();
  if total_height > visible_height as usize {
    let track = Rect {
      x: area.right().saturating_sub(1),
      y: content.y,
      width: 1,
      height: content.height,
    };
    if track.x >= content.x && track.width > 0 {
      // Rows have different heights, so the last offset is the first row from which
      // everything below fits; the thumb must reach the bottom exactly there.
      let max_scroll = last_home_scroll(&row_heights, visible_height as usize);
      let position = thumb_position(app.home_scroll, rows.len(), rows.len() - max_scroll);
      let mut state = ScrollbarState::new(rows.len()).position(position);
      Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(None)
        .end_symbol(None)
        .track_symbol(Some("│"))
        .thumb_style(Style::new().fg(app.theme.accent))
        .track_style(Style::new().fg(app.theme.border_active))
        .render(track, frame.buffer_mut(), &mut state);
    }
  }
}

/// Returns the smallest Home scroll offset from which every remaining card row fits in
/// `visible_height`, which is the last offset the Home can reach.
fn last_home_scroll(row_heights: &[u16], visible_height: usize) -> usize {
  let mut below = 0;
  for (index, height) in row_heights.iter().enumerate().rev() {
    below += usize::from(*height);
    if below > visible_height {
      return (index + 1).min(row_heights.len().saturating_sub(1));
    }
  }
  0
}

/// A Home card: its heading and the destinations it lists, in order.
#[derive(Debug, Clone)]
struct HomeCard {
  category: HomeCategory,
  items: Vec<(usize, &'static str, HomeDestination)>,
}

/// Builds the Home cards, one per heading of the catalog.
fn home_cards(app: &App) -> Vec<HomeCard> {
  let mut cards = Vec::new();
  let mut item_index = 0;
  let mut current: Option<HomeCard> = None;
  for row in app.home_rows() {
    match row {
      HomeRow::Header(category) => {
        if let Some(card) = current.take() {
          cards.push(card);
        }
        current = Some(HomeCard {
          category,
          items: Vec::new(),
        });
      }
      HomeRow::Item { label, destination } => {
        if let Some(card) = current.as_mut() {
          card.items.push((item_index, label, destination));
        }
        item_index += 1;
      }
      // Standalone entries are drawn below the cards, see `draw_standalone_home_entries`.
      HomeRow::Standalone { .. } => {
        if let Some(card) = current.take() {
          cards.push(card);
        }
        item_index += 1;
      }
    }
  }
  if let Some(card) = current {
    cards.push(card);
  }
  cards
}

/// Draws the entries listed outside the cards (Settings), one row below the grid.
fn draw_standalone_home_entries(app: &App, frame: &mut Frame, area: Rect) {
  let Some(label) = app.home_rows().iter().find_map(|row| match row {
    HomeRow::Standalone { label, .. } => Some(*label),
    _ => None,
  }) else {
    return;
  };
  // A standalone entry is always the last destination of the Home.
  let index = app.home_item_count().saturating_sub(1);
  let selected = app.home_selected == index;
  if selected {
    argvus_tui::announcements::add(tr(app.lang, label));
  }
  let style = if selected {
    Style::new()
      .fg(app.theme.selected_foreground)
      .bg(app.theme.selected_background)
      .add_modifier(Modifier::BOLD)
  } else {
    Style::new()
      .fg(app.theme.foreground)
      .bg(app.theme.background)
  };
  let text = format!(
    "{}{}{}",
    if selected { "> " } else { "  " },
    home_icon_for_item(HomeDestination::Settings),
    label
  );
  frame.render_widget(
    Paragraph::new(Line::from(Span::styled(
      ellipsize(&text, area.width.saturating_sub(2) as usize),
      style,
    ))),
    area,
  );
}

/// Rows a card needs: its border, heading, description, divider and one row per item.
fn card_height(card: &HomeCard) -> u16 {
  5 + card.items.len().max(1) as u16
}

/// Draws one Home card: border, icon and title, description, divider, items.
fn draw_home_card(app: &App, frame: &mut Frame, area: Rect, card: &HomeCard) {
  let selected = card
    .items
    .iter()
    .any(|(index, _, _)| *index == app.home_selected);
  let border = if selected {
    app.theme.border_active
  } else {
    app.theme.border
  };
  let width = area.width.saturating_sub(2) as usize;
  let title = format!(
    "{}{}",
    argvus_tui::icons::icon_label(AppConfig::icon(card.category.glyph), ""),
    card.category.title
  );
  let header_lines = vec![
    Line::from(Span::styled(
      ellipsize(&title, width),
      Style::new()
        .fg(app.theme.accent)
        .add_modifier(Modifier::BOLD),
    )),
    Line::from(Span::styled(
      ellipsize(card.category.description, width),
      Style::new().fg(app.theme.muted),
    )),
    Line::from(Span::styled(
      "─".repeat(width),
      Style::new().fg(app.theme.border),
    )),
  ];
  frame.render_widget(
    Block::bordered()
      .border_style(Style::new().fg(border))
      .bg(app.theme.background),
    area,
  );
  let header_area = Rect::new(
    area.x + 1,
    area.y + 1,
    area.width.saturating_sub(2),
    3.min(area.height.saturating_sub(2)),
  );
  frame.render_widget(Paragraph::new(header_lines), header_area);
  let item_area = Rect::new(
    area.x + 1,
    area.y + 4,
    area.width.saturating_sub(2),
    area.height.saturating_sub(5),
  );
  for (index, item) in card.items.iter().enumerate() {
    let Ok(row) = u16::try_from(index) else {
      break;
    };
    if row >= item_area.height {
      break;
    }
    let item_rect = Rect::new(item_area.x, item_area.y + row, item_area.width, 1);
    let is_selected = item.0 == app.home_selected;
    if is_selected {
      argvus_tui::announcements::add(&item.1);
    }
    let style = if is_selected {
      Style::new()
        .fg(app.theme.selected_foreground)
        .bg(app.theme.selected_background)
        .add_modifier(Modifier::BOLD)
    } else {
      Style::new().fg(app.theme.foreground)
    };
    let text = format!(
      "{}{}{}",
      if is_selected { "> " } else { "  " },
      home_icon_for_item(item.2),
      item.1
    );
    frame.render_widget(
      Paragraph::new(Line::from(Span::styled(
        ellipsize(&text, item_rect.width.saturating_sub(1) as usize),
        style,
      ))),
      item_rect,
    );
  }
}

fn draw_results(app: &App, frame: &mut Frame, area: Rect) {
  let mut lines: Vec<Line<'static>> = vec![Line::from(Span::styled(
    format!("  {}", tr(app.lang, "control_center.search_results")),
    Style::new()
      .fg(app.theme.accent)
      .add_modifier(Modifier::BOLD),
  ))];
  if let Some(message) = &app.search_notice {
    lines.push(Line::from(message.clone()));
  }
  if app.search_result_ids.is_empty() {
    lines.push(Line::from(Span::styled(
      format!("  {}", tr(app.lang, "control_center.search_no_results")),
      Style::new().fg(app.theme.muted),
    )));
  } else {
    for (index, id) in app.search_result_ids.iter().enumerate().skip(
      app
        .search_selected
        .saturating_sub(usize::from(area.height.saturating_sub(4))),
    ) {
      if let Some(entry) = app
        .search_registry
        .entries()
        .iter()
        .find(|entry| &entry.id == id)
      {
        let is_selected = index == app.search_selected;
        let parent = search_category(app.lang, &entry.category);
        let label = if parent.is_empty() || parent == entry.title {
          entry.title.clone()
        } else {
          format!("{parent} > {}", entry.title)
        };
        if is_selected {
          argvus_tui::announcements::add(&label);
        }
        let style = if is_selected {
          Style::new()
            .fg(app.theme.selected_foreground)
            .bg(app.theme.selected_background)
            .add_modifier(Modifier::BOLD)
        } else {
          Style::new().fg(app.theme.foreground)
        };
        lines.push(
          Line::from(Span::styled(
            format!(
              " {} {}",
              if is_selected { ">" } else { " " },
              ellipsize(&label, area.width.saturating_sub(6) as usize)
            ),
            style,
          ))
          .style(style),
        );
      }
    }
  }
  frame.render_widget(Paragraph::new(lines), area.inner(Margin::new(2, 1)));
}

fn draw_search(app: &mut App, frame: &mut Frame, area: ratatui::layout::Rect) {
  app.search_area = if app.route == Route::Home {
    area.inner(Margin::new(1, 0))
  } else {
    area
  };
  let value = &app.search_query;
  let style = if app.search_active {
    Style::new()
      .fg(app.theme.foreground)
      .bg(app.theme.background)
  } else {
    Style::new().fg(app.theme.muted).bg(app.theme.background)
  };
  let width = app.search_area.width.saturating_sub(2) as usize;
  let prefix = format!("[/] {}: ", tr(app.lang, "control_center.search_2c43ee"));
  let prefix_width = argvus_tui::text::display_width(&prefix);
  let cursor_width = usize::from(app.search_active && app.search_cursor_visible);
  let value_width = width.saturating_sub(prefix_width + cursor_width);
  let value = ellipsize(value, value_width);
  let cursor = if app.search_active && app.search_cursor_visible {
    Span::styled(
      "▌",
      Style::new().fg(app.theme.accent).bg(app.theme.background),
    )
  } else {
    Span::raw("")
  };
  let value_span = Span::styled(value, style);
  frame.render_widget(
    Paragraph::new(Line::from(vec![
      Span::styled(
        prefix,
        Style::new()
          .fg(app.theme.accent)
          .add_modifier(Modifier::BOLD),
      ),
      value_span,
      cursor,
    ]))
    .style(style)
    .block(
      Block::bordered().border_style(Style::new().fg(if app.search_active {
        app.theme.border_active
      } else {
        app.theme.border
      })),
    ),
    app.search_area,
  );
}

fn home_icon_for_item(destination: HomeDestination) -> String {
  let icon = AppConfig::icon(destination.glyph());
  argvus_tui::icons::icon_label(icon, "")
}

fn search_category(lang: argvus_i18n::Lang, category: &str) -> String {
  // A card category shares its label with the Home and the breadcrumbs.
  if let Some(card) = HomeCardId::from_search_category(category) {
    return card.label(lang).to_string();
  }
  // Hyprland is a page inside the Desktop & Input card, so its results keep
  // that root, as the breadcrumb of the Hyprland pages does.
  if category == "hyprland" {
    return format!(
      "{} > {}",
      HomeCardId::DesktopInput.label(lang),
      tr(lang, "control_center.hyprland")
    );
  }
  let key = format!("control_center.{category}");
  let translated = tr(lang, &key);
  if translated == key {
    category.to_string()
  } else {
    translated.to_string()
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn welcome_and_about_use_the_full_area_without_search() {
    use ratatui::{Terminal, backend::TestBackend};
    let mut routes = vec![InitialRoute::Welcome];
    #[cfg(feature = "about")]
    routes.push(InitialRoute::About(argvus_control_center_about::Tab::About));
    for route in routes {
      let mut app = App::with_lang(route, argvus_i18n::Lang::for_locale("en-US"));
      let mut terminal = Terminal::new(TestBackend::new(100, 32)).unwrap();
      terminal.draw(|frame| draw(&mut app, frame)).unwrap();
      assert!(app.search_area.is_empty());
      assert!(!app.can_focus_search());
      let text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect();
      assert!(!text.contains("/ Search"));
    }
  }

  #[cfg(feature = "appearance")]
  #[test]
  fn taskbar_header_precedes_search_and_content() {
    use ratatui::{Terminal, backend::TestBackend};
    let mut app = App::with_lang(InitialRoute::Home, argvus_i18n::Lang::for_locale("en-US"));
    app.open_search_route("appearance/taskbar");
    let mut terminal = Terminal::new(TestBackend::new(100, 32)).unwrap();
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    let lines: Vec<String> = (0..32)
      .map(|y| (0..100).map(|x| buffer[(x, y)].symbol()).collect())
      .collect();
    let row = |text: &str| lines.iter().position(|line| line.contains(text)).unwrap();
    assert!(row("Control Center") < row("System settings and desktop management"));
    assert!(row("System settings and desktop management") < row("Search:"));
    assert!(row("Search:") < row("Appearance > Taskbar"));
    assert!(row("Appearance > Taskbar") < row("Transparency"));
  }

  #[test]
  fn search_hint_is_present_on_home_and_inner_pages() {
    use ratatui::{Terminal, backend::TestBackend};
    for route in [
      InitialRoute::Home,
      InitialRoute::Settings(argvus_control_center_settings::Page::UsersGroups),
    ] {
      let mut app = App::with_lang(route, argvus_i18n::Lang::for_locale("en-US"));
      let mut terminal = Terminal::new(TestBackend::new(100, 32)).unwrap();
      terminal.draw(|frame| draw(&mut app, frame)).unwrap();
      let text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect();
      assert!(text.contains("/ Search"));
    }
  }

  #[test]
  fn last_home_scroll_is_the_first_row_from_which_the_rest_fits() {
    // Rows of 6, 6, 4 and 4 lines in 10 visible lines: rows 2 and 3 fit together.
    assert_eq!(super::last_home_scroll(&[6, 6, 4, 4], 10), 2);
    assert_eq!(super::last_home_scroll(&[3, 3], 10), 0);
    // A last row taller than the view is still reachable on its own.
    assert_eq!(super::last_home_scroll(&[4, 12], 10), 1);
  }

  use super::*;
  use crate::app::InitialRoute;
  use ratatui::{Terminal, backend::TestBackend};

  #[test]
  /// A search card label and a breadcrumb card label come from the same
  /// `HomeCardId`, so they read the same in en-US and pt-BR.
  fn search_and_breadcrumbs_share_card_names() {
    for lang in [
      argvus_i18n::Lang::for_locale("en-US"),
      argvus_i18n::Lang::for_locale("pt-BR"),
    ] {
      for card in HomeCardId::ALL {
        let category = card.title_key().strip_prefix("control_center.").unwrap();
        assert_eq!(
          search_category(lang, category),
          card.label(lang),
          "{card:?}"
        );
      }
    }
  }

  #[test]
  fn home_renders_existing_and_phase_two_destinations() {
    let mut app = App::with_lang(InitialRoute::Home, argvus_i18n::Lang::for_locale("en-US"));
    let mut terminal = Terminal::new(TestBackend::new(90, 32)).unwrap();
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    let text = terminal
      .backend()
      .buffer()
      .content
      .iter()
      .map(|cell| cell.symbol())
      .collect::<String>();
    assert!(text.contains("ARGVUS"));
    assert!(text.contains("Control Center"));
    assert!(text.contains("Search"));
  }

  #[test]
  fn domain_pages_use_the_shared_chrome() {
    // Rendering fixtures use a fixed language, independent of the user preference.
    let cases: [(Route, &str); _] = [
      #[cfg(feature = "network")]
      (Route::Network, "Network"),
      #[cfg(feature = "boot")]
      (Route::Boot, "Boot"),
      #[cfg(feature = "packages")]
      (Route::Packages, "Packages"),
    ];
    for (route, marker) in cases {
      let mut app = App::with_lang(InitialRoute::Home, argvus_i18n::Lang::for_locale("en-US"));
      app.route = route;
      let mut terminal = Terminal::new(TestBackend::new(90, 25)).unwrap();
      terminal.draw(|frame| draw(&mut app, frame)).unwrap();
      let text = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
      assert!(text.contains("ARGVUS"));
      assert!(text.contains(marker));
      assert!(text.contains("Enter"));
      assert!(!text.contains("┌ Network") && !text.contains("┌ Boot"));
    }
  }

  #[test]
  fn home_renders_the_live_global_query_and_result() {
    let mut app = App::new(InitialRoute::Home);
    app.begin_global_search();
    app.update_global_search("wifi".into());
    let mut terminal = Terminal::new(TestBackend::new(90, 32)).unwrap();
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    let text = terminal
      .backend()
      .buffer()
      .content
      .iter()
      .map(|cell| cell.symbol())
      .collect::<String>();
    assert!(text.contains("wifi"));
    assert_eq!(text.contains("Wi-Fi"), cfg!(feature = "network"));
    assert!(text.contains("▌"));
  }

  #[test]
  fn config_screen_renders_with_chrome_and_checkbox() {
    let mut app = App::with_lang(InitialRoute::Home, argvus_i18n::Lang::for_locale("en-US"));
    app.route = Route::Config;
    let mut terminal = Terminal::new(TestBackend::new(90, 24)).unwrap();
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    let text = terminal
      .backend()
      .buffer()
      .content
      .iter()
      .map(|cell| cell.symbol())
      .collect::<String>();
    assert!(text.contains("ARGVUS"));
    assert!(text.contains("Style"));
    assert!(text.contains("[x]") || text.contains("[ ]"));
    assert!(text.contains("Icons"));
  }

  #[cfg(feature = "apps")]
  #[test]
  fn the_key_pages_on_the_home_have_an_icon() {
    // A Home row without a glyph looks broken next to the others; the SSH and
    // GPG key pages are the ones that were missing theirs.
    assert!(!HomeDestination::SshKeys.glyph().is_empty(), "SSH keys");
    assert!(!HomeDestination::GpgKeys.glyph().is_empty(), "GPG keys");
  }
  #[test]
  fn warnings_follow_administrative_routes_and_survive_welcome() {
    use argvus_control_center_settings::Page;
    let cases = [
      (InitialRoute::Settings(Page::SystemLocales), true),
      (InitialRoute::Settings(Page::RegionalLocale), false),
      (InitialRoute::Settings(Page::User), true),
      (InitialRoute::Config, true),
      #[cfg(feature = "services")]
      (
        InitialRoute::Services(argvus_control_center_services::ServicePage::System),
        true,
      ),
      #[cfg(feature = "services")]
      (
        InitialRoute::Services(argvus_control_center_services::ServicePage::User),
        false,
      ),
      #[cfg(feature = "hardware")]
      (
        InitialRoute::Hardware(argvus_control_center_hardware::HardwarePage::Cpu),
        true,
      ),
      #[cfg(feature = "hardware")]
      (
        InitialRoute::Hardware(argvus_control_center_hardware::HardwarePage::Summary),
        false,
      ),
      #[cfg(feature = "network")]
      (
        InitialRoute::Network(argvus_control_center_network::NetworkPage::Dns),
        true,
      ),
      #[cfg(feature = "network")]
      (
        InitialRoute::Network(argvus_control_center_network::NetworkPage::Proxy),
        false,
      ),
      #[cfg(feature = "boot")]
      (
        InitialRoute::Boot(argvus_control_center_boot::BootPage::Bootloader),
        true,
      ),
      #[cfg(feature = "boot")]
      (
        InitialRoute::Boot(argvus_control_center_boot::BootPage::Summary),
        false,
      ),
      #[cfg(feature = "packages")]
      (
        InitialRoute::Packages(argvus_control_center_packages::PackagesPage::Cache),
        true,
      ),
      #[cfg(feature = "packages")]
      (
        InitialRoute::Packages(argvus_control_center_packages::PackagesPage::History),
        false,
      ),
      #[cfg(feature = "snapshot")]
      (InitialRoute::Snapshot, true),
      #[cfg(feature = "power")]
      (InitialRoute::Power, true),
    ];
    for (width, height) in [(60, 18), (100, 30)] {
      for (route, required) in cases {
        let mut app = App::new(route);
        app.settings.error_modal = None;
        app.welcome.active = true;
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(&mut app, frame)).unwrap();
        let lines: Vec<String> = terminal
          .backend()
          .buffer()
          .content
          .chunks(width as usize)
          .map(|row| row.iter().map(|cell| cell.symbol()).collect())
          .collect();
        let warning = lines.iter().position(|row| row.contains("[WARN]"));
        assert_eq!(
          warning.is_some(),
          required,
          "{route:?} {width}x{height}: {lines:?}"
        );
        if let Some(warning) = warning {
          #[cfg(feature = "packages")]
          let packages_footer = matches!(route, InitialRoute::Packages(_));
          #[cfg(not(feature = "packages"))]
          let packages_footer = false;
          let bottom_limit = height as usize - if packages_footer { 1 } else { 2 };
          assert!(warning < bottom_limit, "{route:?}: {lines:?}");
        }
        assert!(!lines.join("").contains("control_center."), "{route:?}");
        assert!(lines[height as usize - 1].contains("F6"));
      }
    }
  }
}
