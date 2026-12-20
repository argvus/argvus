//! Shared action buttons bar rendering.
//!
//! Action buttons are a horizontal bar of buttons with icon, label, and keyboard shortcut.
//! They are ideal for action menus like user management or confirmation dialogs.
use argvus_theme::Theme;
use crossterm::event::KeyCode;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::buttons::{Button, ButtonKind};
use crate::menu::{Row, RowKind};

/// Cells between two buttons of a bar.
const BUTTON_GAP: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionButtonKind {
  Primary,
  Secondary,
  Danger,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionButton {
  pub icon: String,
  pub label: String,
  pub shortcut: String,
  pub kind: ActionButtonKind,
}

impl ActionButton {
  pub fn new(
    icon: impl Into<String>,
    label: impl Into<String>,
    shortcut: impl Into<String>,
    kind: ActionButtonKind,
  ) -> Self {
    Self {
      icon: icon.into(),
      label: label.into(),
      shortcut: shortcut.into(),
      kind,
    }
  }

  /// Sets kind to Primary.
  pub fn primary(
    icon: impl Into<String>,
    label: impl Into<String>,
    shortcut: impl Into<String>,
  ) -> Self {
    Self::new(icon, label, shortcut, ActionButtonKind::Primary)
  }

  /// Sets kind to Secondary.
  pub fn secondary(
    icon: impl Into<String>,
    label: impl Into<String>,
    shortcut: impl Into<String>,
  ) -> Self {
    Self::new(icon, label, shortcut, ActionButtonKind::Secondary)
  }

  /// Sets kind to Danger.
  pub fn danger(
    icon: impl Into<String>,
    label: impl Into<String>,
    shortcut: impl Into<String>,
  ) -> Self {
    Self::new(icon, label, shortcut, ActionButtonKind::Danger)
  }

  /// The button of a page action described as a menu row. A disabled row gives
  /// a dimmed button, which the bar never focuses.
  pub fn from_row<Id>(row: &Row<Id>) -> Self {
    let kind = if !row.is_selectable() {
      ActionButtonKind::Secondary
    } else if row.kind() == RowKind::Destructive {
      ActionButtonKind::Danger
    } else {
      ActionButtonKind::Primary
    };
    Self::new(
      if crate::screen::control_center_controls() {
        row.icon_glyph().unwrap_or("")
      } else {
        ""
      },
      row.label(),
      "",
      kind,
    )
  }

  /// Text inside the brackets: the label, after its icon when there is one.
  fn caption(&self) -> String {
    if crate::screen::control_center_controls() {
      return if self.icon.is_empty() {
        format!("  {}  ", self.label)
      } else {
        format!("  {} {}  ", self.icon, self.label)
      };
    }
    if self.icon.is_empty() {
      format!("[ {} ]", self.label)
    } else {
      format!("[ {} {} ]", self.icon, self.label)
    }
  }
}

impl From<Button> for ActionButton {
  fn from(button: Button) -> Self {
    let kind = match button.kind {
      ButtonKind::Primary | ButtonKind::Secondary => ActionButtonKind::Primary,
      ButtonKind::Danger => ActionButtonKind::Danger,
    };
    Self::new("", button.label, "", kind)
  }
}

/// Indexes of the rows whose button can take the focus.
pub fn enabled_indexes<Id>(rows: &[Row<Id>]) -> Vec<usize> {
  rows
    .iter()
    .enumerate()
    .filter(|(_, row)| row.is_selectable())
    .map(|(index, _)| index)
    .collect()
}

/// Takes the page actions out of `rows`: the first list stays in the menu, the
/// second one goes to the action bar, both in their original order. A title or
/// separator left with nothing under it goes away with its actions.
pub fn split_page_actions<Id>(
  rows: Vec<Row<Id>>,
  is_page_action: impl Fn(&Id) -> bool,
) -> (Vec<Row<Id>>, Vec<Row<Id>>) {
  let mut list = Vec::with_capacity(rows.len());
  let mut actions = Vec::new();
  let mut took_action = false;
  for row in rows {
    if row.id().is_some_and(&is_page_action) {
      actions.push(row);
      took_action = true;
      continue;
    }
    if took_action && is_heading(&row) {
      drop_empty_headings(&mut list);
    }
    took_action = false;
    list.push(row);
  }
  if took_action {
    drop_empty_headings(&mut list);
  }
  (list, actions)
}

/// A plain title or separator. A collapsible title has an id and stays.
fn is_heading<Id>(row: &Row<Id>) -> bool {
  row.kind() == RowKind::Separator && row.id().is_none()
}

fn drop_empty_headings<Id>(list: &mut Vec<Row<Id>>) {
  while list.last().is_some_and(is_heading) {
    list.pop();
  }
}

/// Cells the buttons take on one line.
pub fn single_line_width(buttons: &[ActionButton]) -> usize {
  buttons.iter().map(item_width).sum::<usize>() + BUTTON_GAP * buttons.len().saturating_sub(1)
}

/// What a key press did to the action bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionEvent<Id> {
  /// The key belongs to the page.
  None,
  /// The bar used the key to move the focus.
  Moved,
  /// The focused button was pressed; the page runs it as the row with this id.
  Run(Id),
}

