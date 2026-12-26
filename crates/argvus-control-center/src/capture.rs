//! Preferences of ARGVUS Capture. Each change is saved at once, and the next
//! capture uses it.

use std::path::Path;

use argvus_capture_core::output::{self, Kind};
use argvus_capture_core::settings::{
  DELAYS, FRAME_RATES, Microphone, POINTER, RegionAction, Settings, VideoFormat,
};
use argvus_config_core::ConfigStore;
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  components::{StatusKind, StatusMessage},
  icons,
  menu::{MenuState, MenuStyle, Row, draw_menu},
  screen::Screen,
  text_editor::{EditorOutcome, TextEditor},
};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{Frame, layout::Rect};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
  RegionAction,
  Pointer,
  Delay,
  ImageDirectory,
  FrameRate,
  Format,
  SystemAudio,
  Microphone,
  VideoDirectory,
  Ocr,
}

/// What an item changes, and how.
enum Control {
  Toggle(bool),
  /// The offered values, with their labels, and the current one.
  Choice(Vec<(Value, String)>, Value),
  Directory,
  /// Opens the OCR page.
  Link,
}

impl Item {
  /// The items of the page, in order. The first group is about images.
  const ALL: [Self; 10] = [
    Self::RegionAction,
    Self::Pointer,
    Self::Delay,
    Self::ImageDirectory,
    Self::FrameRate,
    Self::Format,
    Self::SystemAudio,
    Self::Microphone,
    Self::VideoDirectory,
    Self::Ocr,
  ];

  /// The preference below [`POINTER`].
  const fn key(self) -> &'static str {
    match self {
      Self::RegionAction => "region_action",
      Self::Pointer => "show_cursor",
      Self::Delay => "delay",
      Self::ImageDirectory => "image_directory",
      Self::FrameRate => "video_fps",
      Self::Format => "video_format",
      Self::SystemAudio => "system_audio",
      Self::Microphone => "microphone",
      Self::VideoDirectory => "video_directory",
      Self::Ocr => "",
    }
  }

  const fn label(self) -> &'static str {
    match self {
      Self::RegionAction => "control_center.capture_region_action",
      Self::Pointer => "control_center.capture_pointer",
      Self::Delay => "control_center.capture_delay",
      Self::ImageDirectory => "control_center.capture_image_directory",
      Self::FrameRate => "control_center.capture_frame_rate",
      Self::Format => "control_center.capture_format",
      Self::SystemAudio => "control_center.capture_system_audio",
      Self::Microphone => "control_center.capture_microphone",
      Self::VideoDirectory => "control_center.capture_video_directory",
      Self::Ocr => "control_center.ocr",
    }
  }

  const fn icon(self) -> &'static str {
    match self {
      Self::RegionAction => icons::EDIT,
      Self::Pointer => icons::POINTER,
      Self::Delay => icons::TIMER,
      Self::ImageDirectory | Self::VideoDirectory => icons::FOLDER,
      Self::FrameRate => icons::ANIMATION,
      Self::Format => icons::VIDEO,
      Self::SystemAudio => icons::SPEAKER,
      Self::Microphone => icons::MICROPHONE,
      Self::Ocr => icons::TEXT_EDITOR,
    }
  }

  fn control(self, settings: &Settings, lang: Lang) -> Control {
    match self {
      Self::Pointer => Control::Toggle(settings.show_cursor),
      Self::SystemAudio => Control::Toggle(settings.system_audio),
      Self::ImageDirectory | Self::VideoDirectory => Control::Directory,
      Self::Ocr => Control::Link,
      Self::RegionAction => Control::Choice(
        RegionAction::ALL
          .iter()
          .map(|action| {
            let label = match action {
              RegionAction::Annotate => "control_center.capture_annotate",
              RegionAction::Save => "control_center.capture_save",
              RegionAction::Copy => "control_center.capture_copy",
              RegionAction::Ask => "control_center.capture_ask",
            };
            (json!(action.as_str()), tr(lang, label).to_owned())
          })
          .collect(),
        json!(settings.region_action.as_str()),
      ),
      Self::Delay => Control::Choice(
        DELAYS
          .iter()
          .map(|&seconds| {
            let label = if seconds == 0 {
              tr(lang, "control_center.capture_no_delay").to_owned()
            } else {
              format!("{seconds} s")
            };
            (json!(seconds), label)
          })
          .collect(),
        json!(settings.delay),
      ),
      Self::FrameRate => Control::Choice(
        FRAME_RATES
          .iter()
          .map(|&rate| (json!(rate), format!("{rate} FPS")))
          .collect(),
        json!(settings.video_fps),
      ),
      Self::Format => Control::Choice(
        VideoFormat::ALL
          .iter()
          .map(|format| (json!(format.as_str()), format.as_str().to_uppercase()))
          .collect(),
        json!(settings.video_format.as_str()),
      ),
      Self::Microphone => Control::Choice(
        Microphone::ALL
          .iter()
          .map(|microphone| {
            let label = match microphone {
              Microphone::Auto => "control_center.capture_microphone_auto",
              Microphone::On => "control_center.capture_microphone_on",
              Microphone::Off => "control_center.capture_microphone_off",
            };
            (json!(microphone.as_str()), tr(lang, label).to_owned())
          })
          .collect(),
        json!(settings.microphone.as_str()),
      ),
    }
  }
}

