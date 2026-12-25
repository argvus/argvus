//! Application state and main-flow coordination of the Settings pages.
mod actions;
mod keyboard_draft;
mod rows;

pub(crate) use actions::setting_values;

use std::collections::{BTreeMap, BTreeSet};

use argvus_tui::confirm::{ConfirmOutcome, ConfirmState};
use std::time::{Duration, Instant};

use argvus_control_center_apps::catalog::Category;

use crate::config::apps::AppsBackend;
use crate::config::fonts::{FontSettings, FontTarget, SettingKind};
use crate::i18n::{Lang, tr};
use crate::navigation::{Navigation, Page};
use crate::system::fonts::{self, FontEntry};
use crate::system::gpg_keys;
use crate::system::keybindings;
use crate::system::projects;
use crate::system::snippets;
use crate::system::ssh_keys;
use crate::system::window_rules;
use crate::system::{host, input, keyboard, locale, time};
use crate::theme::Theme;
use argvus_control_center_core::navigation::HomeCardId;
use argvus_control_center_core::{
  jobs::{JobHandle, JobManager, JobState},
  privileged::{PrivilegedRequest, SystemSettingsOperation},
  process::{LiveProcess, ProcessRequest, ProcessRunner, SystemProcessRunner},
};

mod confirmations;
mod custom_shortcut;
mod jobs;
mod keybinding_capture;
mod labels;
mod navigation;
mod page_data;
mod system_settings;

pub use confirmations::pending_action_text;
pub use labels::{
  category_icon, category_label, font_target_icon, font_target_label, search_matches, setting_icon,
  setting_label,
};

pub const MIN_WIDTH: u16 = 60;
pub const MIN_HEIGHT: u16 = 15;

#[derive(Debug, Clone, Copy)]
pub enum StatusKind {
  Success,
  Error,
}

pub struct Status {
  pub text: String,
  pub kind: StatusKind,
  created: Instant,
}

impl Status {
  pub(crate) fn new(text: String, kind: StatusKind) -> Self {
    Self {
      text,
      kind,
      created: Instant::now(),
    }
  }
}

/// A file choice running in the background, with the import it leads to.
type GpgPick = (
  JobHandle<Result<Option<std::path::PathBuf>, String>>,
  gpg_keys::GpgImportKind,
);

#[derive(Debug, Clone)]
pub enum PendingAction {
  /// An accounts or firewall request; `danger` marks deletions.
  Administration {
    message: String,
    danger: bool,
  },
  ResetApps,
  ResetApp(Category),
  ResetFonts,
  ResetFont(FontTarget),
  ResetFontSetting(SettingKind),
  ResetKeybindings,
  DeleteCustomShortcut(String),
  RemoveWindowRule(String),
  RemoveProject(String),
  RemoveSnippet(String),
  /// Deletes both files of a key pair, by the name it was listed with.
  DeleteSshKey(String),
  /// Generates a key without a passphrase, which the launcher only accepts
  /// with `--yes`. Confirmed before the form is sent.
  GenerateGpgNoPassphrase,
  /// Deletes a key by fingerprint.
  DeleteGpgKey(String),
  /// Exports the private key of a fingerprint; the path is typed next.
  ExportGpgPrivate(String),
  /// Imports a private key; the path is typed next.
  ImportGpgPrivate,
  /// Revokes a key by fingerprint with a reason.
  RevokeGpgKey(String, crate::system::gpg_keys::RevokeReason),
  /// Certifies the first fingerprint with the second one.
  SignGpgKey(String, String),
  /// Publishes a key by fingerprint to the keyserver.
  SendGpgKey(String),
  /// The `r` shortcut on one shortcut; `leave` also closes the edit page.
  RestoreKeybinding {
    id: String,
    leave: bool,
  },
  ApplySystemLocales,
  SetNtp(bool),
  /// Esc would leave a page with unsaved changes.
  DiscardDraft,
}

