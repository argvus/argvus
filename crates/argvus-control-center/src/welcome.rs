//! Onboarding navigation hosted in the Control Center's existing page tree.
use crate::app::{App, Route};
use crate::home::HomeDestination;
use argvus_i18n::tr;
use argvus_tui::{
  components::{StatusKind, StatusMessage},
  menu::{MenuState, MenuStyle, Row, draw_menu},
  screen::Screen,
  text::{display_width, wrap_words},
};
use argvus_welcome::state::{Progress, StateStore, StepStatus};
use crossterm::event::KeyCode;
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin, Rect},
  style::Style,
  widgets::Paragraph,
};

pub struct Step {
  pub id: &'static str,
  pub destination: HomeDestination,
}

pub fn steps() -> Vec<Step> {
  vec![
    #[cfg(feature = "locale")]
    Step {
      id: "language",
      destination: HomeDestination::LanguageRegion,
    },
    #[cfg(feature = "displays")]
    Step {
      id: "displays",
      destination: HomeDestination::Displays,
    },
    #[cfg(feature = "hardware")]
    Step {
      id: "hardware",
      destination: HomeDestination::HardwareOverview,
    },
    #[cfg(feature = "network")]
    Step {
      id: "network",
      destination: HomeDestination::Network,
    },
    #[cfg(feature = "audio")]
    Step {
      id: "audio",
      destination: HomeDestination::Audio,
    },
    #[cfg(feature = "bluetooth")]
    Step {
      id: "bluetooth",
      destination: HomeDestination::Bluetooth,
    },
    #[cfg(feature = "appearance")]
    Step {
      id: "appearance",
      destination: HomeDestination::DesktopStyle,
    },
    #[cfg(feature = "power")]
    Step {
      id: "power",
      destination: HomeDestination::Power,
    },
    #[cfg(feature = "apps")]
    Step {
      id: "applications",
      destination: HomeDestination::DefaultApplications,
    },
    #[cfg(feature = "session")]
    Step {
      id: "session",
      destination: HomeDestination::Session,
    },
  ]
}

pub struct Welcome {
  pub intro: bool,
  #[cfg(feature = "about")]
  logo: Option<argvus_control_center_about::image::Logo>,
  pub progress: Progress,
  pub selected: usize,
  pub active: bool,
  pub steps: Vec<Step>,
  pub next_focus: bool,
  pub next_blocked: bool,
  pub error: bool,
  store: Option<StateStore>,
}

impl Default for Welcome {
  fn default() -> Self {
    let store = StateStore::new().ok();
    let (progress, warning) = store.as_ref().map(StateStore::load).unwrap_or_default();
    let selected = steps()
      .iter()
      .position(|step| step.id == progress.current_category)
      .unwrap_or(0);
    Self {
      intro: true,
      #[cfg(feature = "about")]
      logo: None,
      progress,
      selected,
      active: false,
      steps: steps(),
      next_focus: false,
      next_blocked: false,
      error: warning.is_some() || store.is_none(),
      store,
    }
  }
}

impl Welcome {
  pub fn with_bluetooth(available: bool) -> Self {
    let mut guide = Self::default();
    guide
      .steps
      .retain(|step| step.id != "bluetooth" || available);
    guide.selected = guide
      .steps
      .iter()
      .position(|step| step.id == guide.progress.current_category)
      .or_else(|| {
        guide
          .steps
          .iter()
          .position(|step| guide.progress.status(step.id) == StepStatus::Pending)
      })
      .unwrap_or(0);
    guide
  }

  fn finish_current(&mut self, status: StepStatus) -> Option<bool> {
    let step = self.steps.get(self.selected)?;
    let previous = self.progress.clone();
    self.progress.set_status(step.id, status);
    let next = self.steps.get(self.selected + 1).map(|step| step.id);
    if let Some(next) = next {
      self.progress.current_category = next.to_owned();
    }
    if !self.save() {
      self.progress = previous;
      return None;
    }
    if next.is_some() {
      self.selected += 1;
    }
    Some(next.is_some())
  }

