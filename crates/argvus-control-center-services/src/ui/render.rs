//! Drawing of the Services page: lists, overlays, footer hints and the breadcrumb.

use super::rows::action_label;
use super::*;

impl ServicesApp {
  pub fn breadcrumb(&self) -> String {
    let root = format!(
      "{} > {}",
      HomeCardId::System.label(self.lang),
      tr(self.lang, "control_center.services")
    );
    if self.page == ServicePage::Home {
      root
    } else {
      format!("{root} > {}", self.label(self.page))
    }
  }

  pub(super) fn footer_hints(&self) -> String {
    match self.page {
      ServicePage::LogDetail(_) => tr(self.lang, "control_center.scroll_esc_back_help").into(),
      ServicePage::Home => tr(
        self.lang,
        "control_center.navigate_enter_open_r_refresh_esc_back_help",
      )
      .into(),
      ServicePage::System | ServicePage::User | ServicePage::Failed => {
        let mut menu = self.menu;
        let rows = self.list_rows();
        menu.normalize(&rows);
        hints(
          self.lang,
          &HintContext {
            row: menu.selected_kind(&rows),
            can_go_back: true,
            search: true,
            refresh: true,
            extra: &[("f", tr(self.lang, "control_center.filter"))],
            ..HintContext::default()
          },
        )
      }
      ServicePage::Logs => hints(
        self.lang,
        &HintContext {
          can_go_back: true,
          search: true,
          refresh: true,
          extra: &[
            ("b", tr(self.lang, "control_center.boot")),
            ("u", tr(self.lang, "control_center.service")),
            ("p", tr(self.lang, "control_center.priority")),
          ],
          ..HintContext::default()
        },
      ),
      ServicePage::Detail => {
        let mut menu = self.menu;
        let rows = self.detail_rows();
        menu.normalize(&rows);
        hints(
          self.lang,
          &HintContext {
            row: menu.selected_kind(&rows),
            can_go_back: true,
            refresh: true,
            ..HintContext::default()
          },
        )
      }
    }
  }

  pub fn search_content(&mut self, page: ServicePage) -> (String, Vec<String>) {
    let previous = std::mem::replace(&mut self.page, page);
    let words = if page == ServicePage::Home {
      self.home_rows()
    } else {
      self
        .menu_rows()
        .into_iter()
        .map(|row| row.label().to_owned())
        .collect()
    };
    let path = self.breadcrumb();
    self.page = previous;
    (path, words)
  }

  pub fn draw(&mut self, frame: &mut Frame) {
    self.draw_in(frame, frame.area());
  }

  pub fn draw_in(&mut self, frame: &mut Frame, area: ratatui::layout::Rect) {
    let loading = self.job.as_ref().map(|_| StatusMessage {
      kind: StatusKind::Info,
      text: tr(self.lang, "control_center.loading_services").into(),
    });
    // The filters changed with a key are named next to the title.
    let filters = match self.page {
      ServicePage::Logs => self.logs_filter_summary(),
      _ if self.is_list_page() => format!(
        "{}: {}",
        tr(self.lang, "control_center.filter"),
        self.filter.label(self.lang)
      ),
      _ => String::new(),
    };
    let query = match self.page {
      ServicePage::Logs => Some(self.log_search.as_str()),
      _ if self.is_list_page() => Some(self.search.as_str()),
      _ => None,
    };
    let filter = query.map(|query| Filter {
      label: tr(self.lang, "control_center.filter"),
      query,
      focused: self.searching,
      cursor: None,
    });
    let needs_admin = matches!(self.page, ServicePage::System | ServicePage::Failed)
      || (self.page == ServicePage::Detail && self.detail_parent != ServicePage::User);
    let (breadcrumb, hints) = (self.breadcrumb(), self.footer_hints());
    let areas = Screen::new(&self.theme, self.lang, &breadcrumb, &hints)
      .admin(needs_admin)
      .context(&filters)
      .filter(filter)
      .status(loading.as_ref().or(self.status.as_ref()))
      .draw(frame, area);
    self.filter_area = areas.filter;
    self.draw_body(frame, areas.body);
    if let Some(Pending::Action(action, unit, _)) = &self.pending {
      self.draw_pending(frame, area, action, unit);
    }
  }

  fn draw_body(&mut self, frame: &mut Frame, body: Rect) {
    let selected = self.job.is_none().then_some(self.selected);
    match self.page {
      ServicePage::Home => {
        described_rows(frame, body, &self.theme, &self.home_rows(), selected);
      }
      ServicePage::Logs => {
        let lines: Vec<String> = self
          .filtered_logs()
          .into_iter()
          .map(|entry| log_line(entry).to_string())
          .collect();
        // Journal lines are already aligned in columns of their own.
        let last = lines.len().saturating_sub(1);
        let selected = selected.map_or(usize::MAX, |index| index.min(last));
        list(frame, body, &self.theme, &lines, selected);
      }
      ServicePage::LogDetail(index) => {
        readonly(frame, body, &self.theme, &self.log_detail_lines(index));
      }
      ServicePage::System | ServicePage::User | ServicePage::Failed | ServicePage::Detail => {
        let rows = self.menu_rows();
        self.menu.normalize(&rows);
        let style = MenuStyle {
          icons: AppConfig::icons_enabled(),
        };
        draw_menu(frame, body, &self.theme, &rows, &mut self.menu, style);
      }
    }
  }

  pub(super) fn draw_pending(
    &self,
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    action: &str,
    unit: &str,
  ) {
    draw_confirmation(
      frame,
      area,
      &self.theme,
      ConfirmationDialog {
        title: tr(self.lang, "control_center.confirm_action"),
        message: &format!("{} {}?", action_label(self.lang, action), unit),
        confirm_label: tr(self.lang, "control_center.continue"),
        cancel_label: tr(self.lang, "control_center.cancel"),
        confirm_selected: self.confirmation.confirm_selected,
      },
    )
  }
}
