//! Drawing of the Hardware Overview page: lists, overlays, footer hints and the breadcrumb.

use super::rows::detail_lines;
use super::*;

impl HardwareApp {
  pub fn breadcrumb(&self) -> String {
    let root = format!(
      "{} > {}",
      HomeCardId::Hardware.label(self.lang),
      tr(self.lang, "control_center.hardware_overview")
    );
    if self.page == HardwarePage::Home {
      root
    } else {
      format!("{root} > {}", self.label(self.page))
    }
  }

  /// Reads this destination's visible labels from the current snapshot.
  pub fn search_content(&mut self, page: HardwarePage) -> (String, Vec<String>) {
    let previous = std::mem::replace(&mut self.page, page);
    let path = self.breadcrumb();
    let words = self.rows();
    self.page = previous;
    (path, words)
  }

  pub fn draw(&mut self, frame: &mut Frame) {
    self.draw_in(frame, frame.area());
  }

  pub fn draw_in(&mut self, frame: &mut Frame, area: ratatui::layout::Rect) {
    let hints = if matches!(
      self.page,
      HardwarePage::Summary
        | HardwarePage::Memory
        | HardwarePage::GpuDetail(_)
        | HardwarePage::DeviceDetail(_)
    ) {
      tr(self.lang, "control_center.scroll_r_refresh_esc_back_help")
    } else if matches!(self.page, HardwarePage::Cpu) {
      tr(
        self.lang,
        "control_center.navigate_enter_g_apply_tab_focus_buttons_esc_back_r_refresh",
      )
    } else if matches!(self.page, HardwarePage::Power) {
      tr(
        self.lang,
        "control_center.navigate_enter_e_apply_tab_focus_buttons_esc_back_r_refresh",
      )
    } else {
      tr(
        self.lang,
        "control_center.navigate_enter_open_esc_back_r_refresh_help",
      )
    };

    let hints = if self.on_buttons {
      action_bar_hints(self.lang)
    } else {
      hints.to_owned()
    };
    let buttons: Vec<BarButton> = self
      .buttons()
      .into_iter()
      .map(|(_, button)| button.into())
      .collect();
    let breadcrumb = self.breadcrumb();
    let body = Screen::new(&self.theme, self.lang, &breadcrumb, &hints)
      .admin(matches!(self.page, HardwarePage::Cpu | HardwarePage::Power))
      .actions(&buttons, self.on_buttons.then_some(self.button_selected))
      .status(self.status.as_ref())
      .draw(frame, area)
      .body;

    if matches!(
      self.page,
      HardwarePage::Summary
        | HardwarePage::Memory
        | HardwarePage::GpuDetail(_)
        | HardwarePage::DeviceDetail(_)
    ) {
      let rows: Vec<String> = detail_lines(self).iter().map(Line::to_string).collect();
      described_rows(frame, body, &self.theme, &rows, None);
    } else {
      let rows = self.rows();
      described_rows(frame, body, &self.theme, &rows, Some(self.selected.index));
    }

    if let Some(Pending::Action(action)) = &self.pending {
      let message = match action {
        HardwareAction::SetGovernor(gov) => format!(
          "{}: {}",
          tr(self.lang, "control_center.confirm_cpu_governor_change_to"),
          gov
        ),
        HardwareAction::SetProfile(prof) => format!(
          "{}: {}",
          tr(self.lang, "control_center.confirm_power_profile_change_to"),
          prof
        ),
      };
      draw_confirmation(
        frame,
        area,
        &self.theme,
        ConfirmationDialog {
          title: tr(self.lang, "control_center.confirm_hardware_operation"),
          message: &message,
          confirm_label: tr(self.lang, "control_center.continue"),
          cancel_label: tr(self.lang, "control_center.cancel"),
          confirm_selected: self.confirmation.confirm_selected,
        },
      );
    }
  }
}