/// Keyboard focus of an action bar placed under a list. The list has the
/// focus by default; `Tab` moves it to the bar, where `←/→` step through the
/// enabled buttons and the cursor holds the index of the focused one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActionFocus {
  cursor: Option<usize>,
}

impl ActionFocus {
  /// Index of the focused button, or `None` while the list has the focus.
  pub fn cursor(self) -> Option<usize> {
    self.cursor
  }

  /// Gives the focus back to the list.
  pub fn focus_list(&mut self) {
    self.cursor = None;
  }

  /// `←/→`: the first press only moves the focus to the first enabled
  /// button; later presses step through `enabled`, wrapping around.
  /// `enabled` lists the indexes of the selectable buttons, in order.
  pub fn move_by(&mut self, backwards: bool, enabled: &[usize]) {
    let Some(&first) = enabled.first() else {
      return;
    };
    let Some(current) = self.cursor else {
      self.cursor = Some(first);
      return;
    };
    let next = if backwards {
      enabled
        .iter()
        .rev()
        .find(|&&index| index < current)
        .or(enabled.last())
    } else {
      enabled
        .iter()
        .find(|&&index| index > current)
        .or(enabled.first())
    };
    if let Some(&index) = next {
      self.cursor = Some(index);
    }
  }

  /// Interprets a key for the bar made of `rows`. `Tab` switches between the
  /// list and each enabled button, `←/→` wrap within the bar, `Enter` and `Space` run
  /// the focused one. A list key gives the focus back to the list, which must
  /// then handle that same key.
  pub fn handle<Id: Copy>(&mut self, key: KeyCode, rows: &[Row<Id>]) -> ActionEvent<Id> {
    let enabled = enabled_indexes(rows);
    // A refresh may have disabled or removed the focused button. A key meant
    // for it must not reach the list, where Enter would run the selected row.
    if self.cursor.is_some_and(|index| !enabled.contains(&index)) {
      self.focus_list();
      if matches!(
        key,
        KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Left | KeyCode::Right
      ) {
        return ActionEvent::Moved;
      }
    }
    match key {
      KeyCode::Tab | KeyCode::BackTab if !rows.is_empty() => {
        self.cycle(key == KeyCode::BackTab, &enabled);
        ActionEvent::Moved
      }
      KeyCode::Left | KeyCode::Right if self.cursor.is_some() => {
        self.move_by(key == KeyCode::Left, &enabled);
        ActionEvent::Moved
      }
      KeyCode::Enter | KeyCode::Char(' ') => self
        .cursor
        .and_then(|index| rows.get(index))
        .and_then(Row::id)
        .map_or(ActionEvent::None, |&id| ActionEvent::Run(id)),
      // `Esc` leaves the page, so the next one starts on its list.
      KeyCode::Esc
      | KeyCode::Up
      | KeyCode::Down
      | KeyCode::PageUp
      | KeyCode::PageDown
      | KeyCode::Home
      | KeyCode::End
      | KeyCode::Backspace
      | KeyCode::Char(_) => {
        self.focus_list();
        ActionEvent::None
      }
      _ => ActionEvent::None,
    }
  }

  /// Traverses the list and enabled actions as one focus cycle.
  pub fn cycle(&mut self, backwards: bool, enabled: &[usize]) {
    self.cursor = next_action_focus(self.cursor, backwards, enabled.iter().copied());
  }
}

/// Returns the next button in tab order, or the list at either end.
pub fn next_action_focus(
  current: Option<usize>,
  backwards: bool,
  mut enabled: impl DoubleEndedIterator<Item = usize>,
) -> Option<usize> {
  if backwards {
    enabled
      .rev()
      .find(|&index| current.is_none_or(|current| index < current))
  } else {
    enabled.find(|&index| current.is_none_or(|current| index > current))
  }
}

pub fn height(buttons: &[ActionButton], width: u16) -> u16 {
  if buttons.is_empty() {
    return 0;
  }
  let mut lines = 1usize;
  let mut line_width = 0usize;
  for button in buttons {
    let item = item_width(button);
    if line_width == 0 {
      line_width = item;
    } else if line_width + BUTTON_GAP + item > width as usize {
      lines += 1;
      line_width = item;
    } else {
      line_width += BUTTON_GAP + item;
    }
  }
  lines as u16
}