pub struct App {
  pub admin: crate::administration::Administration,
  pub lang: Lang,
  pub theme: Theme,
  pub navigation: Navigation,
  apps: AppsBackend,
  fonts: FontSettings,
  system_fonts: Vec<FontEntry>,
  pub search: String,
  pub filter_area: ratatui::layout::Rect,
  pub searching: bool,
  pub pending_size: u16,
  pub status: Option<Status>,
  pub error_modal: Option<String>,
  pub confirm: Option<PendingAction>,
  /// Focus of the open confirmation (pending action or shortcut conflict).
  pub confirm_focus: ConfirmState,
  pub hostname_editing: bool,
  pub hostname_input: String,
  pub width: u16,
  pub height: u16,
  pub viewport: usize,
  distro: locale::Distro,
  timezones: Vec<String>,
  /// Zone picked on Time Zone, written only by its `Apply` row.
  timezone_draft: String,
  datetime: time::DateTimeInfo,
  generated_locales: Vec<String>,
  languages: Vec<argvus_i18n::LocaleInfo>,
  locale_gen_entries: Vec<locale::LocaleEntry>,
  selected_locales: BTreeSet<String>,
  keyboard_info: keyboard::KeyboardInfo,
  keyboard_layouts: Vec<keyboard::Layout>,
  keyboard_variants: Vec<keyboard::Variant>,
  /// Pending edits of Keyboard > Layout, written only by its `Apply` row.
  keyboard_draft: keyboard_draft::LayoutDraft,
  /// Last poll of the layout in use, so the keyboard pages follow the taskbar.
  keyboard_last_refresh: Instant,
  console_keymaps: Vec<String>,
  input: input::InputSettings,
  keybindings: Vec<keybindings::Binding>,
  pub(crate) window_mode: Option<argvus_config_core::window_mode::Status>,
  window_mode_job: Option<JobHandle<argvus_config_core::window_mode::Status>>,
  /// Whether `window_mode_job` changes the mode; the periodic reading of the
  /// status is the same kind of job, but must not hold the exit.
  window_mode_changing: bool,
  window_mode_last_refresh: Instant,
  pub(crate) window_rules: Vec<window_rules::WindowRule>,
  /// Unsaved edits to loaded window rules, keyed by the loaded name.
  pub(crate) window_rule_drafts: BTreeMap<String, window_rules::WindowRule>,
  pub(crate) new_window_rule_name: String,
  pub(crate) projects: projects::Projects,
  pub(crate) snippets: snippets::Snippets,
  pub(crate) new_snippet_name: String,
  pub(crate) new_snippet_content: String,
  /// Key pairs in `~/.ssh` and their agent state, as last listed.
  pub(crate) ssh_keys: ssh_keys::SshKeys,
  pub(crate) new_ssh_key_name: String,
  pub(crate) new_ssh_key_type: ssh_keys::KeyType,
  /// The keyring and the pinentry, as last listed.
  pub(crate) gpg_keys: gpg_keys::GpgKeys,
  pub(crate) gpg_form: gpg_keys::GpgForm,
  /// Key generation runs on a worker thread: with a passphrase, the pinentry
  /// window keeps the call open until the user answers it.
  gpg_job: Option<JobHandle<Result<(), String>>>,
  /// The change started by [`App::run_in_background`], one at a time.
  background: Option<JobHandle<jobs::Completion>>,
  /// Whether `background` saves a font size, and the size chosen meanwhile.
  font_size_saving: bool,
  font_size_next: Option<(FontTarget, u16)>,
  /// The key being edited, by fingerprint, so a refresh cannot point at another key.
  pub(crate) gpg_edit_fingerprint: Option<String>,
  /// The expiry typed on the edit page and its "never expires" switch.
  pub(crate) gpg_edit_expiry: String,
  pub(crate) gpg_edit_never: bool,
  /// A key change running in the background, with the message shown when it succeeds.
  gpg_action: Option<(JobHandle<Result<(), String>>, &'static str)>,
  /// The sections of the GPG keys page that are expanded; the others are collapsed.
  pub(crate) gpg_sections_open: std::collections::BTreeSet<crate::item::GpgSection>,
  /// The file manager choosing a key file to import, and which kind of import.
  gpg_pick: Option<GpgPick>,
  keybinding_capturing: bool,
  keybinding_editor_modifiers: [bool; 4],
  keybinding_editor_key: String,
  keybinding_editor_field: usize,
  keybinding_detected: bool,
  keybinding_super_required: bool,
  keybinding_conflict: Option<(String, String, Vec<String>)>,
  keybinding_edit_id: Option<String>,
  custom_shortcut: custom_shortcut::ShortcutDraft,
  shortcut_job: Option<custom_shortcut::ShortcutJob>,
  apps_loading: bool,
  apps_job: Option<JobHandle<AppsBackend>>,
  fonts_job: Option<JobHandle<Vec<FontEntry>>>,
  input_loading: bool,
  input_load_job: Option<JobHandle<input::InputSettings>>,
  input_device_job: Option<JobHandle<(input::Devices, Vec<crate::system::ratbag::Device>)>>,
  input_last_device_refresh: Instant,
  input_pending: Option<(usize, i8, Instant)>,
  input_toggle_pending: Option<usize>,
  input_job: Option<JobHandle<input::InputSettings>>,
  ratbag_device: usize,
  ratbag_pending_path: Option<String>,
  ratbag_job: Option<JobHandle<Vec<crate::system::ratbag::Device>>>,
  hostname: String,
  /// Page data already read or being read, and the reads in progress.
  requested_data: Vec<page_data::PageData>,
  page_data_jobs: Vec<(page_data::PageData, JobHandle<jobs::Completion>)>,
  /// Reading of the layout in use while a keyboard page is open.
  keyboard_live_job: Option<JobHandle<String>>,
  jobs: JobManager,
  dnd_enabled: bool,
  dnd_job: Option<JobHandle<(bool, bool)>>,
  dnd_last_refresh: Instant,
  /// Background listing of the SSH key pairs, run while the SSH keys page is open
  /// so the agent state follows a load done in a terminal.
  ssh_keys_job: Option<JobHandle<ssh_keys::SshKeys>>,
  ssh_keys_last_refresh: Instant,
  task_job: Option<JobHandle<Result<String, String>>>,
  pub task_live: Option<LiveProcess>,
  pub task_open: bool,
  pub task_scroll: u16,
  pub task_follow: bool,
  /// Lines of the task output already drawn.
  pub(crate) task_seen: usize,
}

impl App {
  pub fn filter_focused(&self) -> bool {
    self.searching
  }

