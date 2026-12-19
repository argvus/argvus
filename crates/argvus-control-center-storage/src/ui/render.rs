//! Drawing of the Storage page: lists, overlays, footer hints and the breadcrumb.

use super::*;

impl StorageApp {
  pub fn breadcrumb(&self) -> String {
    let root = format!(
      "{} > {}",
      HomeCardId::Hardware.label(self.lang),
      tr(self.lang, "control_center.storage")
    );
    if self.page == StoragePage::Home {
      root
    } else {
      format!("{root} > {}", self.label())
    }
  }

  /// Reads this destination's visible labels from the current snapshot.
  pub fn search_content(&mut self, page: StoragePage) -> (String, Vec<String>) {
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
    let hints = if self.len() > 0 {
      tr(self.lang, "control_center.scroll_r_refresh_esc_back_help")
    } else {
      tr(self.lang, "control_center.r_refresh_esc_back_help")
    };
    let breadcrumb = self.breadcrumb();
    let body = Screen::new(&self.theme, self.lang, &breadcrumb, hints)
      .status(self.status.as_ref())
      .draw(frame, area)
      .body;
    let informative = matches!(
      self.page,
      StoragePage::Summary
        | StoragePage::DiskDetails(_)
        | StoragePage::PartitionDetails(_)
        | StoragePage::FilesystemDetails(_)
        | StoragePage::MountDetails(_)
        | StoragePage::SmartDetails(_)
    );
    let selected = (!informative).then_some(self.selection.index);
    described_rows(frame, body, &self.theme, &self.rows(), selected);
  }
}
