//! Drawing of the Power page: lists, overlays, footer hints and the breadcrumb.

use super::*;

impl PowerApp {
  pub fn blocks_global_search(&self) -> bool {
    self.picker.is_some()
  }

  pub fn draw(&mut self, frame: &mut Frame) {
    self.draw_in(frame, frame.area());
  }

  pub fn draw_in(&mut self, frame: &mut Frame, area: ratatui::layout::Rect) {
    let mut lines = self.rows();
    if let Some(state) = &self.state
      && state.is_laptop
    {
      lines.push(self.capabilities_line());
    }
    let breadcrumb = format!(
      "{} > {}",
      HomeCardId::Preferences.label(self.lang),
      tr(self.lang, "control_center.power")
    );
    let hints = if self.actions.cursor().is_some() {
      action_bar_hints(self.lang)
    } else {
      tr(
        self.lang,
        "control_center.navigate_tab_actions_enter_list_r_refresh_esc_back_help",
      )
      .to_owned()
    };
    let buttons: Vec<ActionButton> = self
      .buttons()
      .into_iter()
      .map(|(_, button)| button)
      .collect();
    let body = Screen::new(&self.theme, self.lang, &breadcrumb, &hints)
      .admin(true)
      .actions(&buttons, self.actions.cursor())
      .status(self.status.as_ref())
      .draw(frame, area)
      .body;
    let selected = self.job.is_none().then_some(self.selected);
    described_rows(frame, body, &self.theme, &lines, selected);
    if let Some(pending) = &self.pending {
      let action = match pending {
        Pending::Suspend => tr(self.lang, "control_center.suspend"),
        Pending::Hibernate => tr(self.lang, "control_center.hibernate"),
      };
      draw_confirmation(
        frame,
        area,
        &self.theme,
        ConfirmationDialog {
          title: tr(self.lang, "control_center.confirm_action"),
          message: &format!(
            "{} {}?",
            tr(self.lang, "control_center.do_you_want_to"),
            action.to_lowercase(),
          ),
          confirm_label: tr(self.lang, "control_center.continue"),
          cancel_label: tr(self.lang, "control_center.cancel"),
          confirm_selected: self.confirmation.confirm_selected,
        },
      )
    }
    if let Some(picker) = &self.picker {
      draw_picker(frame, area, &self.theme, self.lang, picker);
    }
  }
}

pub(super) fn draw_picker(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  lang: Lang,
  picker: &Picker,
) {
  let options = picker_options(picker.target, lang);
  let title = picker_title(lang, picker.target);
  let width = area.width.saturating_sub(8).clamp(28, 48);
  let height = (options.len() as u16).saturating_add(2).min(area.height);
  let popup = centered(area, width, height.max(4));
  frame.render_widget(Clear, popup);
  let lines: Vec<Line> = options
    .iter()
    .enumerate()
    .map(|(index, option)| {
      let chosen = index == picker.selected;
      let style = if chosen {
        Style::new()
          .fg(theme.selected_foreground)
          .bg(theme.selected_background)
          .add_modifier(Modifier::BOLD)
      } else {
        Style::new().fg(theme.foreground)
      };
      Line::from(Span::styled(
        format!(" {} {} ", if chosen { ">" } else { " " }, option),
        style,
      ))
    })
    .collect();
  frame.render_widget(
    Paragraph::new(lines).block(
      Block::bordered()
        .title(format!(" {title} "))
        .border_style(Style::new().fg(theme.border_active))
        .style(Style::new().bg(theme.background)),
    ),
    popup,
  );
}