  fn save(&mut self) -> bool {
    self.error = self
      .store
      .as_ref()
      .is_none_or(|store| store.save(&mut self.progress).is_err());
    !self.error
  }
}

impl App {
  pub fn poll_welcome_request(&mut self) -> bool {
    if self.welcome.active {
      if let Some(store) = &self.welcome.store {
        let _ = store.take_open_request();
      }
      return false;
    }
    if !matches!(self.route, Route::Home | Route::Welcome) {
      return false;
    }
    if self
      .welcome
      .store
      .as_ref()
      .is_some_and(|store| store.take_open_request().unwrap_or(false))
    {
      self.open_welcome();
      return true;
    }
    false
  }

  pub fn open_welcome(&mut self) {
    self.welcome.active = false;
    self.welcome.intro = true;
    self.route = Route::Welcome;
    self.clear_global_search();
  }

  fn open_welcome_step(&mut self) {
    let Some(step) = self
      .welcome
      .steps
      .get(self.welcome.selected)
      .map(|step| (step.id, step.destination))
    else {
      return;
    };
    self.welcome.progress.started = true;
    self.welcome.progress.current_category = step.0.to_owned();
    if !self.welcome.save() {
      return;
    }
    self.open_destination(step.1);
    self.welcome.next_blocked = false;
    self.welcome.next_focus = false;
    self.welcome.active = true;
    // Settings and appearance use this when returning from their root page.
    self.return_route = Route::Home;
  }

  pub(crate) fn finish_welcome_step(&mut self, status: StepStatus) {
    match self.welcome.finish_current(status) {
      Some(true) => self.open_welcome_step(),
      Some(false) => {
        self.welcome.active = false;
        self.route = Route::Welcome;
      }
      None => {}
    }
  }

  pub fn handle_welcome(&mut self, key: KeyCode) {
    if self.welcome.intro {
      match key {
        KeyCode::F(6) => self.welcome.intro = false,
        KeyCode::BackTab => self.welcome.next_focus = !self.welcome.next_focus,
        KeyCode::Enter if self.welcome.next_focus => self.welcome.intro = false,
        KeyCode::Esc => {
          self.welcome.active = false;
          self.route = Route::Home;
        }
        _ => {}
      }
      return;
    }
    match key {
      KeyCode::Up => {
        self.welcome.selected = self.welcome.selected.saturating_sub(1);
      }
      KeyCode::Down => {
        self.welcome.selected =
          (self.welcome.selected + 1).min(self.welcome.steps.len().saturating_sub(1));
      }
      KeyCode::Enter | KeyCode::Char('o') => self.open_welcome_step(),
      KeyCode::Char('s') => self.finish_welcome_step(StepStatus::Skipped),
      KeyCode::Char('u') => self.finish_welcome_step(StepStatus::NotApplicable),
      KeyCode::Char('f') => {
        let completed = self.welcome.progress.completed;
        self.welcome.progress.completed = true;
        if self.welcome.save() {
          self.welcome.active = false;
          self.route = Route::Home;
        } else {
          self.welcome.progress.completed = completed;
        }
      }
      KeyCode::Esc => {
        self.welcome.active = false;
        self.route = Route::Home;
      }
      _ => {}
    }
  }
}

#[cfg(test)]
pub fn draw(app: &mut App, frame: &mut Frame) {
  draw_in(app, frame, frame.area());
}