  /// Retain handles until mutations and their result processing have completed.
  pub fn has_pending_action(&self) -> bool {
    self.shortcut_job.is_some()
      || self.admin.busy()
      || self.task_job.is_some()
      || self.background.is_some()
      || self.gpg_job.is_some()
      || self.gpg_action.is_some()
      || (self.window_mode_changing && self.window_mode_job.is_some())
      || self.input_job.is_some()
      || self.input_pending.is_some()
      || self.input_toggle_pending.is_some()
      || self.ratbag_job.is_some()
      || self.ratbag_pending_path.is_some()
      || self.dnd_job.is_some()
  }

  pub fn new(initial: Page) -> Self {
    let lang = Lang::detect();
    Self::with_context(initial, lang, Theme::load())
  }

  /// Replaces the semantic theme used by this page.
  pub fn set_theme(&mut self, theme: &Theme) {
    self.theme = theme.clone();
  }

  pub fn with_context(initial: Page, lang: Lang, theme: Theme) -> Self {
    let locale_gen_entries =
      locale::locale_gen_entries(std::path::Path::new("/etc/locale.gen")).unwrap_or_default();
    let selected_locales = locale_gen_entries
      .iter()
      .filter(|entry| entry.enabled)
      .map(|entry| format!("{} {}", entry.locale, entry.encoding))
      .collect();
    let mut languages = argvus_i18n::installed_locales();
    // Preserve the original English/Portuguese positions while discovering additions.
    languages.sort_by_key(|info| match info.locale.as_str() {
      "en-US" => (0, info.locale.clone()),
      "pt-BR" => (1, info.locale.clone()),
      _ => (2, info.locale.clone()),
    });
    let mut app = Self {
      admin: crate::administration::Administration::new(initial),
      lang,
      theme,
      navigation: Navigation::new(initial),
      apps: AppsBackend::empty(),
      fonts: FontSettings::from_state_file(),
      system_fonts: Vec::new(),
      search: String::new(),
      filter_area: Default::default(),
      searching: false,
      pending_size: 13,
      status: None,
      error_modal: None,
      confirm: None,
      confirm_focus: ConfirmState::new(),
      hostname_editing: false,
      hostname_input: String::new(),
      width: 80,
      height: 24,
      viewport: 1,
      distro: locale::distro(),
      timezones: Vec::new(),
      timezone_draft: String::new(),
      datetime: time::DateTimeInfo::default(),
      generated_locales: Vec::new(),
      languages,
      locale_gen_entries,
      selected_locales,
      keyboard_variants: Vec::new(),
      keyboard_draft: keyboard_draft::LayoutDraft::loaded(&keyboard::KeyboardInfo::default()),
      keyboard_info: keyboard::KeyboardInfo::default(),
      keyboard_layouts: Vec::new(),
      console_keymaps: Vec::new(),
      input: input::InputSettings::default(),
      keybindings: keybindings::load(),
      window_mode: None,
      window_mode_job: None,
      window_mode_changing: false,
      window_mode_last_refresh: Instant::now() - Duration::from_secs(3),
      window_rules: Vec::new(),
      window_rule_drafts: BTreeMap::new(),
      new_window_rule_name: String::new(),
      projects: projects::Projects::default(),
      snippets: snippets::Snippets::default(),
      new_snippet_name: String::new(),
      new_snippet_content: String::new(),
      ssh_keys: ssh_keys::SshKeys::default(),
      new_ssh_key_name: String::new(),
      new_ssh_key_type: ssh_keys::KeyType::default(),
      gpg_keys: gpg_keys::GpgKeys::default(),
      gpg_form: gpg_keys::GpgForm::new(crate::system::date::DateOrder::for_locale(&lang.locale())),
      gpg_job: None,
      background: None,
      font_size_saving: false,
      font_size_next: None,
      gpg_edit_fingerprint: None,
      gpg_edit_expiry: String::new(),
      gpg_edit_never: false,
      gpg_action: None,
      gpg_pick: None,
      // Both sections start expanded; Enter on a section title collapses it.
      gpg_sections_open: [
        crate::item::GpgSection::Generate,
        crate::item::GpgSection::Import,
      ]
      .into_iter()
      .collect(),
      keybinding_capturing: false,
      keybinding_editor_modifiers: [false; 4],
      keybinding_editor_key: String::new(),
      keybinding_editor_field: 0,
      keybinding_detected: false,
      keybinding_super_required: false,
      keybinding_conflict: None,
      keybinding_edit_id: None,
      custom_shortcut: custom_shortcut::ShortcutDraft::default(),
      shortcut_job: None,
      apps_loading: true,
      apps_job: None,
      fonts_job: None,
      input_loading: true,
      input_load_job: None,
      input_device_job: None,
      input_last_device_refresh: Instant::now(),
      input_pending: None,
      input_toggle_pending: None,
      input_job: None,
      ratbag_device: 0,
      ratbag_pending_path: None,
      ratbag_job: None,
      hostname: String::new(),
      requested_data: Vec::new(),
      page_data_jobs: Vec::new(),
      keyboard_live_job: None,
      jobs: JobManager::default(),
      dnd_enabled: false,
      dnd_job: None,
      dnd_last_refresh: Instant::now() - Duration::from_secs(2),
      keyboard_last_refresh: Instant::now() - Duration::from_secs(1),
      ssh_keys_job: None,
      ssh_keys_last_refresh: Instant::now() - Duration::from_secs(3),
      task_job: None,
      task_live: None,
      task_open: false,
      task_scroll: 0,
      task_follow: false,
      task_seen: 0,
    };
    app.load_open_page();
    if initial == Page::CustomShortcut {
      app.open_custom_shortcut(None);
    }
    if let Page::FontSelector(target) = initial {
      app.pending_size = app.fonts.get(target).size;
    }
    if initial != Page::Main {
      app.select_current();
    }
    if initial == Page::WindowMode {
      app.window_mode_request(None);
    }
    app
  }