/// What the application does after a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
  Stay,
  Back,
  OpenOcr,
}

#[derive(Default)]
pub(crate) struct CapturePage {
  settings: Settings,
  selected: usize,
  /// The item whose values are listed, and the selected value.
  choice: Option<(Item, usize)>,
  /// The folder being typed.
  editing: Option<(Item, TextEditor)>,
  status: Option<StatusMessage>,
  area: Rect,
  offset: usize,
}

impl CapturePage {
  /// Reads the preferences each time the page opens.
  pub(crate) fn open(&mut self) {
    *self = Self {
      settings: Settings::load(),
      ..Self::default()
    };
  }

  pub(crate) fn captures_text(&self) -> bool {
    self.editing.is_some()
  }

  fn items() -> Vec<Item> {
    let has_ocr = argvus_config_core::keybindings::assistive_tools_available();
    Item::ALL
      .into_iter()
      .filter(|item| *item != Item::Ocr || has_ocr)
      .collect()
  }

  pub(crate) fn handle(&mut self, key: KeyEvent, lang: Lang) -> Outcome {
    if let Some((item, editor)) = &mut self.editing {
      let item = *item;
      match editor.handle(key) {
        EditorOutcome::Saved(text) => self.save_directory(item, text.trim(), lang),
        EditorOutcome::Cancelled => self.editing = None,
        _ => {}
      }
      return Outcome::Stay;
    }
    let count = self.row_count(lang);
    let selected = match &mut self.choice {
      Some((_, selected)) => selected,
      None => &mut self.selected,
    };
    match key.code {
      KeyCode::Up | KeyCode::BackTab | KeyCode::Char('k') => *selected = selected.saturating_sub(1),
      KeyCode::Down | KeyCode::Tab | KeyCode::Char('j') => {
        *selected = (*selected + 1).min(count.saturating_sub(1));
      }
      KeyCode::Home => *selected = 0,
      KeyCode::End => *selected = count.saturating_sub(1),
      KeyCode::Enter | KeyCode::Right | KeyCode::Char(' ') => return self.activate(lang),
      KeyCode::Esc | KeyCode::Left if self.choice.is_some() => self.choice = None,
      KeyCode::Esc | KeyCode::Left => return Outcome::Back,
      _ => {}
    }
    Outcome::Stay
  }

  fn row_count(&self, lang: Lang) -> usize {
    match self.choice {
      Some((item, _)) => match item.control(&self.settings, lang) {
        Control::Choice(values, _) => values.len(),
        _ => 0,
      },
      None => Self::items().len(),
    }
  }

  fn activate(&mut self, lang: Lang) -> Outcome {
    self.status = None;
    if let Some((item, selected)) = self.choice {
      if let Control::Choice(values, _) = item.control(&self.settings, lang)
        && let Some((value, _)) = values.into_iter().nth(selected)
      {
        self.save(item, value, lang);
        self.choice = None;
      }
      return Outcome::Stay;
    }
    let Some(item) = Self::items().get(self.selected).copied() else {
      return Outcome::Stay;
    };
    match item.control(&self.settings, lang) {
      Control::Link => return Outcome::OpenOcr,
      Control::Toggle(enabled) => self.save(item, json!(!enabled), lang),
      Control::Choice(values, current) => {
        let selected = values
          .iter()
          .position(|(value, _)| *value == current)
          .unwrap_or_default();
        self.choice = Some((item, selected));
      }
      Control::Directory => {
        let folder = self.chosen_directory(item);
        let text = folder.map(|path| path.to_string_lossy().into_owned());
        let editor = TextEditor::single_line(tr(lang, item.label()), &text.unwrap_or_default());
        self.editing = Some((item, editor));
      }
    }
    Outcome::Stay
  }

