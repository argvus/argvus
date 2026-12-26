//! The history of captures: one list and one set of actions, shown by a GTK
//! window or in the terminal.

mod gtk_view;
mod tui;

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use argvus_capture_core::history::{self, Entry};
use argvus_capture_core::output::Kind;
use argvus_capture_core::settings::Settings;
use argvus_capture_core::{CaptureError, Result, desktop};
use argvus_config_core::ConfigStore;
use argvus_single_instance::Target;

use crate::actions;
use crate::cli::Interface;
use crate::text::tr;

const TUI_CLASS: &str = "argvus-capture-tui";
const GTK_NAMESPACE: &str = "argvus-capture-history";

const SEARCH_KEY: &str = "/";
/// Starts a new capture.
const NEW_KEY: &str = "N";

/// How long a new capture waits for the history to leave the screen.
const CLOSE_LIMIT: Duration = Duration::from_secs(2);
const CLOSE_POLL: Duration = Duration::from_millis(30);
/// The closing animation still shows a window that Hyprland no longer lists.
const CLOSE_ANIMATION: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operation {
  Open,
  Folder,
  Copy,
  Annotate,
  Pin,
  Trash,
}

/// The key, the operation, its label and whether it is only for images.
const OPERATIONS: [(&str, Operation, &str, bool); 6] = [
  ("Enter", Operation::Open, "notice.open", false),
  ("F", Operation::Folder, "notice.open_folder", false),
  ("C", Operation::Copy, "action.copy", true),
  ("E", Operation::Annotate, "action.annotate", true),
  ("P", Operation::Pin, "action.pin", true),
  ("Del", Operation::Trash, "history.trash", false),
];

/// The operation of a letter key. `Enter` and `Delete` are not characters.
fn operation_for(character: char) -> Option<Operation> {
  let mut buffer = [0; 4];
  let typed = character.to_ascii_uppercase().encode_utf8(&mut buffer);
  OPERATIONS
    .iter()
    .find(|(key, ..)| *key == typed)
    .map(|(_, operation, ..)| *operation)
}

/// Which files the list shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Filter {
  #[default]
  All,
  Images,
  Videos,
}

/// The key, the filter and its label.
const FILTERS: [(&str, Filter, &str); 3] = [
  ("1", Filter::All, "history.filter_all"),
  ("2", Filter::Images, "history.filter_images"),
  ("3", Filter::Videos, "history.filter_videos"),
];

impl Filter {
  fn from_key(character: char) -> Option<Self> {
    let mut buffer = [0; 4];
    let typed = &*character.encode_utf8(&mut buffer);
    FILTERS
      .iter()
      .find(|(key, ..)| *key == typed)
      .map(|(_, filter, _)| *filter)
  }

  fn includes(self, entry: &Entry) -> bool {
    match self {
      Self::All => true,
      Self::Images => entry.kind == Kind::Image,
      Self::Videos => entry.kind == Kind::Video,
    }
  }
}

/// What the interface does after an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum After {
  Stay,
  /// An application opens the file. An interface that would cover it closes.
  Opened,
  Close,
}

/// The key hints while an entry of `kind`, or none, is selected.
fn hints(kind: Option<Kind>) -> Vec<(&'static str, &'static str)> {
  let mut hints = vec![("↑ ↓", "")];
  if let Some(kind) = kind {
    hints.extend(
      OPERATIONS
        .iter()
        .filter(|(_, _, _, images_only)| !images_only || kind == Kind::Image)
        .map(|(key, _, label, _)| (*key, tr(label))),
    );
  }
  hints.push((SEARCH_KEY, tr("history.search")));
  hints.push((NEW_KEY, tr("history.new")));
  hints.push(("Esc", tr("back")));
  hints
}

/// Opens a file or a folder in its default application.
type Opener = fn(&Path) -> Result<()>;

/// The entries and the selection, which stays on the same file after a change.
struct History {
  settings: Settings,
  opener: Opener,
  /// Every capture, also the ones hidden by the filter and the search.
  all: Vec<Entry>,
  /// The entries shown.
  entries: Vec<Entry>,
  selected: usize,
  filter: Filter,
  query: String,
  /// The result of the last operation.
  status: String,
}

impl History {
  fn load(opener: Opener) -> Result<Self> {
    let settings = Settings::load();
    let all = history::list(&settings)?;
    Ok(Self::new(settings, all, opener))
  }

  fn new(settings: Settings, all: Vec<Entry>, opener: Opener) -> Self {
    Self {
      settings,
      opener,
      entries: all.clone(),
      all,
      selected: 0,
      filter: Filter::default(),
      query: String::new(),
      status: String::new(),
    }
  }

  fn set_filter(&mut self, filter: Filter) {
    self.filter = filter;
    self.status.clear();
    self.refresh();
  }

  fn set_query(&mut self, query: &str) {
    query.clone_into(&mut self.query);
    self.status.clear();
    self.refresh();
  }