  pub fn adjust_size(&mut self, delta: i16) {
    if matches!(self.page(), Page::FontSelector(_)) && !self.searching {
      self.set_font_size((self.pending_size as i16 + delta).clamp(8, 32) as u16);
    }
  }

  pub(crate) fn set_font_size(&mut self, size: u16) {
    if self.page() == Page::FontSelector(FontTarget::Taskbar) {
      self.apply_font_size(size);
    } else {
      self.pending_size = size;
    }
  }

  pub(crate) fn apply_font_size(&mut self, size: u16) {
    self.pending_size = size;
    if let Page::FontSelector(target) = self.page() {
      self.save_font_size(target, size);
    }
  }

  /// Saves one size at a time; the last one chosen meanwhile is saved next.
  fn save_font_size(&mut self, target: FontTarget, size: u16) {
    if self.font_size_saving && self.background.is_some() {
      self.font_size_next = Some((target, size));
      return;
    }
    let current = self.fonts.get(target);
    if current.size == size {
      return;
    }
    let font = FontEntry {
      family: current.family.clone(),
      style: current.style.clone(),
    };
    self.font_size_saving = self.background.is_none();
    self.font_size_next = None;
    self.change_fonts(
      move |fonts| fonts.apply_font(target, &font, size),
      |app| {
        app.font_size_saving = false;
        if let Some((target, size)) = app.font_size_next.take() {
          app.save_font_size(target, size);
        }
      },
    );
  }