pub fn draw(
  frame: &mut Frame,
  area: Rect,
  buttons: &[ActionButton],
  selected: usize,
  theme: &Theme,
) {
  draw_aligned(frame, area, buttons, selected, theme, Alignment::Left);
}

/// Like `draw`, with the rows of buttons aligned as `align` (for example centered).
pub fn draw_aligned(
  frame: &mut Frame,
  area: Rect,
  buttons: &[ActionButton],
  selected: usize,
  theme: &Theme,
  align: Alignment,
) {
  draw_bar(
    frame,
    area,
    buttons,
    selected,
    theme,
    align,
    Some(theme.surface),
  );
}

/// Like `draw_aligned`, but painted without a background: the bar shows
/// whatever the page drew underneath it.
pub fn draw_aligned_transparent(
  frame: &mut Frame,
  area: Rect,
  buttons: &[ActionButton],
  selected: usize,
  theme: &Theme,
  align: Alignment,
) {
  draw_bar(frame, area, buttons, selected, theme, align, None);
}

fn draw_bar(
  frame: &mut Frame,
  area: Rect,
  buttons: &[ActionButton],
  selected: usize,
  theme: &Theme,
  align: Alignment,
  background: Option<Color>,
) {
  if buttons.is_empty() || area.width == 0 || area.height == 0 {
    return;
  }
  let mut lines: Vec<Line<'static>> = Vec::new();
  let mut current: Vec<Span<'static>> = Vec::new();
  let mut line_width = 0usize;

  for (index, button) in buttons.iter().enumerate() {
    let mut button_display = button.caption();
    if crate::screen::control_center_controls() && index == selected {
      if crate::menu::is_right_to_left() {
        let last = button_display.len() - 1;
        button_display.replace_range(last.., "<");
      } else {
        button_display.replace_range(..1, ">");
      }
    }
    let item_total = item_width(button);

    if line_width > 0 && line_width + BUTTON_GAP + item_total > area.width as usize {
      lines.push(Line::from(std::mem::take(&mut current)));
      line_width = 0;
    }

    if line_width > 0 {
      current.push(Span::raw(" ".repeat(BUTTON_GAP)));
      line_width += BUTTON_GAP;
    }

    let featured = crate::screen::control_center_controls()
      && selected == usize::MAX
      && index == 0
      && button.kind == ActionButtonKind::Primary;
    let mut button_style = style_for(button, index == selected || featured, theme);
    if crate::screen::control_center_controls() && index != selected && !featured {
      button_style = button_style.bg(theme.surface);
    }

    current.push(Span::styled(button_display, button_style));
    if !button.shortcut.is_empty() {
      let shortcut_display = format!("[{}]", button.shortcut);
      current.push(Span::raw(" "));
      current.push(Span::styled(shortcut_display, Style::new().fg(theme.muted)));
    }

    line_width += item_total;
  }

  if !current.is_empty() {
    lines.push(Line::from(current));
  }

  while lines.len() < area.height as usize {
    lines.push(Line::from(""));
  }

  frame.render_widget(
    Paragraph::new(lines)
      .alignment(align)
      .style(background.map_or_else(Style::new, |color| Style::new().bg(color))),
    area,
  );
}

/// Width of one button with its shortcut; a button without a shortcut is only its label.
fn item_width(button: &ActionButton) -> usize {
  let button_part = crate::text::display_width(&button.caption());
  if button.shortcut.is_empty() {
    return button_part;
  }
  let shortcut_part = crate::text::display_width(&format!("[{}]", button.shortcut));
  button_part + 1 + shortcut_part
}