  /// Shows the entries of the filter whose name or date has every word of the
  /// search.
  fn refresh(&mut self) {
    let selected = self.current().map(|entry| entry.path.clone());
    let query = self.query.to_lowercase();
    let is_shown = |entry: &&Entry| {
      let date = entry.date();
      // Without the time, whose digits would match nearly every number.
      let day = date.split(' ').next().unwrap_or_default();
      let text = format!("{} {day}", entry.name()).to_lowercase();
      self.filter.includes(entry) && query.split_whitespace().all(|word| text.contains(word))
    };
    self.entries = self.all.iter().filter(is_shown).cloned().collect();
    self.selected = selected
      .and_then(|path| self.entries.iter().position(|entry| entry.path == path))
      .unwrap_or_else(|| self.selected.min(self.entries.len().saturating_sub(1)));
  }

  /// Why the list is empty.
  fn empty_message(&self) -> &'static str {
    if self.all.is_empty() {
      tr("history.empty")
    } else {
      tr("history.no_match")
    }
  }

  fn current(&self) -> Option<&Entry> {
    self.entries.get(self.selected)
  }

  fn select(&mut self, step: isize) {
    let last = self.entries.len().saturating_sub(1);
    self.selected = self.selected.saturating_add_signed(step).min(last);
    self.status.clear();
  }

  /// Runs an operation other than [`Operation::Trash`], which needs a
  /// confirmation first.
  fn run(&mut self, operation: Operation) -> After {
    let Some(entry) = self.current().cloned() else {
      return After::Stay;
    };
    let is_image = entry.kind == Kind::Image;
    let (result, after) = match operation {
      Operation::Open => ((self.opener)(&entry.path), After::Opened),
      Operation::Folder => (
        (self.opener)(entry.path.parent().unwrap_or(&entry.path)),
        After::Opened,
      ),
      Operation::Copy if is_image => (copy_image(&entry), After::Stay),
      Operation::Annotate if is_image => (actions::annotate(&entry.path), After::Close),
      Operation::Pin if is_image => (actions::pin(&entry.path), After::Close),
      Operation::Copy | Operation::Annotate | Operation::Pin => {
        self.status = tr("history.images_only").to_owned();
        return After::Stay;
      }
      Operation::Trash => return After::Stay,
    };
    match result {
      Ok(()) => {
        self.status = if operation == Operation::Copy {
          tr("notice.image_copied").to_owned()
        } else {
          String::new()
        };
        after
      }
      Err(error) => {
        self.status = error.to_string();
        After::Stay
      }
    }
  }

  /// Starts a new capture, which waits until the history is gone.
  fn start_capture(&mut self) -> After {
    match actions::capture_after_history() {
      Ok(()) => After::Close,
      Err(error) => {
        self.status = error.to_string();
        After::Stay
      }
    }
  }

  /// Moves the selected file to the trash.
  fn trash(&mut self) {
    let Some(path) = self.current().map(|entry| entry.path.clone()) else {
      return;
    };
    self.status = match desktop::move_to_trash(&path) {
      Ok(()) => {
        self.all.retain(|entry| entry.path != path);
        self.refresh();
        tr("history.trashed").to_owned()
      }
      Err(error) => error.to_string(),
    };
  }

  /// Reads the folders again and keeps the selected file.
  fn reload(&mut self) {
    if let Ok(entries) = history::list(&self.settings) {
      self.all = entries;
      self.refresh();
    }
  }
}

/// Waits until neither interface of the history is on the screen, so that a
/// capture does not show it.
pub fn wait_until_closed() {
  let started = Instant::now();
  let is_open = || {
    [Target::Class(TUI_CLASS), Target::Namespace(GTK_NAMESPACE)]
      .into_iter()
      .any(|target| argvus_single_instance::find_address(target).is_some())
  };
  while is_open() && started.elapsed() < CLOSE_LIMIT {
    thread::sleep(CLOSE_POLL);
  }
  thread::sleep(CLOSE_ANIMATION);
}

fn copy_image(entry: &Entry) -> Result<()> {
  let bytes = std::fs::read(&entry.path)?;
  if entry
    .path
    .extension()
    .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
  {
    return desktop::copy_png(&bytes);
  }
  let image = image::load_from_memory(&bytes).map_err(CaptureError::from)?;
  desktop::copy_png(&argvus_capture_core::shot::encode_png(&image.into_rgb8())?)
}

/// Opens the history in the interface asked for, or in the preferred one.
pub fn open(interface: Option<Interface>) -> Result<()> {
  match interface.unwrap_or_else(preferred_interface) {
    Interface::Graphical => gtk_view::run(),
    Interface::Terminal if argvus_tui_terminal::in_application_window(TUI_CLASS) => {
      tui::run().map_err(CaptureError::from)
    }
    Interface::Terminal => {
      let arguments = ["history", "--tui"].map(str::to_owned);
      let code = argvus_tui_terminal::open_application_window_with_args(
        TUI_CLASS,
        tr("history.title"),
        arguments,
      );
      if code == std::process::ExitCode::SUCCESS {
        Ok(())
      } else {
        Err(CaptureError::Invalid(tr("error.terminal").to_owned()))
      }
    }
  }
}

