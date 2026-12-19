//! Drawing of the page: lists, search box, update actions, overlays, the transaction window and the footer hints.

use super::actions::{action_message, choice_label, preview_message};
use super::*;

/// Whether typed characters filter the list on `page` (D8): letters,
/// including `j`, `k`, `r`, `q` and `?`, become text of the filter.
pub(super) fn filters_while_typing(page: PackagesPage) -> bool {
  matches!(page, PackagesPage::Task(..) | PackagesPage::Orphans)
}

impl PackagesApp {
  /// The footer derived from the selected row.
  pub(super) fn footer_hints(&self, rows: &[Row<Item>]) -> String {
    if self.discard.is_some() {
      return confirm_hints(self.lang);
    }
    if let Some(pending) = &self.pending {
      return if pending.choices().is_some() {
        choice_hints(self.lang)
      } else {
        confirm_hints(self.lang)
      };
    }
    if self.search_focused && filters_while_typing(self.page) {
      return tr(
        self.lang,
        if self.is_install_search() {
          "control_center.package_search_edit_help"
        } else {
          "control_center.package_filter_edit_help"
        },
      )
      .into();
    }
    if self.actions.cursor().is_some() {
      return action_bar_hints(self.lang);
    }
    if let PackagesPage::Task(_, task) = self.page {
      return self.task_footer_hints(rows, task);
    }
    let mut menu = self.menu;
    menu.normalize(rows);
    let typing = filters_while_typing(self.page);
    // Enter opens an orphan's details; Space marks it.
    let row = match menu.selected_kind(rows) {
      Some(RowKind::Toggle { .. }) if self.page == PackagesPage::Orphans => Some(RowKind::Submenu),
      kind => kind,
    };
    let mut extra = Vec::new();
    if self.page == PackagesPage::Orphans {
      extra.push(("Space", tr(self.lang, "control_center.mark")));
    }
    if !enabled_indexes(&self.action_rows()).is_empty() {
      extra.push(("Tab", tr(self.lang, "control_center.actions")));
    }
    hints(
      self.lang,
      &HintContext {
        row,
        can_go_back: true,
        search: typing,
        refresh: !typing && self.page != PackagesPage::MirrorEditor,
        extra: &extra,
        ..HintContext::default()
      },
    )
  }

  /// The footer of a task list: Enter runs the task on the package and `→`
  /// opens its details; on the Update lists, `Tab` reaches the action bar.
  pub(super) fn task_footer_hints(&self, rows: &[Row<Item>], task: PackageTask) -> String {
    let label = |key| tr(self.lang, key);
    let mut menu = self.menu;
    menu.normalize(rows);
    let selected = menu.selected_id(rows);
    let mut extra = Vec::new();
    if selected.is_some_and(Item::is_list_entry) {
      extra.push(("Enter", self.task_label(task)));
      extra.push(("→", label("control_center.details")));
    } else if selected.is_some() {
      extra.push(("→/Enter", label("control_center.hint.open")));
    }
    if !enabled_indexes(&self.action_rows()).is_empty() {
      extra.push(("Tab", label("control_center.actions")));
    }
    let integrated = argvus_tui::screen::has_global_search();
    if integrated {
      extra.push(("Ctrl+F", label("control_center.filter")));
    }
    hints(
      self.lang,
      &HintContext {
        // The row's own segment would name `→/Enter`; the task is listed above.
        row: Some(RowKind::Info),
        can_go_back: true,
        search: !integrated,
        extra: &extra,
        ..HintContext::default()
      },
    )
  }

  /// Reads this destination's visible labels from the current snapshot.
  pub fn search_content(&mut self, page: PackagesPage) -> (String, Vec<String>) {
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
    self.terminal_focused()
      || self.transaction_open
      || self.pending.is_some()
      || self.input.is_some()
      || self.editor.is_some()
  }

  pub fn draw(&mut self, f: &mut Frame) {
    self.draw_in(f, f.area());
  }