  pub fn resize(&mut self, width: u16, height: u16) {
    self.width = width;
    self.height = height;
  }

  pub fn too_small(&self) -> bool {
    self.width < MIN_WIDTH || self.height < MIN_HEIGHT
  }

  /// Pasted text goes to the open text field. A shortcut being captured is not
  /// text, so it ignores a paste.
  pub fn paste(&mut self, text: &str) {
    if self.admin.editor.is_some() {
      self.admin_paste(text);
      return;
    }
    for character in text.chars().filter(|character| !character.is_control()) {
      if !self.captures_text() || self.keybinding_capturing {
        return;
      }
      crate::event::handle(
        self,
        crossterm::event::Event::Key(crossterm::event::KeyCode::Char(character).into()),
      );
    }
  }

  /// Whether a text field (or the shortcut capture) currently receives every
  /// typed character, so the Control Center must not treat `q`/`?` as the
  /// global quit/help keys. Mirrors the precedence of `event::handle_key`:
  /// the task log and modals sit above the text fields and are not typing.
  pub fn captures_text(&self) -> bool {
    if self.task_open || self.confirm.is_some() || self.error_modal.is_some() {
      return false;
    }
    let capturing_shortcut = self.keybinding_capturing
      && !self.has_keybinding_conflict()
      && matches!(
        self.page(),
        crate::navigation::Page::KeybindingEdit
          | crate::navigation::Page::KeybindingCapture
          | crate::navigation::Page::CustomShortcut
      );
    self.hostname_editing || self.admin.editor.is_some() || capturing_shortcut || self.searching
  }
}

pub(crate) const TASK_POPUP_WIDTH: u16 = 100;
pub(crate) const TASK_POPUP_HEIGHT: u16 = 20;
pub(crate) const TASK_CONTENT_WIDTH: usize = TASK_POPUP_WIDTH as usize - 2;
pub(crate) const TASK_CONTENT_HEIGHT: usize = TASK_POPUP_HEIGHT as usize - 2;

/// Rows that a line of the task window takes.
pub(crate) fn task_line_rows(line: &str) -> usize {
  argvus_tui::text::display_width(line)
    .div_ceil(TASK_CONTENT_WIDTH)
    .max(1)
}

pub(crate) fn task_bottom_offset(live: &LiveProcess) -> u16 {
  let offset = live
    .rows(task_line_rows)
    .saturating_sub(TASK_CONTENT_HEIGHT);
  u16::try_from(offset).unwrap_or(u16::MAX)
}

impl App {
  pub fn onboarding_ready(&self) -> bool {
    self.confirm.is_none()
      && self.error_modal.is_none()
      && !self.admin.busy()
      && self.admin.editor.is_none()
      && !self.task_open
      && self.input_pending.is_none()
      && self.input_toggle_pending.is_none()
      && (self.page() != Page::TimeZone || !self.timezone_changed())
      && (self.page() != Page::KeyboardLayout || !self.keyboard_layout_changed())
      && (self.page() != Page::SystemLocales || !self.locales_changed())
  }
}

#[cfg(test)]
mod tests;
