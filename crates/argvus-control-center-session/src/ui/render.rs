//! Drawing of the Session page: lists, overlays, footer hints and the breadcrumb.

use super::*;

impl SessionApp {
  pub(super) fn footer_hints(&self) -> &'static str {
    match self.page {
      SessionPage::Home | SessionPage::Diagnostics => tr(
        self.lang,
        "control_center.navigate_enter_open_r_refresh_esc_back_help",
      ),
      SessionPage::LogDetail(_) => tr(self.lang, "control_center.scroll_esc_back_help"),
      _ => tr(
        self.lang,
        "control_center.navigate_tab_actions_enter_activate_move_r_refresh_esc_back_help",
      ),
    }
  }

  pub(super) fn breadcrumb(&self) -> String {
    let root = format!(
      "{} > {}",
      HomeCardId::Preferences.label(self.lang),
      tr(self.lang, "control_center.session")
    );
    if self.page == SessionPage::Home {
      root
    } else {
      format!("{root} > {}", self.page_label())
    }
  }

  /// Reads this destination's visible labels from the current snapshot.
  pub fn search_content(&mut self, page: SessionPage) -> (String, Vec<String>) {
    let previous = std::mem::replace(&mut self.page, page);
    let path = self.breadcrumb();
    let words = match self.page {
      SessionPage::Home => self.home_rows(),
      SessionPage::Components => self.component_rows(),
      SessionPage::Autostart => self.autostart_rows(),
      SessionPage::Diagnostics => self.diagnostics_rows(),
      SessionPage::Logs => self.log_rows(),
      SessionPage::LogDetail(index) => self
        .log_detail_lines(index)
        .into_iter()
        .map(|line| line.to_string())
        .collect(),
    };
    self.page = previous;
    (path, words)
  }

  pub fn draw(&mut self, frame: &mut Frame) {
    self.draw_in(frame, frame.area());
  }

  pub fn draw_in(&mut self, frame: &mut Frame, area: ratatui::layout::Rect) {
    let buttons: Vec<ActionButton> = self
      .buttons()
      .into_iter()
      .map(|(_, button)| button.into())
      .collect();
    let focused = self.on_buttons.then_some(self.button_selected);
    let hints = if self.on_buttons {
      action_bar_hints(self.lang)
    } else {
      self.footer_hints().to_owned()
    };
    let breadcrumb = self.breadcrumb();
    let body = Screen::new(&self.theme, self.lang, &breadcrumb, &hints)
      .actions(&buttons, focused)
      .status(self.status.as_ref())
      .draw(frame, area)
      .body;
    let lines = match self.page {
      SessionPage::Home => self.home_rows(),
      SessionPage::Components => self.component_rows(),
      SessionPage::Autostart => self.autostart_rows(),
      SessionPage::Diagnostics => self.diagnostics_rows(),
      SessionPage::Logs => self.log_rows(),
      SessionPage::LogDetail(_) => Vec::new(),
    };
    if let SessionPage::LogDetail(index) = self.page {
      let entries = self.log_detail_lines(index);
      readonly(frame, body, &self.theme, &entries);
      return;
    }
    let selected = self.job.is_none().then_some(self.selected);
    if self.page == SessionPage::Logs {
      // Log lines are already aligned in columns of their own.
      let last = lines.len().saturating_sub(1);
      let selected = selected.map_or(usize::MAX, |index| index.min(last));
      list(frame, body, &self.theme, &lines, selected);
    } else {
      described_rows(frame, body, &self.theme, &lines, selected);
    }
    if let Some(pending) = &self.pending {
      self.draw_pending(frame, area, pending);
    }
  }

  pub(super) fn draw_pending(&self, frame: &mut Frame, area: Rect, pending: &Pending) {
    let (title, message) = match pending {
      Pending::Restart(id) => (
        tr(self.lang, "control_center.confirm_restart"),
        format!(
          "{} {id}?",
          tr(self.lang, "control_center.restart_component")
        ),
      ),
      Pending::ToggleAutostart(id, enabled) => (
        tr(self.lang, "control_center.confirm_autostart"),
        format!(
          "{} {id}?",
          if *enabled {
            tr(self.lang, "control_center.enable_8adac7")
          } else {
            tr(self.lang, "control_center.disable_5de12e")
          }
        ),
      ),
    };
    draw_confirmation(
      frame,
      area,
      &self.theme,
      ConfirmationDialog {
        title,
        message: &message,
        confirm_label: tr(self.lang, "control_center.continue"),
        cancel_label: tr(self.lang, "control_center.cancel"),
        confirm_selected: self.confirmation.confirm_selected,
      },
    )
  }
}