pub fn draw_in(app: &mut App, frame: &mut Frame, area: ratatui::layout::Rect) {
  let title = format!(
    "{} > {}",
    tr(app.lang, "control_center.card_tools"),
    tr(app.lang, "control_center.welcome_title")
  );
  if app.welcome.intro {
    let next = tr(app.lang, "control_center.welcome_next");
    let inner = Screen::new(&app.theme, app.lang, &title, next)
      .without_heading()
      .draw(frame, area)
      .body;
    let height = inner.height.saturating_sub(5).min(10);
    let width = inner.width.min(height.saturating_mul(2));
    let logo_area = ratatui::layout::Rect::new(
      inner.x + inner.width.saturating_sub(width) / 2,
      inner.y + 2 + inner.height.saturating_sub(height + 5) / 2,
      width,
      height,
    );
    #[cfg(not(feature = "about"))]
    let visible = false;
    #[cfg(feature = "about")]
    let visible;
    #[cfg(feature = "about")]
    {
      let logo = app
        .welcome
        .logo
        .get_or_insert_with(argvus_control_center_about::image::Logo::new);
      visible = logo.is_visible();
      logo.sync_target(ratatui::layout::Size::new(width, height));
      if logo.is_graphics() {
        logo.render_graphics(frame, logo_area, &app.theme);
      } else {
        frame.render_widget(
          Paragraph::new(logo.lines(width.into(), height.into(), &app.theme)),
          logo_area,
        );
      }
    }
    if !visible {
      frame.render_widget(Paragraph::new("ARGVUS").centered(), logo_area);
    }
    frame.render_widget(
      Paragraph::new(tr(app.lang, "control_center.welcome_heading"))
        .centered()
        .style(Style::default().fg(app.theme.accent)),
      ratatui::layout::Rect::new(
        inner.x,
        logo_area.bottom().min(inner.bottom().saturating_sub(2)),
        inner.width,
        1,
      ),
    );
  } else {
    draw_steps(app, frame, area, &title);
  }
  if !app.welcome.progress.opened {
    app.welcome.progress.opened = true;
    if !app.welcome.save() {
      app.welcome.progress.opened = false;
    }
  }
}

/// Fewest lines left to the checklist when the texts around it are long.
const MINIMUM_STEP_LINES: usize = 4;

/// Draws the checklist between its introduction and the notes on how it works.
fn draw_steps(app: &App, frame: &mut Frame, area: Rect, title: &str) {
  let text = |key: &str| tr(app.lang, key);
  let status = if app.welcome.error {
    Some((StatusKind::Error, "control_center.welcome_save_error"))
  } else if app.welcome.progress.completed {
    Some((StatusKind::Success, "control_center.welcome_finished"))
  } else {
    None
  };
  let status = status.map(|(kind, key)| StatusMessage {
    kind,
    text: text(key).to_owned(),
  });
  let keys = text("control_center.welcome_keys");
  let body = Screen::new(&app.theme, app.lang, title, keys)
    .status(status.as_ref())
    .draw(frame, area)
    .body;

  let width = usize::from(body.width.saturating_sub(2));
  let mut room = usize::from(body.height).saturating_sub(MINIMUM_STEP_LINES);
  // A text that does not fit whole is left out rather than cut.
  let mut take = |lines: Vec<String>| {
    if lines.len() > room {
      return Vec::new();
    }
    room -= lines.len();
    lines
  };
  // A narrow footer drops shortcuts, so here they are listed in full.
  let keys = if display_width(keys) > width {
    take(wrap_words(keys, width))
  } else {
    Vec::new()
  };
  let note = if status.is_none() {
    take(wrap_words(text("control_center.welcome_return"), width))
  } else {
    Vec::new()
  };
  let intro = take(wrap_words(text("control_center.welcome_intro"), width));
  let notes: Vec<String> = note.into_iter().chain(keys).collect();

  let length = |lines: &[String]| Constraint::Length(u16::try_from(lines.len()).unwrap_or(0));
  let areas = Layout::vertical([length(&intro), Constraint::Min(0), length(&notes)]).split(body);
  for (lines, area) in [(intro, areas[0]), (notes, areas[2])] {
    frame.render_widget(
      Paragraph::new(lines.join("\n")).style(Style::default().fg(app.theme.muted)),
      area.inner(Margin::new(1, 0)),
    );
  }
  let rows = step_rows(app);
  let mut menu = MenuState::default();
  menu.select(&rows, &app.welcome.selected);
  let style = MenuStyle { icons: false };
  draw_menu(frame, areas[1], &app.theme, &rows, &mut menu, style);
}

