//! Terminal gallery: state, actions and event loop.
mod thumbnails;
mod view;

use crate::backend::{self, Failure, Library, same_file};
use argvus_i18n::{Lang, TextDirection, tr};
use argvus_theme_selector::model;
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{
  self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
  MouseEventKind,
};
use ratatui::layout::Position;
use std::{
  io,
  path::{Path, PathBuf},
  thread,
  time::Duration,
};
use thumbnails::Thumbnails;
use view::{Labels, Regions, Target};

/// What a card does when it is activated.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
  ChooseFile,
  Apply(PathBuf),
  /// Shows the wallpapers of a theme that has more than one.
  OpenCollection {
    /// The wallpaper that belongs to the theme itself.
    default: Option<PathBuf>,
    paths: Vec<PathBuf>,
  },
}

#[derive(Debug, Clone)]
struct Card {
  label: String,
  active: bool,
  image: Option<PathBuf>,
  action: Action,
}

/// One grid of cards with its own search and selection.
struct Page {
  /// Theme whose wallpapers are shown, or `None` for the grid of themes.
  theme: Option<String>,
  cards: Vec<Card>,
  query: String,
  /// Cards that match the query, as indices of `cards`.
  results: Vec<usize>,
  /// Position of the selection in `results`.
  index: usize,
  /// First row of cards on the screen.
  scroll: usize,
}

impl Page {
  /// Starts on the active card, if any.
  fn new(theme: Option<String>, cards: Vec<Card>) -> Self {
    Self {
      theme,
      results: (0..cards.len()).collect(),
      index: cards.iter().position(|card| card.active).unwrap_or(0),
      cards,
      query: String::new(),
      scroll: 0,
    }
  }

  fn selected(&self) -> Option<&Card> {
    self.cards.get(*self.results.get(self.index)?)
  }

  /// True when no wallpaper is listed. The file card is not one.
  fn is_empty(&self) -> bool {
    !self
      .results
      .iter()
      .any(|&index| self.cards[index].action != Action::ChooseFile)
  }

  /// Changes the query, keeping the selected card when it still matches. The
  /// file card is always listed, but a match is selected before it.
  fn search(&mut self, edit: impl FnOnce(&mut String)) {
    let selected = self.results.get(self.index).copied();
    edit(&mut self.query);
    let query = self.query.trim().to_lowercase();
    let matches = |card: &Card| card.label.to_lowercase().contains(&query);
    self.results = (0..self.cards.len())
      .filter(|&index| {
        let card = &self.cards[index];
        card.action == Action::ChooseFile || matches(card)
      })
      .collect();
    let position = |wanted: &dyn Fn(usize) -> bool| self.results.iter().position(|&id| wanted(id));
    self.index = position(&|id| Some(id) == selected && matches(&self.cards[id]))
      .or_else(|| position(&|id| self.cards[id].action != Action::ChooseFile))
      .unwrap_or(0);
    self.scroll = 0;
  }

  fn select(&mut self, index: usize) {
    self.index = index.min(self.results.len().saturating_sub(1));
  }

  fn move_by(&mut self, step: isize) {
    self.select(self.index.saturating_add_signed(step));
  }

  /// Moves `rows` rows, staying in the column. Moving down into a shorter last
  /// row selects its last card. Returns false when there is no such row.
  fn move_rows(&mut self, rows: isize, columns: usize) -> bool {
    let last_row = self.results.len().saturating_sub(1) / columns;
    let row = self.index / columns;
    let target = row.saturating_add_signed(rows).min(last_row);
    if target == row {
      return false;
    }
    self.select(target * columns + self.index % columns);
    true
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
  Search,
  Grid,
}

/// What the event loop does after an input.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
  Stay,
  Close,
  /// Applies this wallpaper, or asks for a file first.
  Apply(Option<PathBuf>),
}

struct State {
  themes: Page,
  collection: Option<Page>,
  focus: Focus,
  /// Catalog key of the error shown, or an empty string.
  status: &'static str,
  /// A wallpaper is being chosen or applied: other input waits.
  busy: bool,
  right_to_left: bool,
  /// Label of the wallpaper that belongs to the theme itself.
  default_label: &'static str,
  active_wallpaper: Option<PathBuf>,
}

