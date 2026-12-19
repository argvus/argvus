//! Drawing of the Network & Wi-Fi page: lists, overlays, footer hints and the breadcrumb.

use super::*;

impl NetworkApp {
  pub(super) fn breadcrumb(&self) -> String {
    let root = format!(
      "{} > {}",
      HomeCardId::Hardware.label(self.lang),
      tr(self.lang, "control_center.network_wifi")
    );
    let connections = tr(self.lang, "control_center.net_connections");
    match self.page {
      NetworkPage::Home => root,
      NetworkPage::AddConnection => format!(
        "{root} > {connections} > {}",
        tr(self.lang, "control_center.net_add_connection")
      ),
      page if page.is_editor() => {
        format!(
          "{root} > {connections} > {}",
          self.editor_breadcrumb().join(" > ")
        )
      }
      _ => format!("{root} > {}", self.page_label()),
    }
  }

  /// Footer hints for the current row. `i Details` appears only on a Wi-Fi
  /// network or a VPN row, where it opens the details page.
  pub(super) fn footer_hints(&self, rows: &[Row<Item>]) -> String {
    if self.confirm_forget || self.editor_confirm.is_some() {
      return confirm_hints(self.lang);
    }
    if self.actions.cursor().is_some() {
      return action_bar_hints(self.lang);
    }
    let mut menu = self.menu;
    menu.normalize(rows);
    let details = [("i", tr(self.lang, "control_center.details"))];
    let selected = menu.selected_id(rows);
    let on_network = matches!(
      selected,
      Some(Item::WifiNetwork(_) | Item::VpnConnection(_))
    );
    let toggle_label = match selected {
      Some(Item::Profile(index)) if self.page == NetworkPage::Connections => {
        self.snapshot.profiles.get(index).map(|profile| {
          tr(
            self.lang,
            if profile.active {
              "control_center.disconnect"
            } else {
              "control_center.connect"
            },
          )
        })
      }
      _ => None,
    };
    let mut extra = Vec::new();
    if on_network {
      extra.extend(details);
    } else if let Some(label) = toggle_label {
      extra.push(("a", label));
    }
    if !enabled_indexes(&self.action_rows()).is_empty() {
      extra.push(("Tab", tr(self.lang, "control_center.actions")));
    }
    hints(
      self.lang,
      &HintContext {
        row: menu.selected_kind(rows),
        can_go_back: true,
        search: self.is_list_page(),
        refresh: !self.page.is_editor(),
        extra: &extra,
        ..HintContext::default()
      },
    )
  }

  /// Renders the page: the single menu list, then the text fields, the
  /// confirmation and the status.
  /// Reads this destination's visible labels from the current snapshot.
  pub fn search_content(&mut self, page: NetworkPage) -> (String, Vec<String>) {
    let previous = std::mem::replace(&mut self.page, page);
    let path = self.breadcrumb();
    let words = self
      .rows()
      .into_iter()
      .chain(self.action_rows())
      .map(|row| row.label().to_string())
      .collect();
    self.page = previous;
    (path, words)
  }

  pub fn blocks_global_search(&self) -> bool {
    self.confirm_forget || self.editor_confirm.is_some()
  }

  pub fn draw(&mut self, f: &mut Frame) {
    self.draw_in(f, f.area());
  }

  pub fn draw_in(&mut self, f: &mut Frame, area: ratatui::layout::Rect) {
    let rows = self.rows();
    self.menu.normalize(&rows);
    let loading = self.job.as_ref().map(|_| StatusMessage {
      kind: StatusKind::Info,
      text: tr(
        self.lang,
        if self.scan {
          "control_center.scanning_for_networks"
        } else {
          "control_center.refreshing_network"
        },
      )
      .into(),
    });
    let needs_admin = !matches!(
      self.page,
      NetworkPage::Home
        | NetworkPage::Interfaces
        | NetworkPage::Ethernet
        | NetworkPage::Proxy
        | NetworkPage::AddConnection
    );
    let filter = self.is_list_page().then(|| Filter {
      label: tr(self.lang, "control_center.filter"),
      query: self.search.as_deref().unwrap_or_default(),
      focused: self.search.is_some(),
      cursor: None,
    });
    let actions = self.action_rows();
    let buttons: Vec<ActionButton> = actions.iter().map(ActionButton::from_row).collect();
    // A disabled Save says why; an enabled one says that there are changes.
    let save = actions.iter().find(|row| row.id() == Some(&Item::Save));
    let save_note = save.and_then(Row::detail_text).unwrap_or_default();
    let (breadcrumb, hints) = (self.breadcrumb(), self.footer_hints(&rows));
    let areas = Screen::new(&self.theme, self.lang, &breadcrumb, &hints)
      .admin(needs_admin)
      .context(save_note)
      .filter(filter)
      .actions(&buttons, self.actions.cursor())
      .status(loading.as_ref().or(self.status.as_ref()))
      .draw(f, area);
    self.filter_area = areas.filter;
    let body = areas.body;
    self.list_height = body.height;
    draw_menu(
      f,
      body,
      &self.theme,
      &rows,
      &mut self.menu,
      MenuStyle {
        icons: AppConfig::icons_enabled(),
      },
    );
    if let Some(input) = &self.dns_input {
      let popup = argvus_tui::chrome::centered(area, 48, 7);
      f.render_widget(Clear, popup);
      f.render_widget(
        Paragraph::new(vec![
          Line::from(tr(self.lang, "control_center.dns_servers_comma_separated")),
          Line::from(format!("{input}_")),
          Line::from(tr(self.lang, "control_center.enter_apply_esc_cancel")),
        ])
        .block(Block::bordered().title(tr(self.lang, "control_center.dns_servers"))),
        popup,
      );
    } else if let Some(password) = &self.password {
      let popup = argvus_tui::chrome::centered(area, 48, 7);
      f.render_widget(Clear, popup);
      let shown = "•".repeat(argvus_tui::text::display_width(password));
      f.render_widget(
        Paragraph::new(vec![
          Line::from(tr(self.lang, "control_center.wi_fi_network_password")),
          Line::from(format!("{shown}_")),
          Line::from(tr(self.lang, "control_center.enter_connect_esc_cancel")),
        ])
        .block(Block::bordered().title(tr(self.lang, "control_center.wi_fi_password"))),
        popup,
      );
    }
    if self.confirm_forget {
      let name = self
        .current_index()
        .and_then(|i| self.snapshot.wifi.get(i))
        .map(|w| terminal_text(&w.ssid))
        .unwrap_or_default();
      draw_confirm(
        f,
        area,
        &self.theme,
        ConfirmDialog {
          title: tr(self.lang, "control_center.forget_network"),
          message: &format!(
            "{} {}?",
            tr(self.lang, "control_center.forget_network_58478a"),
            name
          ),
          confirm: tr(self.lang, "control_center.forget"),
          cancel: tr(self.lang, "control_center.cancel"),
          danger: true,
          deadline: None,
        },
        &self.confirmation,
      );
    }
    if let Some((confirm, state)) = &self.editor_confirm {
      let (title, message, confirm_label, danger) = self.editor_confirm_text(*confirm);
      draw_confirm(
        f,
        area,
        &self.theme,
        ConfirmDialog {
          title: &title,
          message: &message,
          confirm: &confirm_label,
          cancel: tr(self.lang, "control_center.cancel"),
          danger,
          deadline: None,
        },
        state,
      );
    }
    if let Some((_, editor)) = &self.text_edit {
      editor.draw(
        f,
        area,
        &self.theme,
        tr(self.lang, "control_center.enter_apply_esc_cancel"),
      );
    }
  }
}