/// One row per step, with its mark in front and its state as the detail.
fn step_rows(app: &App) -> Vec<Row<usize>> {
  app
    .welcome
    .steps
    .iter()
    .enumerate()
    .map(|(index, step)| {
      let (mark, status) = match app.welcome.progress.status(step.id) {
        StepStatus::Reviewed => ("[x]", "reviewed"),
        StepStatus::Skipped => ("[-]", "skipped"),
        StepStatus::NotApplicable => ("[-]", "not_applicable"),
        StepStatus::Pending => ("[ ]", "pending"),
      };
      let label = tr(
        app.lang,
        &format!("control_center.welcome_step_{}", step.id),
      );
      let status = tr(app.lang, &format!("control_center.welcome_status_{status}"));
      Row::submenu(index, format!("{mark} {label}")).detail(status)
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  fn welcome(directory: &std::path::Path) -> Welcome {
    Welcome {
      intro: false,
      #[cfg(feature = "about")]
      logo: None,
      progress: Progress::default(),
      selected: 0,
      active: false,
      steps: steps(),
      next_focus: false,
      next_blocked: false,
      error: false,
      store: Some(StateStore::at(directory.to_path_buf())),
    }
  }

  #[cfg(all(feature = "locale", feature = "displays"))]
  #[test]
  fn confirmation_checks_language_and_persists_the_next_step() {
    let directory = tempfile::tempdir().unwrap();
    let mut welcome = welcome(directory.path());
    assert_eq!(welcome.finish_current(StepStatus::Reviewed), Some(true));
    assert_eq!(welcome.progress.status("language"), StepStatus::Reviewed);
    assert_eq!(steps()[welcome.selected].id, "displays");
    let progress = welcome.store.as_ref().unwrap().load().0;
    assert_eq!(progress.current_category, "displays");
    assert_eq!(progress.status("language"), StepStatus::Reviewed);
  }

  #[cfg(feature = "locale")]
  #[test]
  fn skipping_advances_without_a_check_and_save_failure_keeps_the_step_pending() {
    let directory = tempfile::tempdir().unwrap();
    let mut guide = welcome(directory.path());
    guide.finish_current(StepStatus::Skipped);
    assert_eq!(guide.progress.status("language"), StepStatus::Skipped);
    let path = directory.path().join("file");
    std::fs::write(&path, "not a directory").unwrap();
    let mut guide = welcome(&path);
    assert_eq!(guide.finish_current(StepStatus::Reviewed), None);
    assert_eq!(guide.selected, 0);
    assert_eq!(guide.progress.status("language"), StepStatus::Pending);
    assert!(guide.error);
  }

  #[test]
  fn home_entry_and_return_from_settings_stay_in_the_same_app() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = App::new(crate::app::InitialRoute::Home);
    app.welcome = welcome(directory.path());
    app.open_destination(HomeDestination::Welcome);
    assert_eq!(app.route, Route::Welcome);
    app.route = Route::Settings;
    app.welcome.active = true;
    app.settings.navigation = argvus_control_center_settings::navigation::Navigation::new(
      argvus_control_center_settings::Page::Main,
    );
    crate::event::handle(
      &mut app,
      crossterm::event::Event::Key(crossterm::event::KeyEvent::from(KeyCode::Esc)),
    );
    assert_eq!(app.route, Route::Welcome);
    assert_eq!(app.welcome.progress.status("language"), StepStatus::Pending);
    assert_eq!(app.welcome.progress.status("language"), StepStatus::Pending);
    app.handle_welcome(KeyCode::Esc);
    assert_eq!(app.route, Route::Home);
    assert!(!app.welcome.active);
  }

  #[cfg(feature = "locale")]
  #[test]
  fn checklist_renders_translated_checks_and_records_first_open() {
    for (locale, width, height) in [("en-US", 100, 24), ("pt-BR", 60, 18)] {
      let directory = tempfile::tempdir().unwrap();
      let mut app = App::new(crate::app::InitialRoute::Welcome);
      app.lang = argvus_i18n::Lang::for_locale(locale);
      app.welcome = welcome(directory.path());
      app
        .welcome
        .progress
        .set_status("language", StepStatus::Reviewed);
      let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
      terminal.draw(|frame| draw(&mut app, frame)).unwrap();
      let contents: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect();
      assert!(contents.contains("[x]"));
      assert!(contents.contains(tr(app.lang, "control_center.welcome_title")));
      assert!(contents.contains(tr(app.lang, "control_center.card_tools")));
      assert!(!contents.contains("control_center."));
      assert!(app.welcome.store.as_ref().unwrap().load().0.opened);
    }
  }

  #[test]
  fn request_waits_for_home_without_discarding_the_current_page() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = App::new(crate::app::InitialRoute::Home);
    app.welcome = welcome(directory.path());
    app.welcome.store.as_ref().unwrap().request_open().unwrap();
    app.route = Route::Config;
    assert!(!app.poll_welcome_request());
    assert_eq!(app.route, Route::Config);
    app.route = Route::Home;
    assert!(app.poll_welcome_request());
    assert_eq!(app.route, Route::Welcome);
    assert!(
      !app
        .welcome
        .store
        .as_ref()
        .unwrap()
        .take_open_request()
        .unwrap()
    );
  }

  #[cfg(feature = "bluetooth")]
  #[test]
  fn bluetooth_visibility_matches_the_home_capability() {
    assert!(
      !Welcome::with_bluetooth(false)
        .steps
        .iter()
        .any(|step| step.id == "bluetooth")
    );
    assert!(
      Welcome::with_bluetooth(true)
        .steps
        .iter()
        .any(|step| step.id == "bluetooth")
    );
  }

  #[cfg(feature = "locale")]
  #[test]
  fn escape_then_enter_does_not_complete_the_step() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = App::new(crate::app::InitialRoute::Welcome);
    app.welcome = welcome(directory.path());
    app.welcome.active = true;
    app.route = Route::Settings;
    app.settings.navigation = argvus_control_center_settings::navigation::Navigation::new(
      argvus_control_center_settings::Page::Main,
    );
    crate::event::handle(
      &mut app,
      crossterm::event::Event::Key(crossterm::event::KeyEvent::from(KeyCode::Esc)),
    );
    assert_eq!(app.route, Route::Welcome);
    app.handle_welcome(KeyCode::Enter);
    assert_eq!(app.welcome.progress.status("language"), StepStatus::Pending);
    assert_eq!(app.welcome.selected, 0);
  }

  #[test]
  fn intro_renders_welcome_in_both_languages() {
    for locale in ["en-US", "pt-BR"] {
      let directory = tempfile::tempdir().unwrap();
      let mut app = App::new(crate::app::InitialRoute::Welcome);
      app.welcome = welcome(directory.path());
      app.welcome.intro = true;
      app.lang = argvus_i18n::Lang::for_locale(locale);
      #[cfg(feature = "about")]
      {
        app.welcome.logo = Some(argvus_control_center_about::image::Logo::new());
      }
      let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
      terminal.draw(|frame| draw(&mut app, frame)).unwrap();
      let contents: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect();
      assert!(contents.contains("WELCOME"));
      assert!(!contents.contains("control_center.welcome_heading"));
    }
  }

  #[test]
  fn intro_advances_without_changing_progress() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = App::new(crate::app::InitialRoute::Welcome);
    app.welcome = welcome(directory.path());
    app.welcome.intro = true;
    app.handle_welcome(KeyCode::Char('s'));
    assert!(app.welcome.intro);
    assert!(!app.welcome.progress.started);
    app.handle_welcome(KeyCode::F(6));
    assert!(!app.welcome.intro);
    assert!(!app.welcome.progress.started);
    assert_eq!(app.welcome.selected, 0);
  }

  #[test]
  fn cli_route_enters_the_integrated_page() {
    assert_eq!(
      crate::cli::parse(&["welcome".into()]).unwrap(),
      Some(crate::app::InitialRoute::Welcome)
    );
  }
}
