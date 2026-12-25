//! Module declarations for the `ui` subsystem of the Settings pages.
pub mod layout;
pub mod popup;
pub mod search;

use argvus_control_center_core::config::AppConfig;
use argvus_tui::action_buttons::ActionButton;
use argvus_tui::menu::{MenuStyle, Row, draw_menu};
use argvus_tui::screen::Screen;
use argvus_tui::scroll::thumb_position;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{
  Block, Borders, Clear, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap,
};

use crate::app::{App, MIN_HEIGHT, MIN_WIDTH};
use crate::i18n::tr;
use crate::item::Item;
use crate::navigation::Page;

pub fn draw(app: &mut App, frame: &mut Frame) {
  draw_in(app, frame, frame.area());
}

pub fn draw_in(app: &mut App, frame: &mut Frame, area: Rect) {
  app.resize(area.width, area.height);
  if app.too_small() {
    draw_too_small(app, frame, area);
    return;
  }
  app.focus_only_actions();

  let PageContent {
    rows,
    actions,
    focused_action,
    hints,
  } = page_content(app);
  let buttons: Vec<ActionButton> = actions.iter().map(ActionButton::from_row).collect();
  let breadcrumb = app.breadcrumb();
  let context = search::context(app);
  let status = search::status(app);
  let mut screen = Screen::new(&app.theme, app.lang, &breadcrumb, &hints)
    .context(&context)
    .admin(app.page().requires_admin())
    .filter(search::filter(app))
    .actions(&buttons, focused_action)
    .status(status.as_ref());
  // The path says "create"; the same form also edits an existing shortcut.
  if app.page() == Page::CustomShortcut && app.custom_shortcut_is_existing() {
    screen = screen.title(tr(app.lang, "control_center.edit_shortcut"));
  }
  let areas = screen.draw(frame, area);
  app.filter_area = areas.filter;
  draw_list(app, frame, areas.body, &rows);

  if app.hostname_editing {
    popup::draw_hostname_input(frame, area, app);
  }
  if let Some(editor) = &app.admin.editor {
    editor.draw(frame, area, app);
  }
  if let Some(message) = app.error_modal.as_deref() {
    popup::draw_error(frame, area, app, message);
  }
  popup::draw_confirmation(frame, area, app);
  draw_task_window(app, frame, area);
}

/// The parts of a page that change with its content.
struct PageContent {
  rows: Vec<Row<Item>>,
  actions: Vec<Row<Item>>,
  focused_action: Option<usize>,
  hints: String,
}

fn page_content(app: &App) -> PageContent {
  let mut rows = app.rows();
  if !crate::administration::is_user_form(app.page()) {
    return PageContent {
      rows,
      actions: app.action_rows(),
      focused_action: app.action_cursor(),
      hints: app.footer(),
    };
  }
  // The account form keeps its fields and its actions in one list; the rows
  // after the section are the buttons of the bar.
  let actions_at = rows
    .iter()
    .position(|row| row.is_section())
    .unwrap_or(rows.len());
  let mut actions = rows.split_off(actions_at);
  actions.retain(|row| row.id().is_some());
  PageContent {
    rows,
    actions,
    focused_action: app.user_button_cursor(),
    hints: tr(app.lang, "control_center.user_page_keys").to_owned(),
  }
}

fn draw_list(app: &mut App, frame: &mut Frame, area: Rect, rows: &[Row<Item>]) {
  app.set_viewport(area.height as usize);
  // The key lists have a scrollbar: a key block is several rows tall, so the
  // end of the list is easy to miss. The bar takes one column of the list only
  // when the rows do not fit.
  let scrollable =
    matches!(app.page(), Page::SshKeys | Page::GpgKeyList) && rows.len() > area.height as usize;
  let [menu_area, scrollbar_area] =
    Layout::horizontal([Constraint::Min(0), Constraint::Length(scrollable.into())]).areas(area);
  draw_menu(
    frame,
    menu_area,
    &app.theme,
    rows,
    &mut app.navigation.current_mut().menu,
    MenuStyle {
      icons: AppConfig::icons_enabled(),
    },
  );
  if !scrollable {
    return;
  }
  // The widget reaches the bottom of its track only at position
  // `content_length - 1`, while the list's last scroll offset is
  // `rows - viewport`. Map the offset onto the widget's range, so the thumb
  // ends at the bottom exactly when the list shows its last row.
  let viewport = menu_area.height as usize;
  let position = thumb_position(app.navigation.current().menu.offset(), rows.len(), viewport);
  let mut scrollbar_state = ScrollbarState::new(rows.len())
    .viewport_content_length(viewport)
    .position(position);
  frame.render_stateful_widget(
    Scrollbar::new(ScrollbarOrientation::VerticalRight),
    scrollbar_area,
    &mut scrollbar_state,
  );
}

fn draw_task_window(app: &App, frame: &mut Frame, area: Rect) {
  if !app.task_open {
    return;
  }
  let Some(live) = &app.task_live else {
    return;
  };
  let popup = layout::centered(
    area,
    crate::app::TASK_POPUP_WIDTH,
    crate::app::TASK_POPUP_HEIGHT,
  );
  let window = live.window(
    crate::app::task_line_rows,
    app.task_scroll.into(),
    popup.height.into(),
  );
  let shown_total = window.total.max(1);
  let current = (app.task_scroll as usize + 1).min(shown_total);
  frame.render_widget(Clear, popup);
  frame.render_widget(
    Paragraph::new(window.text)
      .block(
        Block::new()
          .borders(Borders::ALL)
          .title(Line::styled(
            format!(
              " {} · {} {} {} {} ",
              tr(app.lang, "control_center.process"),
              tr(app.lang, "control_center.line"),
              current,
              tr(app.lang, "control_center.of"),
              shown_total,
            ),
            Style::new().fg(app.theme.accent),
          ))
          .border_style(Style::new().fg(app.theme.border_active))
          .style(
            Style::new()
              .bg(app.theme.background)
              .fg(app.theme.foreground),
          )
          .title_bottom(Line::from(tr(
            app.lang,
            "control_center.scroll_pgup_pgdn_home_end_esc_close",
          ))),
      )
      .scroll((window.skip, 0))
      .wrap(Wrap { trim: false }),
    popup,
  );
}

fn draw_too_small(app: &App, frame: &mut Frame, area: Rect) {
  let width = area.width.min(52);
  let height = area.height.min(7);
  let popup = layout::centered(area, width, height);
  frame.render_widget(Clear, popup);
  let text = format!(
    "{}\n\n{}: {MIN_WIDTH}x{MIN_HEIGHT}\n{}: {}x{}",
    tr(app.lang, "control_center.terminal_window_is_too_small"),
    tr(app.lang, "control_center.minimum_size"),
    tr(app.lang, "control_center.current_size"),
    area.width,
    area.height
  );
  frame.render_widget(
    Paragraph::new(text).alignment(Alignment::Center).block(
      Block::bordered()
        .border_style(Style::new().fg(app.theme.error))
        .style(
          Style::new()
            .bg(app.theme.background)
            .fg(app.theme.foreground),
        ),
    ),
    popup,
  );
}

#[cfg(test)]
mod tests;