fn style_for(button: &ActionButton, focused: bool, theme: &Theme) -> Style {
  if focused {
    return Style::new()
      .bg(theme.selected_background)
      .fg(theme.selected_foreground)
      .add_modifier(Modifier::BOLD);
  }
  match button.kind {
    ActionButtonKind::Primary => Style::new().fg(theme.accent),
    ActionButtonKind::Danger => Style::new().fg(theme.error),
    ActionButtonKind::Secondary => Style::new().fg(theme.muted),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn theme() -> Theme {
    Theme::load()
  }

  #[test]
  fn the_bar_takes_keys_only_while_it_has_the_focus() {
    let rows = [
      Row::action(1u8, "Upgrade all").enabled(false),
      Row::action(2, "Refresh"),
    ];
    let mut focus = ActionFocus::default();
    assert_eq!(focus.handle(KeyCode::Enter, &rows), ActionEvent::None);
    assert_eq!(focus.handle(KeyCode::Left, &rows), ActionEvent::None);

    assert_eq!(focus.handle(KeyCode::Tab, &rows), ActionEvent::Moved);
    assert_eq!(focus.cursor(), Some(1), "the disabled button is skipped");
    assert_eq!(focus.handle(KeyCode::Enter, &rows), ActionEvent::Run(2));

    assert_eq!(focus.handle(KeyCode::Down, &rows), ActionEvent::None);
    assert_eq!(focus.cursor(), None, "a list key gives the focus back");
  }

  #[test]
  fn page_actions_leave_the_list_with_the_titles_they_emptied() {
    let rows = vec![
      Row::section("Actions"),
      Row::action(1u8, "Add"),
      Row::action(2, "Refresh"),
      Row::section("Summary"),
      Row::info("Name", "eth0"),
      Row::separator(),
      Row::action(3, "Save"),
      Row::section("Danger zone"),
      Row::destructive(4, "Delete"),
    ];
    let (list, actions) = split_page_actions(rows, |id| *id <= 3);
    let labels = |rows: &[Row<u8>]| {
      rows
        .iter()
        .map(|row| row.label().to_owned())
        .collect::<Vec<_>>()
    };
    assert_eq!(labels(&list), ["Summary", "Name", "Danger zone", "Delete"]);
    assert_eq!(labels(&actions), ["Add", "Refresh", "Save"]);
  }

  #[test]
  fn splitting_keeps_titles_that_still_have_rows() {
    let rows = vec![
      Row::collapsible_section(9u8, "IPv6", true),
      Row::action(1, "Save"),
      Row::section("Actions"),
      Row::action(5, "Connect"),
      Row::action(2, "Refresh"),
    ];
    let (list, _) = split_page_actions(rows, |id| *id <= 3);
    let labels: Vec<&str> = list.iter().map(Row::label).collect();
    assert_eq!(labels, ["IPv6", "Actions", "Connect"]);
  }

  #[test]
  fn a_button_disabled_while_focused_never_runs_the_list() {
    let mut focus = ActionFocus::default();
    focus.handle(KeyCode::Tab, &[Row::action(1u8, "Save")]);
    let disabled = [Row::action(1u8, "Save").enabled(false)];
    assert_eq!(focus.handle(KeyCode::Enter, &disabled), ActionEvent::Moved);
    assert_eq!(focus.cursor(), None);
  }

  #[test]
  fn height_accounts_for_wrapping() {
    let buttons = vec![
      ActionButton::primary("💾", "Salvar alterações", "Ctrl+S"),
      ActionButton::secondary("🔐", "Alterar senha", "Ctrl+P"),
      ActionButton::danger("✕", "Excluir usuário", "Del"),
    ];
    assert_eq!(height(&buttons, 200), 1);
    assert!(height(&buttons, 40) >= 2);
    assert_eq!(height(&[], 30), 0);
  }

  #[test]
  fn button_kinds_style_differs() {
    let theme = theme();
    let primary = style_for(
      &ActionButton::primary("🔧", "Primary", "C-p"),
      false,
      &theme,
    );
    let danger = style_for(&ActionButton::danger("✕", "Danger", "C-d"), false, &theme);
    let focused = style_for(&ActionButton::primary("🔧", "Primary", "C-p"), true, &theme);
    assert_ne!(primary, danger);
    assert!(focused.add_modifier.contains(Modifier::BOLD));
  }

  #[test]
  fn tab_moves_focus_between_the_list_and_the_bar() {
    let mut focus = ActionFocus::default();
    focus.cycle(false, &[0]);
    assert_eq!(
      focus.cursor(),
      Some(0),
      "Tab focuses the first enabled button"
    );
    focus.cycle(false, &[0]);
    assert_eq!(focus.cursor(), None, "Tab again gives the list the focus");
  }

  #[test]
  fn arrows_step_through_enabled_buttons_and_wrap() {
    let enabled = [0, 2];
    let mut focus = ActionFocus::default();
    focus.move_by(false, &enabled);
    assert_eq!(focus.cursor(), Some(0), "first press only focuses the bar");
    focus.move_by(false, &enabled);
    assert_eq!(focus.cursor(), Some(2));
    focus.move_by(false, &enabled);
    assert_eq!(focus.cursor(), Some(0), "Right wraps to the first");
    focus.move_by(true, &enabled);
    assert_eq!(focus.cursor(), Some(2), "Left wraps to the last");
  }

  #[test]
  fn no_enabled_button_means_no_focus() {
    let mut focus = ActionFocus::default();
    focus.cycle(false, &[]);
    focus.move_by(false, &[]);
    assert_eq!(focus.cursor(), None);
  }
}