  /// A left click selects a row and activates it.
  pub(crate) fn click(&mut self, column: u16, row: u16, lang: Lang) -> Outcome {
    if self.editing.is_some() || !self.area.contains((column, row).into()) {
      return Outcome::Stay;
    }
    let position = self.offset + usize::from(row - self.area.y);
    let rows = self.rows(lang);
    let Some(id) = rows.get(position).and_then(|row| row.id().copied()) else {
      return Outcome::Stay;
    };
    match &mut self.choice {
      Some((_, selected)) => *selected = id,
      None => self.selected = id,
    }
    self.activate(lang)
  }

  fn chosen_directory(&self, item: Item) -> Option<&Path> {
    match item {
      Item::VideoDirectory => self.settings.video_directory.as_deref(),
      _ => self.settings.image_directory.as_deref(),
    }
  }

  /// An empty text goes back to the default folder.
  fn save_directory(&mut self, item: Item, text: &str, lang: Lang) {
    if !(text.is_empty() || text.starts_with('/') || text.starts_with("~/")) {
      self.report(StatusKind::Error, "control_center.capture_invalid", lang);
      return;
    }
    self.editing = None;
    let value = if text.is_empty() {
      Value::Null
    } else {
      json!(text)
    };
    self.save(item, value, lang);
  }

  fn save(&mut self, item: Item, value: Value, lang: Lang) {
    let saved = ConfigStore::from_environment()
      .and_then(|store| store.update(&format!("{POINTER}/{}", item.key()), value));
    // Read back, so the page never shows a value that was not stored.
    self.settings = Settings::load();
    match saved {
      Ok(_) => self.report(StatusKind::Success, "control_center.setting_applied", lang),
      Err(error) => {
        argvus_control_center_core::diagnostics::error(&format!("capture settings: {error}"));
        self.report(StatusKind::Error, "control_center.capture_not_saved", lang);
      }
    }
  }

  fn report(&mut self, kind: StatusKind, key: &str, lang: Lang) {
    self.status = Some(StatusMessage {
      kind,
      text: tr(lang, key).to_owned(),
    });
  }

  pub(crate) fn breadcrumb(&self, lang: Lang) -> String {
    let page = format!(
      "{} > {}",
      tr(lang, "control_center.card_tools"),
      tr(lang, "control_center.capture")
    );
    match self.choice {
      Some((item, _)) => format!("{page} > {}", tr(lang, item.label())),
      None => page,
    }
  }

  /// The rows on screen. An id is a position in the list; titles have none.
  fn rows(&self, lang: Lang) -> Vec<Row<usize>> {
    if let Some((item, _)) = self.choice {
      let Control::Choice(values, current) = item.control(&self.settings, lang) else {
        return Vec::new();
      };
      return values
        .into_iter()
        .enumerate()
        .map(|(index, (value, label))| Row::choice(index, label, value == current))
        .collect();
    }
    let mut rows = Vec::new();
    for (index, item) in Self::items().into_iter().enumerate() {
      match item {
        Item::RegionAction => rows.push(Row::section(tr(lang, "control_center.capture_images"))),
        Item::FrameRate => rows.push(Row::section(tr(lang, "control_center.capture_videos"))),
        Item::Ocr => rows.push(Row::separator()),
        _ => {}
      }
      rows.push(self.row(index, item, lang));
    }
    rows
  }

  fn row(&self, index: usize, item: Item, lang: Lang) -> Row<usize> {
    let label = tr(lang, item.label());
    let row = match item.control(&self.settings, lang) {
      Control::Toggle(enabled) => Row::toggle(index, label, enabled),
      Control::Link => Row::submenu(index, label),
      Control::Choice(values, current) => {
        let current = values.into_iter().find(|(value, _)| *value == current);
        Row::submenu(index, label).detail(current.map(|(_, label)| label).unwrap_or_default())
      }
      Control::Directory => Row::value(index, label, self.directory_text(item), None),
    };
    row.icon(item.icon())
  }

