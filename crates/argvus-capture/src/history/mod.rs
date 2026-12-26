//! The history of captures: one list and one set of actions, shown by a GTK
//! window or in the terminal.

mod gtk_view;
mod tui;

use argvus_capture_core::history::{self, Entry};
use argvus_capture_core::output::Kind;
use argvus_capture_core::settings::Settings;
use argvus_capture_core::{CaptureError, Result, desktop};
use argvus_config_core::ConfigStore;

use crate::actions;
use crate::cli::Interface;
use crate::text::tr;

const TUI_CLASS: &str = "argvus-capture-tui";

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

/// The key hints for the selected entry.
fn hints(entry: Option<&Entry>) -> Vec<(&'static str, &'static str)> {
  let mut hints = vec![("↑ ↓", "")];
  if let Some(entry) = entry {
    hints.extend(
      OPERATIONS
        .iter()
        .filter(|(_, _, _, images_only)| !images_only || entry.kind == Kind::Image)
        .map(|(key, _, label, _)| (*key, tr(label))),
    );
  }
  hints.push(("Esc", tr("back")));
  hints
}

/// The entries and the selection, which stays on the same file after a change.
struct History {
  settings: Settings,
  entries: Vec<Entry>,
  selected: usize,
  /// The result of the last operation.
  status: String,
}

impl History {
  fn load() -> Result<Self> {
    let settings = Settings::load();
    let entries = history::list(&settings)?;
    Ok(Self {
      settings,
      entries,
      selected: 0,
      status: String::new(),
    })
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
  /// confirmation first. Returns whether the window should close.
  fn run(&mut self, operation: Operation) -> bool {
    let Some(entry) = self.current().cloned() else {
      return false;
    };
    let is_image = entry.kind == Kind::Image;
    let (result, closes) = match operation {
      Operation::Open => (desktop::open(&entry.path), true),
      Operation::Folder => (
        desktop::open(entry.path.parent().unwrap_or(&entry.path)),
        true,
      ),
      Operation::Copy if is_image => (copy_image(&entry), false),
      Operation::Annotate if is_image => (actions::annotate(&entry.path), true),
      Operation::Pin if is_image => (actions::pin(&entry.path), true),
      Operation::Copy | Operation::Annotate | Operation::Pin => {
        self.status = tr("history.images_only").to_owned();
        return false;
      }
      Operation::Trash => return false,
    };
    match result {
      Ok(()) => {
        self.status = if operation == Operation::Copy {
          tr("notice.image_copied").to_owned()
        } else {
          String::new()
        };
        closes
      }
      Err(error) => {
        self.status = error.to_string();
        false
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
        self.entries.remove(self.selected);
        self.selected = self.selected.min(self.entries.len().saturating_sub(1));
        tr("history.trashed").to_owned()
      }
      Err(error) => error.to_string(),
    };
  }

  /// Reads the folders again and keeps the selected file.
  fn reload(&mut self) {
    let selected = self.current().map(|entry| entry.path.clone());
    if let Ok(entries) = history::list(&self.settings) {
      self.entries = entries;
      self.selected = selected
        .and_then(|path| self.entries.iter().position(|entry| entry.path == path))
        .unwrap_or_else(|| self.selected.min(self.entries.len().saturating_sub(1)));
    }
  }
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
    History {
      settings: Settings::default(),
      entries,
      selected: 0,
      status: String::new(),
    }
  }

  #[test]
  fn letters_and_hints_come_from_the_same_table() {
    assert_eq!(operation_for('c'), Some(Operation::Copy));
    assert_eq!(operation_for('F'), Some(Operation::Folder));
    assert_eq!(operation_for('x'), None);
    let keys = |kind| {
      hints(Some(&entry("a", kind)))
        .iter()
        .map(|(key, _)| *key)
        .collect::<Vec<_>>()
    };
    assert_eq!(
      keys(Kind::Image),
      ["↑ ↓", "Enter", "F", "C", "E", "P", "Del", "Esc"]
    );
    assert_eq!(keys(Kind::Video), ["↑ ↓", "Enter", "F", "Del", "Esc"]);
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
    assert!(!videos.run(Operation::Annotate));
    assert_eq!(videos.status, tr("history.images_only"));
    let mut empty = history(vec![]);
    assert!(!empty.run(Operation::Open));
    empty.trash();
    assert!(empty.status.is_empty());
  }

  #[test]
  fn a_failed_operation_is_reported_and_keeps_the_entry() {
    let mut history = history(vec![entry("missing.png", Kind::Image)]);
    assert!(!history.run(Operation::Copy));
    assert!(!history.status.is_empty());
    history.trash();
    assert_eq!(history.entries.len(), 1);
  }
}
