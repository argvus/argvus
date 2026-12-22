//! Terminal interface of the forecast: state, keys and event loop.
mod view;

use super::*;
use argvus_tui::{
  announcements,
  terminal::{TerminalGuard, install_panic_hook},
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::widgets::TableState;

/// Longest city query, in characters.
const MAX_QUERY: usize = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
  Now,
  Hourly,
  Daily,
}

impl Tab {
  const ALL: [Self; 3] = [Self::Now, Self::Hourly, Self::Daily];

  fn next(self) -> Self {
    match self {
      Self::Now => Self::Hourly,
      Self::Hourly => Self::Daily,
      Self::Daily => Self::Now,
    }
  }

  fn previous(self) -> Self {
    match self {
      Self::Now => Self::Daily,
      Self::Hourly => Self::Now,
      Self::Daily => Self::Hourly,
    }
  }
}

enum SearchJob {
  Cities(Result<Vec<Place>, String>),
  Detect(Result<String, String>),
}

/// What the location page tells about the last action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Notice {
  #[default]
  None,
  NoResults,
  RequestFailed,
  UnitChanged,
}

#[derive(Default)]
struct Locations {
  query: String,
  results: Vec<Place>,
  job: Option<mpsc::Receiver<SearchJob>>,
  /// Zero is the search field; the results follow it.
  selected: usize,
  /// The search field receives the typed characters.
  is_typing: bool,
  notice: Notice,
  is_confirming_clear: bool,
}

impl Locations {
  fn start(&mut self, work: impl FnOnce() -> SearchJob + Send + 'static) {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
      let _ = sender.send(work());
    });
    self.job = Some(receiver);
  }

  fn selected_place(&self) -> Option<&Place> {
    self.results.get(self.selected.checked_sub(1)?)
  }
}

/// Values read from the user files once per frame, before drawing.
struct Reading {
  place: String,
  status: String,
  fahrenheit: bool,
}

struct App {
  dashboard: Dashboard,
  tab: Tab,
  /// Selection and scroll position of the list in the current tab.
  table: TableState,
  locations: Option<Locations>,
}

impl App {
  fn new(mut dashboard: Dashboard) -> Self {
    dashboard.logs_errors = false;
    Self {
      dashboard,
      tab: Tab::Now,
      table: TableState::new().with_selected(0),
      locations: None,
    }
  }

  fn reading(&self) -> Reading {
    let dashboard = &self.dashboard;
    Reading {
      place: dashboard
        .data
        .as_ref()
        .map(|data| place_name(&dashboard.files, data))
        .unwrap_or_default(),
      status: dashboard.status(),
      fahrenheit: fahrenheit(&dashboard.files),
    }
  }

  fn open_tab(&mut self, tab: Tab) {
    self.tab = tab;
    self.table = TableState::new().with_selected(0);
  }

  /// Takes the answer of a finished city search or automatic detection.
  fn poll_search(&mut self) -> io::Result<()> {
    let Some(page) = &mut self.locations else {
      return Ok(());
    };
    let Some(Ok(answer)) = page.job.as_ref().map(mpsc::Receiver::try_recv) else {
      return Ok(());
    };
    page.job = None;
    match answer {
      SearchJob::Cities(Ok(cities)) => {
        page.notice = if cities.is_empty() {
          Notice::NoResults
        } else {
          Notice::None
        };
        page.results = cities;
        page.selected = 0;
      }
      SearchJob::Detect(Ok(name)) => {
        self.dashboard.files.save("", None)?;
        notify(self.dashboard.lang, "", Some(&name));
        self.dashboard.refresh(true);
        self.locations = None;
      }
      SearchJob::Cities(Err(_)) | SearchJob::Detect(Err(_)) => {
        page.notice = Notice::RequestFailed;
      }
    }
    Ok(())
  }