/// The choice in Application Interfaces. The terminal is the default.
fn preferred_interface() -> Interface {
  let is_graphical = ConfigStore::from_environment()
    .and_then(|store| store.load_effective())
    .is_ok_and(|document| {
      document
        .get("/appearance/application_interfaces/capture")
        .is_some_and(|interface| interface == "gui")
    });
  if is_graphical {
    Interface::Graphical
  } else {
    Interface::Terminal
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::time::SystemTime;

  fn entry(name: &str, kind: Kind) -> Entry {
    Entry {
      path: format!("/nonexistent/{name}").into(),
      kind,
      modified: SystemTime::UNIX_EPOCH,
      size: 1,
    }
  }

  fn history(entries: Vec<Entry>) -> History {
    History::new(Settings::default(), entries, |_| Ok(()))
  }

  fn names(history: &History) -> Vec<String> {
    history.entries.iter().map(Entry::name).collect()
  }

  #[test]
  fn the_filter_and_the_search_work_together_and_keep_the_selected_file() {
    let mut history = history(vec![
      entry("Shot Beach.png", Kind::Image),
      entry("Clip Beach.mkv", Kind::Video),
      entry("Shot City.png", Kind::Image),
    ]);
    history.select(2);
    history.set_filter(Filter::Images);
    assert_eq!(names(&history), ["Shot Beach.png", "Shot City.png"]);
    assert_eq!(history.current().unwrap().name(), "Shot City.png");
    history.set_query("beach SHOT");
    assert_eq!(names(&history), ["Shot Beach.png"]);
    assert_eq!(history.selected, 0);
    history.set_filter(Filter::Videos);
    assert!(history.current().is_none());
    assert_eq!(history.empty_message(), tr("history.no_match"));
    history.set_query("");
    assert_eq!(names(&history), ["Clip Beach.mkv"]);
    // The date is searched too.
    let date = history.entries[0].date();
    let (day, time) = date.split_once(' ').unwrap();
    history.set_query(day);
    assert_eq!(history.entries.len(), 1);
    history.set_query(time);
    assert!(history.entries.is_empty());
  }

  #[test]
  fn opening_a_file_or_its_folder_uses_the_opener() {
    let mut history = history(vec![entry("a.mkv", Kind::Video)]);
    assert_eq!(history.run(Operation::Open), After::Opened);
    history.opener = |path| Err(CaptureError::Invalid(path.display().to_string()));
    assert_eq!(history.run(Operation::Folder), After::Stay);
    assert_eq!(history.status, "/nonexistent");
  }

  #[test]
  fn every_key_has_one_meaning() {
    let mut keys: Vec<&str> = OPERATIONS.iter().map(|(key, ..)| *key).collect();
    keys.extend(FILTERS.iter().map(|(key, ..)| *key));
    keys.extend([SEARCH_KEY, NEW_KEY]);
    let count = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), count);
    assert_eq!(Filter::from_key('2'), Some(Filter::Images));
    assert_eq!(Filter::from_key('4'), None);
  }

  #[test]
  fn letters_and_hints_come_from_the_same_table() {
    assert_eq!(operation_for('c'), Some(Operation::Copy));
    assert_eq!(operation_for('F'), Some(Operation::Folder));
    assert_eq!(operation_for('x'), None);
    let keys = |kind| {
      hints(Some(kind))
        .iter()
        .map(|(key, _)| *key)
        .collect::<Vec<_>>()
    };
    assert_eq!(
      keys(Kind::Image),
      ["↑ ↓", "Enter", "F", "C", "E", "P", "Del", "/", "N", "Esc"]
    );
    assert_eq!(
      keys(Kind::Video),
      ["↑ ↓", "Enter", "F", "Del", "/", "N", "Esc"]
    );
  }

  #[test]
  fn the_selection_stays_inside_the_list() {
    let mut history = history(vec![entry("a", Kind::Image), entry("b", Kind::Video)]);
    history.select(-1);
    assert_eq!(history.selected, 0);
    history.select(10);
    assert_eq!(history.current().unwrap().name(), "b");
  }

  #[test]
  fn image_operations_do_nothing_to_a_video_or_an_empty_list() {
    let mut videos = history(vec![entry("a", Kind::Video)]);
    assert_eq!(videos.run(Operation::Annotate), After::Stay);
    assert_eq!(videos.status, tr("history.images_only"));
    let mut empty = history(vec![]);
    assert_eq!(empty.run(Operation::Open), After::Stay);
    empty.trash();
    assert!(empty.status.is_empty());
  }

  #[test]
  fn a_failed_operation_is_reported_and_keeps_the_entry() {
    let mut history = history(vec![entry("missing.png", Kind::Image)]);
    assert_eq!(history.run(Operation::Copy), After::Stay);
    assert!(!history.status.is_empty());
    history.trash();
    assert_eq!(history.entries.len(), 1);
  }
}
