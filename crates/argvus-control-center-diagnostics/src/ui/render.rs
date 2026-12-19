//! Drawing of the Diagnostics page: lists, overlays, footer hints and the breadcrumb.

use super::rows::category_label;
use super::*;

impl DiagnosticsApp {
  pub(super) fn breadcrumb(&self) -> String {
    let root = format!(
      "{} > {}",
      HomeCardId::Tools.label(self.lang),
      tr(self.lang, "control_center.system_doctor")
    );
    match self.page {
      DiagnosticPage::Home => root,
      DiagnosticPage::Summary => {
        format!("{root} > {}", tr(self.lang, "control_center.summary"))
      }
      DiagnosticPage::Detail(index) => format!(
        "{root} > {}",
        self
          .checks
          .get(index)
          .map(|check| category_label(self.lang, &check.category))
          .unwrap_or_else(|| tr(self.lang, "control_center.details"))
      ),
      _ => format!("{root} > {}", category_label(self.lang, self.category())),
    }
  }

  pub(super) fn footer_hints(&self) -> &'static str {
    match self.page {
      DiagnosticPage::Home => tr(
        self.lang,
        "control_center.navigate_enter_open_r_refresh_esc_back_help",
      ),
      DiagnosticPage::Summary => tr(self.lang, "control_center.r_refresh_esc_back_help"),
      DiagnosticPage::Detail(_) => tr(self.lang, "control_center.doctor_detail_help"),
      _ => tr(
        self.lang,
        "control_center.navigate_enter_details_r_refresh_esc_back_help",
      ),
    }
  }

  /// Reads this destination's visible labels from the current snapshot.
  pub fn search_content(&mut self, page: DiagnosticPage) -> (String, Vec<String>) {
    let previous = std::mem::replace(&mut self.page, page);
    let path = self.breadcrumb();
    let words = match self.page {
      DiagnosticPage::Home => self.dashboard_rows(),
      DiagnosticPage::Summary => self.summary_rows(),
      _ => self.category_rows(),
    };
    self.page = previous;
    (path, words)
  }

  pub fn draw(&mut self, frame: &mut Frame) {
    self.draw_in(frame, frame.area());
  }

  pub fn draw_in(&mut self, frame: &mut Frame, area: ratatui::layout::Rect) {
    let breadcrumb = self.breadcrumb();
    let body = Screen::new(&self.theme, self.lang, &breadcrumb, self.footer_hints())
      .status(self.status.as_ref())
      .draw(frame, area)
      .body;
    let selected = Some(self.selected.index);
    match self.page {
      DiagnosticPage::Home => {
        described_rows(frame, body, &self.theme, &self.dashboard_rows(), selected);
      }
      DiagnosticPage::Summary => {
        described_rows(frame, body, &self.theme, &self.summary_rows(), None);
      }
      // The report is prose: it wraps instead of being split into columns.
      DiagnosticPage::Detail(_) => {
        let rows = self
          .detail_rows(self.detail_index())
          .into_iter()
          .map(Line::from)
          .collect::<Vec<_>>();
        readonly(frame, body, &self.theme, &rows);
      }
      _ => {
        described_rows(frame, body, &self.theme, &self.category_rows(), selected);
      }
    }
  }
}
