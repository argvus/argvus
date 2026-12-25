//! Launcher preferences: asynchronous canonical persistence and explicit file roots.
use argvus_i18n::{Lang, tr};
use argvus_launcher_core::settings::{ApplicationSort, DisplayMode, SOURCES, Settings};
use argvus_theme::Theme;
use argvus_tui::{
  action_buttons::{ActionButton, ActionEvent, ActionFocus, enabled_indexes},
  components::{StatusKind, StatusMessage},
  hints::action_bar_hints,
  icons,
  menu::{MenuState, MenuStyle, Row as MenuRow, draw_menu},
  screen::Screen,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use std::sync::mpsc::{self, Receiver};

/// What a row of the list changes.
#[derive(Clone, PartialEq)]
enum Row {
  DisplayMode(DisplayMode),
  Source(String),
  ApplicationOrder,
  OpenNow,
  Recent,
  Index,
  Pause,
  Hidden,
  Motion,
  Icons,
  Root(usize),
  Exclude(usize),
  Favorite(usize),
  Clear,
  ClearUsage,
}

/// Actions of the whole page, in the bottom bar.
#[derive(Clone, Copy)]
enum PageAction {
  AddRoot,
  AddExclude,
  Rebuild,
}

#[derive(Clone, Copy)]
enum Operation {
  Save,
  RebuildIndex,
  ClearIndex,
  ClearUsage,
}
enum Work {
  Loaded(Settings, (usize, u64)),
  Failed(String),
}

#[derive(Default)]
pub struct LauncherPage {
  settings: Option<Settings>,
  /// Position among the selectable rows; section titles do not count.
  selected: usize,
  actions: ActionFocus,
  editing: Option<(bool, String)>,
  receiver: Option<Receiver<Work>>,
  error: bool,
  index: (usize, u64),
}

impl LauncherPage {
  fn display_mode_label(lang: Lang, mode: DisplayMode) -> &'static str {
    let key = match mode {
      DisplayMode::Classic => "control_center.launcher_display_mode_classic",
      DisplayMode::WindowedGrid => "control_center.launcher_display_mode_windowed_grid",
      DisplayMode::FullscreenGrid => "control_center.launcher_display_mode_fullscreen_grid",
    };
    tr(lang, key)
  }

  pub fn open(&mut self) {
    self.selected = 0;
    self.actions.focus_list();
    self.editing = None;
    self.start(None, Operation::Save);
  }
  fn start(&mut self, settings: Option<Settings>, operation: Operation) {
    if self.receiver.is_some() {
      return;
    }
    let previous = self.settings.clone();
    let (sender, receiver) = mpsc::channel();
    self.receiver = Some(receiver);
    self.error = false;
    std::thread::spawn(move || {
      let result = (|| {
        if let Some(settings) = settings {
          if let Some(previous) = previous {
            settings.save_changes(&previous)?;
          } else {
            settings.save()?;
          }
        }
        match operation {
          Operation::Save => {}
          Operation::RebuildIndex => argvus_launcher_core::rebuild_index()?,
          Operation::ClearIndex => argvus_launcher_core::clear_index()?,
          Operation::ClearUsage => argvus_launcher_core::clear_usage_history()?,
        }
        Ok::<_, String>((Settings::load()?, argvus_launcher_core::index_status()))
      })();
      let work = match result {
        Ok((settings, index)) => Work::Loaded(settings, index),
        Err(error) => Work::Failed(error),
      };
      let _ = sender.send(work);
    });
  }
  pub fn poll(&mut self) -> bool {
    let Some(receiver) = &self.receiver else {
      return false;
    };
    match receiver.try_recv() {
      Ok(work) => {
        self.receiver = None;
        match work {
          Work::Loaded(settings, index) => {
            self.settings = Some(settings);
            self.index = index;
          }
          Work::Failed(error) => {
            argvus_control_center_core::diagnostics::error(&format!("launcher settings: {error}"));
            self.error = true;
          }
        }
        true
      }
      Err(mpsc::TryRecvError::Disconnected) => {
        self.receiver = None;
        self.error = true;
        true
      }
      _ => false,
    }
  }
  pub fn busy(&self) -> bool {
    self.receiver.is_some()
  }

  pub fn paste(&mut self, text: &str) {
    if let Some((_, input)) = &mut self.editing {
      input.extend(text.chars().filter(|character| !character.is_control()));
    }
  }

  pub fn captures_text(&self) -> bool {
    self.editing.is_some()
  }

  fn rows(&self, lang: Lang) -> Vec<MenuRow<Row>> {
    let Some(settings) = &self.settings else {
      return Vec::new();
    };
    let mut rows = vec![MenuRow::section(tr(
      lang,
      "control_center.launcher_display_mode",
    ))];
    rows.extend(DisplayMode::ALL.into_iter().map(|mode| {
      MenuRow::choice(
        Row::DisplayMode(mode),
        Self::display_mode_label(lang, mode),
        settings.display_mode == mode,
      )
    }));
    rows.extend(Self::source_rows(settings, lang));
    rows.extend(Self::index_rows(settings, lang));
    rows.push(MenuRow::section(tr(lang, "control_center.appearance")));
    rows.extend([
      Self::toggle(lang, Row::Motion, "motion", settings.reduced_motion).icon(icons::ANIMATION),
      Self::toggle(lang, Row::Icons, "icons", settings.show_icons).icon(icons::GRID),
    ]);
    if !settings.favorites.is_empty() {
      rows.push(MenuRow::section(tr(
        lang,
        "control_center.launcher_favorite",
      )));
      rows.extend(
        settings
          .favorites
          .iter()
          .enumerate()
          .map(|(index, id)| MenuRow::action(Row::Favorite(index), id.to_string())),
      );
    }
    rows
  }

  fn toggle(lang: Lang, row: Row, key: &str, enabled: bool) -> MenuRow<Row> {
    let label = tr(lang, &format!("control_center.launcher_{key}"));
    MenuRow::toggle(row, label, enabled)
  }

  /// Where the launcher searches and in which order it shows the results. The
  /// sources come first: reordering them counts from the start of the section.
  fn source_rows(settings: &Settings, lang: Lang) -> Vec<MenuRow<Row>> {
    let mut rows = vec![MenuRow::section(tr(
      lang,
      "control_center.launcher_sources",
    ))];
    let mut ordered = settings.sources.clone();
    for source in SOURCES {
      if !ordered.iter().any(|s| s == source) {
        ordered.push(source.into());
      }
    }
    rows.extend(ordered.into_iter().map(|source| {
      let label = tr(lang, &format!("control_center.launcher_source_{source}"));
      let enabled = settings.enabled(&source);
      MenuRow::toggle(Row::Source(source), label, enabled)
    }));
    let application_sort = match settings.application_sort {
      ApplicationSort::Alphabetical => "control_center.launcher_sort_alphabetical",
      ApplicationSort::Recent => "control_center.launcher_sort_recent",
    };
    rows.extend([
      MenuRow::action(
        Row::ApplicationOrder,
        tr(lang, "control_center.launcher_application_order"),
      )
      .icon(icons::SORT)
      .detail(tr(lang, application_sort)),
      Self::toggle(lang, Row::OpenNow, "open_now", settings.show_open_now).icon(icons::PLAY),
      Self::toggle(lang, Row::Recent, "recent", settings.recent_files).icon(icons::HISTORY),
      MenuRow::action(
        Row::ClearUsage,
        tr(lang, "control_center.launcher_clear_usage"),
      )
      .icon(icons::CLEAN),
    ]);
    rows
  }

  /// The file index and the folders it covers.
  fn index_rows(settings: &Settings, lang: Lang) -> Vec<MenuRow<Row>> {
    let mut rows = vec![
      MenuRow::section(tr(lang, "control_center.launcher_index_count")),
      Self::toggle(lang, Row::Index, "index", settings.index_enabled).icon(icons::DATABASE),
      Self::toggle(lang, Row::Pause, "pause", settings.index_paused).icon(icons::STOP),
      Self::toggle(lang, Row::Hidden, "hidden", settings.include_hidden).icon(icons::VISIBLE),
    ];
    rows.extend(settings.roots.iter().enumerate().map(|(index, path)| {
      MenuRow::action(Row::Root(index), tr(lang, "control_center.launcher_root"))
        .icon(icons::FOLDER)
        .detail(path.display().to_string())
    }));
    rows.extend(settings.exclusions.iter().enumerate().map(|(index, path)| {
      MenuRow::action(
        Row::Exclude(index),
        tr(lang, "control_center.launcher_exclude"),
      )
      .icon(icons::FILTER)
      .detail(path.display().to_string())
    }));
    rows.push(
      MenuRow::action(Row::Clear, tr(lang, "control_center.launcher_clear")).icon(icons::DELETE),
    );
    rows
  }

  fn action_rows(&self, lang: Lang) -> Vec<MenuRow<PageAction>> {
    if self.settings.is_none() {
      return Vec::new();
    }
    let ready = !self.busy() && self.editing.is_none();
    [
      (PageAction::AddRoot, "add_root"),
      (PageAction::AddExclude, "add_exclude"),
      (PageAction::Rebuild, "rebuild"),
    ]
    .map(|(action, key)| {
      let label = tr(lang, &format!("control_center.launcher_{key}"));
      MenuRow::action(action, label).enabled(ready)
    })
    .into()
  }

  fn run_action(&mut self, action: PageAction) {
    match action {
      PageAction::AddRoot => self.editing = Some((false, String::new())),
      PageAction::AddExclude => self.editing = Some((true, String::new())),
      PageAction::Rebuild => {
        let Some(mut settings) = self.settings.clone() else {
          return;
        };
        Self::set_file_indexing(&mut settings, true);
        settings.index_paused = false;
        self.start(Some(settings), Operation::RebuildIndex);
      }
    }
  }

  /// The files source and the index flag are two views of the same capability:
  /// enabling either one searches HOME, disabling either one stops file search.
  fn set_file_indexing(settings: &mut Settings, enabled: bool) {
    if enabled && !settings.enabled("files") {
      settings.sources.push("files".into());
    }
    if !enabled {
      settings.sources.retain(|source| source != "files");
    }
    settings.index_enabled = enabled;
  }

  fn toggle_source(settings: &mut Settings, source: &str) {
    if settings.enabled(source) {
      settings.sources.retain(|enabled| enabled != source);
      if source == "files" {
        Self::set_file_indexing(settings, false);
      }
    } else {
      settings.sources.push(source.to_owned());
      if source == "files" {
        Self::set_file_indexing(settings, true);
      }
    }
  }

  pub fn handle(&mut self, key: KeyEvent, lang: Lang) -> bool {
    if let Some((exclude, input)) = &mut self.editing {
      match key.code {
        KeyCode::Esc => {
          self.editing = None;
        }
        KeyCode::Backspace => {
          input.pop();
        }
        KeyCode::Char(ch) => input.push(ch),
        KeyCode::Enter => {
          let path = std::path::PathBuf::from(input.trim());
          if !path.is_absolute() {
            self.error = true;
            return false;
          }
          let Some(mut settings) = self.settings.clone() else {
            return false;
          };
          let paths = if *exclude {
            &mut settings.exclusions
          } else {
            &mut settings.roots
          };
          if !paths.contains(&path) {
            paths.push(path);
          }
          self.editing = None;
          self.start(Some(settings), Operation::Save);
        }
        _ => {}
      }
      return false;
    }
    if key.code == KeyCode::Esc {
      return true;
    }
    if self.receiver.is_some() {
      return false;
    }
    match self.actions.handle(key.code, &self.action_rows(lang)) {
      ActionEvent::None => {}
      ActionEvent::Moved => return false,
      ActionEvent::Run(action) => {
        self.run_action(action);
        return false;
      }
    }
    let rows: Vec<Row> = self
      .rows(lang)
      .iter()
      .filter_map(|row| row.id().cloned())
      .collect();
    let Some(row) = rows.get(self.selected).cloned() else {
      if key.code == KeyCode::Enter {
        self.open();
      }
      return false;
    };
    let Some(mut settings) = self.settings.clone() else {
      return false;
    };
    if key.modifiers.contains(KeyModifiers::CONTROL)
      && matches!(key.code, KeyCode::Up | KeyCode::Down)
    {
      if let Row::Source(source) = row
        && let Some(index) = settings.sources.iter().position(|s| s == &source)
      {
        let next = if key.code == KeyCode::Up {
          index.saturating_sub(1)
        } else {
          (index + 1).min(settings.sources.len() - 1)
        };
        settings.sources.swap(index, next);
        self.selected = DisplayMode::ALL.len() + next;
        self.start(Some(settings), Operation::Save);
      }
      return false;
    }
    match key.code {
      KeyCode::Up => self.selected = self.selected.saturating_sub(1),
      KeyCode::Down => self.selected = (self.selected + 1).min(rows.len().saturating_sub(1)),
      KeyCode::Enter | KeyCode::Char(' ') => {
        match row {
          Row::DisplayMode(mode) => settings.display_mode = mode,
          Row::Source(source) => Self::toggle_source(&mut settings, &source),
          Row::Recent => settings.recent_files = !settings.recent_files,
          Row::Index => {
            let enable = !settings.index_enabled;
            Self::set_file_indexing(&mut settings, enable);
          }
          Row::Pause => settings.index_paused = !settings.index_paused,
          Row::Hidden => settings.include_hidden = !settings.include_hidden,
          Row::Motion => settings.reduced_motion = !settings.reduced_motion,
          Row::Icons => settings.show_icons = !settings.show_icons,
          Row::OpenNow => settings.show_open_now = !settings.show_open_now,
          Row::ApplicationOrder => {
            settings.application_sort = match settings.application_sort {
              ApplicationSort::Alphabetical => ApplicationSort::Recent,
              ApplicationSort::Recent => ApplicationSort::Alphabetical,
            };
          }
          Row::Clear => {
            self.start(None, Operation::ClearIndex);
            return false;
          }
          Row::ClearUsage => {
            self.start(None, Operation::ClearUsage);
            return false;
          }
          _ => return false,
        }
        self.start(Some(settings), Operation::Save);
      }
      KeyCode::Delete => {
        match row {
          Row::Root(i) => {
            settings.roots.remove(i);
          }
          Row::Exclude(i) => {
            settings.exclusions.remove(i);
          }
          Row::Favorite(i) => {
            settings.favorites.remove(i);
          }
          _ => return false,
        }
        self.selected = self.selected.saturating_sub(1);
        self.start(Some(settings), Operation::Save);
      }
      KeyCode::F(5) => self.open(),
      _ => {}
    }
    false
  }
  pub fn breadcrumb(lang: Lang) -> String {
    format!(
      "{} > {}",
      argvus_control_center_core::navigation::HomeCardId::Preferences.label(lang),
      tr(lang, "control_center.launcher_search")
    )
  }
  pub fn draw(&self, frame: &mut Frame, lang: Lang, theme: &Theme) {
    self.draw_in(frame, lang, theme, frame.area());
  }

  pub fn draw_in(&self, frame: &mut Frame, lang: Lang, theme: &Theme, area: ratatui::layout::Rect) {
    let path = Self::breadcrumb(lang);
    let indexed = format!(
      "{}: {}",
      tr(lang, "control_center.launcher_index_count"),
      self.index.0
    );
    let action_rows = self.action_rows(lang);
    let buttons: Vec<ActionButton> = action_rows.iter().map(ActionButton::from_row).collect();
    let status = self.status_message(lang);
    let hints = self.footer(lang, !enabled_indexes(&action_rows).is_empty());
    let body = Screen::new(theme, lang, &path, &hints)
      .context(&indexed)
      .actions(&buttons, self.actions.cursor())
      .status(status.as_ref())
      .draw(frame, area)
      .body;
    let rows = self.rows(lang);
    let mut menu = MenuState::default();
    if let Some(selected) = rows.iter().filter_map(MenuRow::id).nth(self.selected) {
      menu.select(&rows, selected);
    }
    let style = MenuStyle {
      icons: argvus_control_center_core::config::AppConfig::icons_enabled(),
    };
    draw_menu(frame, body, theme, &rows, &mut menu, style);
  }

  /// The path being typed, the last error or the running operation.
  fn status_message(&self, lang: Lang) -> Option<StatusMessage> {
    let info = |text: String| StatusMessage {
      kind: StatusKind::Info,
      text,
    };
    if self.error {
      return Some(StatusMessage {
        kind: StatusKind::Error,
        text: match &self.editing {
          // The path stays visible while it is corrected.
          Some((_, input)) => format!("{}: {input}", tr(lang, "control_center.launcher_error")),
          None => tr(lang, "control_center.launcher_error").into(),
        },
      });
    }
    if let Some((_, input)) = &self.editing {
      let label = tr(lang, "control_center.launcher_path");
      return Some(info(format!("{label}: {input}▌")));
    }
    self
      .busy()
      .then(|| info(tr(lang, "control_center.loading").into()))
  }

  fn footer(&self, lang: Lang, has_actions: bool) -> String {
    if self.actions.cursor().is_some() {
      return action_bar_hints(lang);
    }
    let keys = tr(lang, "control_center.launcher_hints");
    let help = format!("? {}", tr(lang, "control_center.hint.help"));
    match keys.rsplit_once(" · ") {
      Some((keys, back)) if has_actions => format!(
        "{keys} · Tab {} · {back} · {help}",
        tr(lang, "control_center.actions")
      ),
      _ => format!("{keys} · {help}"),
    }
  }
}