  /// The folder in use, or the text being typed.
  fn directory_text(&self, item: Item) -> String {
    if let Some((edited, editor)) = &self.editing
      && *edited == item
    {
      return editor.inline_value();
    }
    let kind = if item == Item::VideoDirectory {
      Kind::Video
    } else {
      Kind::Image
    };
    output::directory(kind, &self.settings)
      .map(|path| argvus_control_center_core::sanitize::terminal_text(&path.to_string_lossy()))
      .unwrap_or_default()
  }

  pub(crate) fn draw_in(&mut self, frame: &mut Frame, lang: Lang, theme: &Theme, area: Rect) {
    let hints = if self.editing.is_some() {
      "control_center.capture_directory_hints"
    } else {
      "control_center.navigate_enter_open_esc_back_help"
    };
    let body = Screen::new(theme, lang, &self.breadcrumb(lang), tr(lang, hints))
      .status(self.status.as_ref())
      .draw(frame, area)
      .body;
    let rows = self.rows(lang);
    let selected = self.choice.map_or(self.selected, |(_, selected)| selected);
    let mut menu = MenuState::default();
    menu.select(&rows, &selected);
    let style = MenuStyle {
      icons: argvus_control_center_core::config::AppConfig::icons_enabled(),
    };
    draw_menu(frame, body, theme, &rows, &mut menu, style);
    self.area = body;
    self.offset = menu.offset();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn english() -> Lang {
    Lang::for_locale("en-US")
  }

  fn press(page: &mut CapturePage, code: KeyCode) -> Outcome {
    page.handle(KeyEvent::from(code), english())
  }

  #[test]
  fn a_choice_lists_its_values_and_escape_returns_one_level() {
    let mut page = CapturePage::default();
    assert_eq!(page.breadcrumb(english()), "Tools & Diagnostics > Capture");
    press(&mut page, KeyCode::Enter);
    assert_eq!(
      page.breadcrumb(english()),
      "Tools & Diagnostics > Capture > After selecting a region"
    );
    assert_eq!(page.rows(english()).len(), RegionAction::ALL.len());
    assert_eq!(press(&mut page, KeyCode::Esc), Outcome::Stay);
    assert_eq!(press(&mut page, KeyCode::Esc), Outcome::Back);
  }

  #[test]
  fn an_invalid_folder_keeps_the_editor_open_and_saves_nothing() {
    let mut page = CapturePage {
      selected: 3,
      ..CapturePage::default()
    };
    press(&mut page, KeyCode::Enter);
    assert!(page.captures_text());
    for character in "photos".chars() {
      press(&mut page, KeyCode::Char(character));
    }
    press(&mut page, KeyCode::Enter);
    assert!(page.captures_text());
    assert!(
      page
        .status
        .as_ref()
        .is_some_and(|status| status.kind == StatusKind::Error)
    );
    press(&mut page, KeyCode::Esc);
    assert!(!page.captures_text());
  }

  #[test]
  fn every_preference_has_its_own_key_and_the_page_fits_the_menu() {
    let keys: std::collections::BTreeSet<_> = Item::ALL.iter().map(|item| item.key()).collect();
    assert_eq!(keys.len(), Item::ALL.len());
    let theme = Theme::load();
    for (width, height) in [(100, 24), (60, 16)] {
      let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
      let mut page = CapturePage::default();
      terminal
        .draw(|frame| page.draw_in(frame, english(), &theme, frame.area()))
        .unwrap();
      let text: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect();
      assert!(text.contains("After selecting a region"));
    }
  }

  #[test]
  fn home_search_and_cli_open_the_same_page() {
    use crate::app::{InitialRoute, search_catalog::build_search_registry};

    let registry = build_search_registry(english());
    assert!(
      registry
        .entries()
        .iter()
        .any(|entry| entry.id == "capture" && entry.route == "capture")
    );
    assert_eq!(
      crate::cli::parse(&["capture".to_owned()]).unwrap(),
      Some(InitialRoute::Capture)
    );
    assert!(crate::cli::parse(&["capture".to_owned(), "x".to_owned()]).is_err());
  }
}