  pub fn draw_in(&mut self, f: &mut Frame, area: ratatui::layout::Rect) {
    self.sync_transaction_output();

    self.resize(area.width, area.height);
    let rows = self.rows();
    self.menu.normalize(&rows);
    let admin_required = !matches!(
      self.page,
      PackagesPage::Home
        | PackagesPage::Source(_)
        | PackagesPage::CacheFiles
        | PackagesPage::History
        | PackagesPage::HistoryDetails(_)
        | PackagesPage::Repositories
    );
    let buttons: Vec<ActionButton> = self
      .action_rows()
      .iter()
      .map(ActionButton::from_row)
      .collect();
    let breadcrumb = self.breadcrumb();
    let hints = self.terminal_footer(&rows);
    // An empty list shows its reason, not the titles of columns it has not.
    let is_table = rows.iter().any(|row| row.cell(0).is_some());
    let mut screen = Screen::new(&self.theme, self.lang, &breadcrumb, &hints)
      .admin(admin_required)
      .filter(self.filter())
      .table_header(is_table)
      .actions(&buttons, self.actions.cursor())
      .status(self.status.as_ref());
    if matches!(self.page, PackagesPage::Task(_, PackageTask::Update)) {
      screen = screen.title(tr(self.lang, "control_center.package_updates"));
    }
    let areas = screen.draw(f, area);
    self.filter_area = areas.filter;
    self.list_height = areas.body.height;
    let style = MenuStyle {
      icons: AppConfig::icons_enabled(),
    };
    if is_table {
      draw_table(
        f,
        areas.table_header,
        areas.body,
        &self.theme,
        &self.updates_header(),
        &rows,
        &mut self.menu,
        style,
      );
    } else {
      draw_menu(f, areas.body, &self.theme, &rows, &mut self.menu, style);
    }
    self.overlays(f);
  }