impl crate::app::App {
  /// Dispatches navigation requested while the existing window is focused.
  pub fn poll_launcher_request(&mut self) -> bool {
    let Some(directory) = std::env::var_os("XDG_RUNTIME_DIR") else {
      return false;
    };
    let path = std::path::PathBuf::from(directory).join("argvus-control-center-search.json");
    let Ok(bytes) = std::fs::read(&path) else {
      return false;
    };
    if std::fs::remove_file(&path).is_err() {
      return false;
    }
    let Ok(arguments) = serde_json::from_slice::<Vec<String>>(&bytes) else {
      return false;
    };
    if arguments.as_slice() == ["launcher"] {
      self.open_launcher();
      return true;
    }
    if arguments.len() == 2 && arguments[0] == "--search-id" {
      let route = self
        .search_registry
        .entries()
        .iter()
        .find(|entry| entry.id == arguments[1])
        .map(|entry| entry.route.clone());
      if let Some(route) = route {
        self.open_search_route(&route);
        return true;
      }
    }
    false
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use argvus_tui::menu::RowKind;

  #[test]
  fn breadcrumb_and_cli_match_preferences_destination() {
    let lang = Lang::for_locale("en-US");
    assert_eq!(
      LauncherPage::breadcrumb(lang),
      "Preferences > Launcher and Search"
    );
    assert_eq!(
      crate::cli::parse(&["launcher".into()]).unwrap(),
      Some(crate::app::InitialRoute::Launcher)
    );
    let rows = crate::home::catalog::home_rows(lang, crate::home::HomeAvailability::default());
    assert!(rows.iter().any(|row| matches!(
      row,
      crate::home::HomeRow::Item {
        destination: crate::home::HomeDestination::Launcher,
        ..
      }
    )));
  }

  #[test]
  fn launcher_search_preferences_include_open_now_and_application_order() {
    let page = LauncherPage {
      settings: Some(Settings::default()),
      ..LauncherPage::default()
    };

    let rows = page.rows(Lang::for_locale("en-US"));

    let row = |id: Row| rows.iter().find(|row| row.id() == Some(&id)).unwrap();
    assert_eq!(row(Row::OpenNow).label(), "Open now");
    assert_eq!(
      row(Row::ApplicationOrder).detail_text(),
      Some("Recently opened")
    );
  }

  #[test]
  fn adding_a_folder_and_rebuilding_are_reached_from_the_action_bar() {
    let lang = Lang::for_locale("en-US");
    let mut page = LauncherPage {
      settings: Some(Settings::default()),
      ..LauncherPage::default()
    };
    let labels: Vec<String> = page
      .action_rows(lang)
      .iter()
      .map(|row| row.label().to_owned())
      .collect();
    assert_eq!(
      labels,
      ["Add indexed folder", "Add exclusion", "Rebuild index"]
    );
    page.handle(KeyCode::Tab.into(), lang);
    page.handle(KeyCode::Right.into(), lang);
    page.handle(KeyCode::Enter.into(), lang);
    assert_eq!(page.editing, Some((true, String::new())));
  }

  #[test]
  fn display_mode_rows_list_exactly_three_modes_and_mark_the_current_one() {
    let settings = Settings {
      display_mode: DisplayMode::FullscreenGrid,
      ..Settings::default()
    };
    let page = LauncherPage {
      settings: Some(settings),
      ..LauncherPage::default()
    };
    let rows = page.rows(Lang::for_locale("en-US"));
    let modes: Vec<_> = rows
      .iter()
      .filter_map(|row| match row.id() {
        Some(Row::DisplayMode(mode)) => Some((*mode, row.kind())),
        _ => None,
      })
      .collect();
    assert_eq!(
      modes.iter().map(|(mode, _)| *mode).collect::<Vec<_>>(),
      DisplayMode::ALL.to_vec()
    );
    assert_eq!(modes[0].1, RowKind::Choice { current: false });
    assert_eq!(modes[2].1, RowKind::Choice { current: true });
    assert_eq!(rows[0].label(), "Launcher Display Mode");
  }

  #[test]
  fn section_headings_are_not_selectable() {
    let page = LauncherPage {
      settings: Some(Settings::default()),
      ..LauncherPage::default()
    };
    let rows = page.rows(Lang::for_locale("en-US"));
    let headings: Vec<_> = rows.iter().filter(|row| row.is_section()).collect();
    assert!(headings.len() >= 4);
    assert!(headings.iter().all(|row| row.id().is_none()));
  }

  #[test]
  fn files_source_toggle_controls_file_index() {
    let mut settings = Settings {
      sources: Vec::new(),
      index_enabled: false,
      ..Settings::default()
    };
    LauncherPage::toggle_source(&mut settings, "files");
    assert!(settings.enabled("files"));
    assert!(settings.index_enabled);

    LauncherPage::toggle_source(&mut settings, "files");
    assert!(!settings.enabled("files"));
    assert!(!settings.index_enabled);
  }

  #[test]
  fn index_toggle_controls_files_source() {
    let mut settings = Settings {
      sources: Vec::new(),
      index_enabled: false,
      ..Settings::default()
    };
    LauncherPage::set_file_indexing(&mut settings, true);
    assert!(settings.enabled("files"));
    assert!(settings.index_enabled);

    LauncherPage::set_file_indexing(&mut settings, false);
    assert!(!settings.enabled("files"));
    assert!(!settings.index_enabled);
  }
}