impl State {
  fn new(library: &Library, lang: Lang) -> Self {
    let active_wallpaper = library.active_wallpaper().map(Path::to_owned);
    let locale = lang.locale();
    let mut cards = vec![Card {
      label: tr(lang, "wallpapers.choose_file").into(),
      active: false,
      image: None,
      action: Action::ChooseFile,
    }];
    cards.extend(library.catalog.themes.iter().filter_map(|theme| {
      let mut wallpapers = theme.wallpaper_collection();
      let image = wallpapers.first()?.clone();
      let active = active_wallpaper
        .as_ref()
        .is_some_and(|active| wallpapers.iter().any(|path| same_file(path, active)));
      Some(Card {
        label: model::name(theme, &locale).into(),
        active,
        image: Some(image),
        action: if wallpapers.len() == 1 {
          Action::Apply(wallpapers.remove(0))
        } else {
          Action::OpenCollection {
            default: theme.wallpaper.clone(),
            paths: wallpapers,
          }
        },
      })
    }));
    let mut themes = Page::new(None, cards);
    if themes.index == 0 {
      // A custom wallpaper belongs to no theme: start on the first theme.
      themes.select(1);
    }
    Self {
      themes,
      collection: None,
      focus: Focus::Search,
      status: "",
      busy: false,
      right_to_left: lang.direction() == TextDirection::RightToLeft,
      default_label: tr(lang, "wallpapers.default"),
      active_wallpaper,
    }
  }

  fn page(&self) -> &Page {
    self.collection.as_ref().unwrap_or(&self.themes)
  }

  fn page_mut(&mut self) -> &mut Page {
    self.collection.as_mut().unwrap_or(&mut self.themes)
  }

  fn activate(&mut self) -> Outcome {
    let Some(card) = self.page().selected().cloned() else {
      return Outcome::Stay;
    };
    match card.action {
      Action::ChooseFile => Outcome::Apply(None),
      Action::Apply(path) => Outcome::Apply(Some(path)),
      Action::OpenCollection { default, paths } => {
        self.open_collection(card.label, default.as_deref(), paths);
        Outcome::Stay
      }
    }
  }

  fn open_collection(&mut self, theme: String, default: Option<&Path>, paths: Vec<PathBuf>) {
    let cards = paths.into_iter().map(|path| Card {
      label: if default == Some(path.as_path()) {
        self.default_label.into()
      } else {
        path
          .file_stem()
          .unwrap_or_default()
          .to_string_lossy()
          .into_owned()
      },
      active: self
        .active_wallpaper
        .as_ref()
        .is_some_and(|active| same_file(&path, active)),
      image: Some(path.clone()),
      action: Action::Apply(path),
    });
    self.collection = Some(Page::new(Some(theme), cards.collect()));
    self.focus = Focus::Grid;
  }

  /// Goes back one step: the search, then the collection, then the gallery.
  fn escape(&mut self) -> Outcome {
    if !self.page().query.is_empty() {
      self.page_mut().search(String::clear);
      self.focus = Focus::Grid;
    } else if self.collection.take().is_some() {
      self.focus = Focus::Grid;
    } else {
      return Outcome::Close;
    }
    Outcome::Stay
  }

  fn type_text(&mut self, text: &str) {
    self.focus = Focus::Search;
    let typed = text.chars().filter(|character| !character.is_control());
    self.page_mut().search(|query| query.extend(typed));
  }

  fn press(&mut self, key: KeyEvent, regions: &Regions) -> Outcome {
    self.status = "";
    let columns = regions.columns.max(1);
    let page_rows = isize::try_from(regions.rows.max(1)).unwrap_or(isize::MAX);
    let in_search = self.focus == Focus::Search;
    // The grid is mirrored in right-to-left languages.
    let right = if self.right_to_left { -1 } else { 1 };
    match (key.code, key.modifiers) {
      (KeyCode::Esc, _) => return self.escape(),
      (KeyCode::Enter, _) => return self.activate(),
      (KeyCode::Tab | KeyCode::BackTab, _) => {
        self.focus = if in_search {
          Focus::Grid
        } else {
          Focus::Search
        };
      }
      (KeyCode::Up, _) if in_search => {}
      (KeyCode::Down, _) if in_search => self.focus = Focus::Grid,
      (KeyCode::Up, _) => {
        if !self.page_mut().move_rows(-1, columns) {
          self.focus = Focus::Search;
        }
      }
      (KeyCode::Down, _) => {
        self.page_mut().move_rows(1, columns);
      }
      (KeyCode::Left, _) => self.move_in_grid(|page| page.move_by(-right)),
      (KeyCode::Right, _) => self.move_in_grid(|page| page.move_by(right)),
      (KeyCode::PageUp, _) => self.move_in_grid(|page| {
        page.move_rows(-page_rows, columns);
      }),
      (KeyCode::PageDown, _) => self.move_in_grid(|page| {
        page.move_rows(page_rows, columns);
      }),
      (KeyCode::Home, _) => self.move_in_grid(|page| page.select(0)),
      (KeyCode::End, _) => self.move_in_grid(|page| page.select(usize::MAX)),
      (KeyCode::Backspace, _) => {
        self.focus = Focus::Search;
        self.page_mut().search(|query| {
          query.pop();
        });
      }
      (KeyCode::Char('/'), KeyModifiers::NONE | KeyModifiers::SHIFT) if !in_search => {
        self.focus = Focus::Search;
      }
      (KeyCode::Char(character), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
        self.type_text(character.encode_utf8(&mut [0; 4]));
      }
      _ => {}
    }
    Outcome::Stay
  }