  /// The filter of the lists that filter while typing.
  fn filter(&self) -> Option<Filter<'_>> {
    let label = if self.is_install_search() {
      "control_center.find_package"
    } else {
      "control_center.filter"
    };
    filters_while_typing(self.page).then(|| Filter {
      label: tr(self.lang, label),
      query: &self.query,
      focused: self.search_focused,
      cursor: Some(self.query_cursor),
    })
  }

  /// Titles of the Update lists, in the order of the cells of `update_rows`.
  fn updates_header(&self) -> TableHeader {
    TableHeader::new(
      tr(self.lang, "control_center.column_package"),
      vec![
        Column::right(tr(self.lang, "control_center.installed")),
        Column::left(""),
        Column::left(tr(self.lang, "control_center.available")),
      ],
    )
  }

  /// Draws the input field, the confirmation, the status and the live
  /// transaction output over the page.
  pub(super) fn overlays(&self, f: &mut Frame) {
    if let (Some(input), Some(mode)) = (&self.input, self.input_mode) {
      let (title, prompt) = match mode {
        InputMode::MirrorAge => (
          tr(self.lang, "control_center.maximum_age"),
          tr(self.lang, "control_center.input_5ca63b"),
        ),
        InputMode::MirrorCount => (
          tr(self.lang, "control_center.count"),
          tr(self.lang, "control_center.input_5ca63b"),
        ),
      };
      let popup = chrome::centered(f.area(), 50, 7);
      f.render_widget(Clear, popup);
      f.render_widget(
        Paragraph::new(vec![
          Line::from(prompt),
          Line::from(format!("{input}_")),
          Line::from(tr(self.lang, "control_center.enter_apply_esc_cancel")),
        ])
        .block(Block::bordered().title(title)),
        popup,
      );
    }
    if let Some(a) = &self.pending
      && let Some(choices) = a.choices()
    {
      // Each option names what it removes, so the plan counters (which
      // describe only the cascade) are left out.
      let labels = choices.map(|choice| choice_label(self.lang, &choice, self.preview.as_ref()));
      draw_choice(
        f,
        f.area(),
        &self.theme,
        ChoiceDialog {
          title: tr(self.lang, "control_center.confirm_transaction"),
          message: &action_message(self.lang, a),
          options: &labels.each_ref().map(String::as_str),
          cancel: tr(self.lang, "control_center.cancel"),
          danger: true,
        },
        &self.choice,
      );
    } else if let Some(a) = &self.pending {
      let message = format!(
        "{}{}",
        action_message(self.lang, a),
        self
          .preview
          .as_ref()
          .map(|plan| preview_message(self.lang, plan))
          .unwrap_or_default()
      );
      draw_confirm(
        f,
        f.area(),
        &self.theme,
        ConfirmDialog {
          title: tr(self.lang, "control_center.confirm_transaction"),
          message: &message,
          confirm: tr(self.lang, "control_center.apply"),
          cancel: tr(self.lang, "control_center.cancel"),
          danger: a.is_destructive(),
          deadline: None,
        },
        &self.confirmation,
      );
    }
    if let Some(state) = &self.discard {
      draw_confirm(
        f,
        f.area(),
        &self.theme,
        ConfirmDialog {
          title: tr(self.lang, "control_center.repository_add"),
          message: tr(self.lang, "control_center.repo_discard"),
          confirm: tr(self.lang, "control_center.repo_discard_confirm"),
          cancel: tr(self.lang, "control_center.cancel"),
          danger: false,
          deadline: None,
        },
        state,
      );
    }
    if let Some((_, editor)) = &self.editor {
      let hint = tr(
        self.lang,
        if editor.is_multiline() {
          "control_center.repo_editor_multi"
        } else {
          "control_center.repo_editor_single"
        },
      );
      editor.draw(f, f.area(), &self.theme, hint);
    }
    if self.transaction_open {
      let popup = f.area().inner(ratatui::layout::Margin::new(2, 2));
      let content = popup.inner(ratatui::layout::Margin::new(1, 1));
      if let Some(terminal) = &self.terminal {
        let state = match terminal.result {
          None => "control_center.package_terminal_running",
          Some(true) => "control_center.package_terminal_success",
          Some(false) => "control_center.package_terminal_failed",
        };
        f.render_widget(Clear, popup);
        let block = Block::new()
          .borders(Borders::ALL)
          .title(format!(
            " {} · {} ",
            tr(self.lang, "control_center.transaction_output"),
            tr(self.lang, state)
          ))
          .title_bottom(Line::from(terminal.notice.as_deref().unwrap_or_else(
            || tr(self.lang, "control_center.package_terminal_keys"),
          )))
          .border_style(Style::new().fg(self.theme.border_active))
          .style(Style::new().bg(self.theme.background));
        f.render_widget(block, popup);
        terminal.view.render(f, content, &self.theme);
        if terminal.result.is_none() {
          terminal.view.render_cursor(f, content);
        }
      }
    }
  }

  fn terminal_footer(&self, rows: &[Row<Item>]) -> String {
    let footer = self.footer_hints(rows);
    if let Some(terminal) = &self.terminal {
      let state = match terminal.result {
        None => "control_center.package_terminal_running",
        Some(true) => "control_center.package_terminal_success",
        Some(false) => "control_center.package_terminal_failed",
      };
      format!(
        "F8 {} · {} · {footer}",
        tr(self.lang, "control_center.package_terminal_show"),
        tr(self.lang, state)
      )
    } else {
      footer
    }
  }

  /// The path of `page` under `Packages`, built from the rows that open it.
  pub(super) fn label_of(&self, page: PackagesPage) -> String {
    let label = |key| tr(self.lang, key).to_owned();
    match page {
      PackagesPage::Source(source) => self.source_label(source).to_owned(),
      PackagesPage::Task(source, task) => {
        format!("{} > {}", self.source_label(source), self.task_label(task))
      }
      PackagesPage::Orphans => format!(
        "{} > {}",
        self.label_of(PackagesPage::Task(
          PackageSource::Official,
          PackageTask::Remove
        )),
        label("control_center.orphans_29aae8")
      ),
      PackagesPage::Details => format!(
        "{} > {}",
        self.label_of(self.details_parent),
        self.details_target().unwrap_or_default()
      ),
      PackagesPage::Cache => label("control_center.cache"),
      PackagesPage::CacheFiles => format!(
        "{} > {}",
        label("control_center.cache"),
        label("control_center.cache_files")
      ),
      PackagesPage::History | PackagesPage::HistoryDetails(_) => label("control_center.history"),
      PackagesPage::Downgrade => label("control_center.downgrade"),
      PackagesPage::Mirrors => label("control_center.mirrors"),
      PackagesPage::MirrorEditor => format!(
        "{} > {}",
        label("control_center.mirrors"),
        label("control_center.configure_mirrors")
      ),
      PackagesPage::Home => label("control_center.packages"),
      PackagesPage::Repositories => format!(
        "{} > {}",
        self.source_label(PackageSource::Official),
        label("control_center.repositories")
      ),
      PackagesPage::RepositoryAdd => format!(
        "{} > {}",
        self.label_of(PackagesPage::Repositories),
        label("control_center.repository_add")
      ),
      PackagesPage::RepositoryList => format!(
        "{} > {}",
        self.label_of(PackagesPage::Repositories),
        label("control_center.repository_list")
      ),
      PackagesPage::RepositoryDetails(index) => format!(
        "{} > {}",
        self.label_of(PackagesPage::RepositoryList),
        self
          .repositories
          .get(index)
          .map(|repository| repository.name.as_str())
          .unwrap_or_default()
      ),
    }
  }
}