  /// Handles a key. Returns true when the application has to close.
  fn press(&mut self, code: KeyCode) -> io::Result<bool> {
    if self.locations.is_some() {
      self.press_in_locations(code)?;
      return Ok(false);
    }
    match code {
      KeyCode::Esc => return Ok(true),
      KeyCode::Tab | KeyCode::Right => self.open_tab(self.tab.next()),
      KeyCode::BackTab | KeyCode::Left => self.open_tab(self.tab.previous()),
      KeyCode::Up => self.table.select_previous(),
      KeyCode::Down => self.table.select_next(),
      KeyCode::Char('r' | 'R') => self.dashboard.refresh(true),
      KeyCode::Char('l' | 'L') => {
        self.locations = Some(Locations {
          results: self.dashboard.files.recent()?,
          ..Locations::default()
        });
      }
      _ => {}
    }
    Ok(false)
  }

  fn press_in_locations(&mut self, code: KeyCode) -> io::Result<()> {
    let files = &self.dashboard.files;
    let Some(page) = &mut self.locations else {
      return Ok(());
    };
    if page.is_confirming_clear {
      match code {
        KeyCode::Enter => {
          write_atomic(&files.recent, b"[]")?;
          page.results.clear();
          page.selected = 0;
          page.is_confirming_clear = false;
        }
        KeyCode::Esc => page.is_confirming_clear = false,
        _ => {}
      }
      return Ok(());
    }
    match code {
      KeyCode::Esc if page.is_typing => {
        page.is_typing = false;
        page.job = None;
      }
      KeyCode::Esc => self.locations = None,
      KeyCode::Up => page.selected = page.selected.saturating_sub(1),
      KeyCode::Down => page.selected = (page.selected + 1).min(page.results.len()),
      _ if page.is_typing => type_query(page, code, &self.dashboard.locale),
      KeyCode::Char('/') => {
        page.is_typing = true;
        page.selected = 0;
      }
      KeyCode::Char('a' | 'A') => page.start(|| SearchJob::Detect(detect())),
      KeyCode::Delete => page.is_confirming_clear = true,
      KeyCode::Char('u' | 'U') => {
        let unit = if fahrenheit(files) {
          "celsius"
        } else {
          "fahrenheit"
        };
        write_atomic(&files.temperature_unit, unit.as_bytes())?;
        page.notice = Notice::UnitChanged;
      }
      KeyCode::Enter if page.job.is_none() => {
        let Some(place) = page.selected_place().cloned() else {
          page.is_typing = true;
          return Ok(());
        };
        files.save(&place.location, Some(&place.name))?;
        files.remember(place)?;
        self.dashboard.refresh(false);
        self.locations = None;
      }
      _ => {}
    }
    Ok(())
  }
}

fn type_query(page: &mut Locations, code: KeyCode, locale: &str) {
  match code {
    KeyCode::Char(character) if page.query.chars().count() < MAX_QUERY => {
      page.query.push(character);
    }
    KeyCode::Backspace => {
      page.query.pop();
    }
    KeyCode::Enter if !page.query.trim().is_empty() => {
      let query = page.query.trim().to_owned();
      let language = locale.split(['-', '_']).next().unwrap_or("en").to_owned();
      page.start(move || SearchJob::Cities(search(&query, &language)));
      page.is_typing = false;
    }
    _ => {}
  }
}

pub(in crate::weather) fn open(files: Files, locale: &str, lang: Lang) -> io::Result<()> {
  let mut app = App::new(Dashboard::new(files, locale, lang));
  let labels = view::Labels::new(locale);
  let mut theme = argvus_theme::LiveTheme::default();
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    theme.refresh();
    app.dashboard.poll();
    app.poll_search()?;
    let reading = app.reading();
    announcements::begin();
    terminal
      .terminal_mut()
      .draw(|frame| view::draw(frame, &theme, &mut app, &reading, labels))?;
    announcements::finish();
    if !event::poll(Duration::from_millis(200))? {
      continue;
    }
    if let Event::Key(key) = event::read()?
      && key.kind != KeyEventKind::Release
      && app.press(key.code)?
    {
      return Ok(());
    }
  }
}

#[cfg(test)]
mod tests;