  fn move_in_grid(&mut self, movement: impl FnOnce(&mut Page)) {
    self.focus = Focus::Grid;
    movement(self.page_mut());
  }

  fn point(&mut self, mouse: MouseEvent, regions: &Regions) -> Outcome {
    let columns = regions.columns.max(1);
    match mouse.kind {
      MouseEventKind::ScrollUp => self.move_in_grid(|page| {
        page.move_rows(-1, columns);
      }),
      MouseEventKind::ScrollDown => self.move_in_grid(|page| {
        page.move_rows(1, columns);
      }),
      MouseEventKind::Down(MouseButton::Left) => {
        match regions.target(Position::new(mouse.column, mouse.row)) {
          Some(Target::Search) => self.focus = Focus::Search,
          Some(Target::Card(index)) => {
            self.status = "";
            self.move_in_grid(|page| page.select(index));
            return self.activate();
          }
          None => {}
        }
      }
      _ => {}
    }
    Outcome::Stay
  }
}

/// A running choice. True means that a wallpaper was applied, false that the
/// file chooser was cancelled.
type Job = thread::JoinHandle<Result<bool, Failure>>;

fn start(path: Option<PathBuf>) -> Job {
  thread::spawn(move || {
    let path = match path {
      Some(path) => Some(path),
      None => backend::choose_file()?,
    };
    let Some(path) = path else { return Ok(false) };
    backend::apply(&path)?;
    Ok(true)
  })
}

/// Ends a choice. Returns true when the gallery should close.
fn finish(state: &mut State, job: Job) -> bool {
  state.busy = false;
  match job.join() {
    Ok(Ok(applied)) => applied,
    Ok(Err(failure)) => {
      state.status = failure.message_key;
      false
    }
    Err(_) => {
      state.status = "wallpapers.apply_error";
      false
    }
  }
}

pub(crate) fn run() -> io::Result<()> {
  let locale = argvus_i18n::user_locale();
  let labels = Labels {
    appearance: Lang::for_domain(&locale, "appearance"),
    hints: Lang::for_domain(&locale, "clipboard"),
    settings: Lang::for_domain(&locale, "control-center"),
  };
  let mut state = State::new(&Library::load(&locale), labels.appearance);
  let mut theme = argvus_theme::LiveTheme::default();
  let mut regions = Regions::default();
  let mut job: Option<Job> = None;
  let mut dirty = true;
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  // Asks the terminal about images before any key is read.
  thumbnails::cell_size();
  let mut thumbnails = Thumbnails::new();
  loop {
    dirty |= theme.refresh();
    dirty |= thumbnails.receive();
    if let Some(finished) = job.take_if(|job| job.is_finished()) {
      if finish(&mut state, finished) {
        return Ok(());
      }
      dirty = true;
    }
    if dirty {
      terminal.terminal_mut().draw(|frame| {
        regions = view::draw(frame, &theme, &state, &mut thumbnails, labels);
      })?;
      state.page_mut().scroll = regions.scroll;
      dirty = false;
    }
    if !event::poll(Duration::from_millis(50))? {
      continue;
    }
    let input = event::read()?;
    if matches!(input, Event::Resize(_, _)) {
      thumbnails.invalidate();
      dirty = true;
    }
    if state.busy {
      continue;
    }
    let outcome = match input {
      Event::Key(key) if key.kind != KeyEventKind::Release => state.press(key, &regions),
      Event::Mouse(mouse) if !matches!(mouse.kind, MouseEventKind::Moved) => {
        state.point(mouse, &regions)
      }
      Event::Paste(text) => {
        state.type_text(&text);
        Outcome::Stay
      }
      _ => continue,
    };
    dirty = true;
    match outcome {
      Outcome::Stay => {}
      Outcome::Close => return Ok(()),
      Outcome::Apply(path) => {
        state.busy = true;
        job = Some(start(path));
      }
    }
  }
}

#[cfg(test)]
mod tests;
