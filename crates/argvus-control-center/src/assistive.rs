//! Accessibility and text tools in the standard Control Center navigation.

use std::{
  process::Stdio,
  sync::mpsc::{self, Receiver},
};

use argvus_control_center_core::{process::command, sanitize::terminal_text};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::page::{list, shell};
use crossterm::event::KeyCode;
use ratatui::{Frame, layout::Rect};

#[derive(Clone, Copy)]
pub(crate) enum Page {
  Accessibility,
  AssistiveTools,
  Reader,
  Speech,
  Ocr,
}

impl Page {
  fn title(self) -> &'static str {
    match self {
      Self::Accessibility => "control_center.accessibility",
      Self::AssistiveTools => "control_center.assistive_tools",
      Self::Reader => "control_center.assistive_reader",
      Self::Speech => "control_center.assistive_speech",
      Self::Ocr => "OCR",
    }
  }

  fn card(self) -> &'static str {
    match self {
      Self::Accessibility => "control_center.card_desktop_input",
      _ => "control_center.card_tools",
    }
  }

  fn breadcrumb(self, lang: Lang) -> String {
    let title = if matches!(self, Self::Ocr) {
      self.title()
    } else {
      tr(lang, self.title())
    };
    if matches!(self, Self::Reader | Self::Speech | Self::Ocr) {
      format!(
        "{} > {} > {title}",
        tr(lang, self.card()),
        tr(lang, Self::AssistiveTools.title())
      )
    } else {
      format!("{} > {title}", tr(lang, self.card()))
    }
  }

  fn rows(self) -> &'static [Row] {
    const ACCESSIBILITY: &[Row] = &[
      Row {
        label: "control_center.high_contrast",
        action: Action::Toggle(Effect::Contrast),
      },
      Row {
        label: "control_center.reduced_motion",
        action: Action::Toggle(Effect::Motion),
      },
    ];
    const TOOLS: &[Row] = &[
      Row {
        label: "control_center.assistive_reader",
        action: Action::Section(Page::Reader),
      },
      Row {
        label: "control_center.assistive_speech",
        action: Action::Section(Page::Speech),
      },
      Row {
        label: "OCR",
        action: Action::Section(Page::Ocr),
      },
    ];
    const READER: &[Row] = &[
      Row::run(
        "control_center.assistive_reader",
        &["screen-reader", "toggle"],
      ),
      Row::launch(
        "control_center.assistive_reader_settings",
        &["screen-reader", "settings"],
      ),
      Row::run(
        "control_center.assistive_reader_language",
        &["screen-reader", "language"],
      ),
      Row::run("Orca · AT-SPI", &["accessibility", "reader"]),
      Row::run("control_center.status_b853ab", &["screen-reader", "status"]),
    ];
    const OCR: &[Row] = &[
      Row::launch("control_center.ocr_capture", &["ocr"]),
      Row {
        label: "control_center.ocr_language",
        action: Action::OcrLanguage,
      },
    ];
    const SPEECH: &[Row] = &[
      Row::run("control_center.assistive_speech", &["dictation", "toggle"]),
      Row::run("control_center.cancel", &["dictation", "cancel"]),
      Row::run("Whisper · auto", &["dictation", "language", "auto"]),
      Row::run("Whisper · en", &["dictation", "language", "en"]),
      Row::run("Whisper · pt", &["dictation", "language", "pt"]),
      Row::run("control_center.status_b853ab", &["dictation", "status"]),
    ];
    match self {
      Self::Accessibility => ACCESSIBILITY,
      Self::AssistiveTools => TOOLS,
      Self::Reader => READER,
      Self::Speech => SPEECH,
      Self::Ocr => OCR,
    }
  }
}

#[derive(Clone, Copy)]
enum Action {
  Section(Page),
  OcrLanguage,
  Run(&'static [&'static str]),
  Toggle(Effect),
  Launch(&'static [&'static str]),
}

struct Row {
  label: &'static str,
  action: Action,
}

impl Row {
  const fn run(label: &'static str, args: &'static [&'static str]) -> Self {
    Self {
      label,
      action: Action::Run(args),
    }
  }

  const fn launch(label: &'static str, args: &'static [&'static str]) -> Self {
    Self {
      label,
      action: Action::Launch(args),
    }
  }
}

#[derive(Clone, Copy)]
enum Effect {
  Contrast,
  Motion,
}

impl Effect {
  fn command(self) -> &'static str {
    match self {
      Self::Contrast => "contrast",
      Self::Motion => "motion",
    }
  }
}

#[derive(Default)]
struct EffectState {
  enabled: Option<bool>,
  pending: Option<Receiver<EffectResult>>,
}

struct EffectResult {
  enabled: Option<bool>,
  error: Option<String>,
  applied: bool,
}

#[derive(Default)]
struct OcrStatus {
  installed: Vec<String>,
  saved: Option<String>,
  effective: Option<String>,
  shortcut: Option<String>,
}

impl OcrStatus {
  fn load() -> Result<Self, String> {
    let payload: serde_json::Value =
      serde_json::from_str(&output(&["ocr", "languages", "--json"])?)
        .map_err(|error| error.to_string())?;
    let mut installed: Vec<String> =
      serde_json::from_value(payload["installed"].clone()).map_err(|error| error.to_string())?;
    installed.sort();
    installed.dedup();
    Ok(Self {
      installed,
      saved: payload["saved"].as_str().map(str::to_owned),
      effective: payload["effective"].as_str().map(str::to_owned),
      shortcut: argvus_config_core::keybindings::load()
        .ok()
        .and_then(|bindings| {
          bindings
            .into_iter()
            .find(|binding| binding.id == "ocr.region" && binding.enabled)
            .map(|binding| argvus_config_core::keybindings::display_keys(&binding.keys))
        }),
    })
  }
}

fn ocr_language_label(lang: Lang, code: &str) -> String {
  match code {
    "eng" => format!("{} (eng)", tr(lang, "control_center.ocr_english")),
    "por" => format!("{} (por)", tr(lang, "control_center.ocr_portuguese")),
    _ => terminal_text(code),
  }
}

type OcrJob = Receiver<Result<OcrStatus, String>>;

#[derive(Default)]
pub(crate) struct Menu {
  selected: usize,
  section: Option<Page>,
  pending: Option<Receiver<Result<String, String>>>,
  status: String,
  effects: [EffectState; 2],
  effect_status: String,
  ocr: Option<OcrStatus>,
  ocr_job: Option<OcrJob>,
  ocr_choice: bool,
  ocr_saving: bool,
  ocr_status: Option<&'static str>,
  ocr_area: Rect,
}

impl Menu {
  pub(crate) fn reset(&mut self) {
    self.selected = 0;
    self.ocr_choice = false;
    self.section = None;
    self.status.clear();
  }

  pub(crate) fn open_accessibility(&mut self) {
    self.reset();
    self.effect_status.clear();
    for effect in [Effect::Contrast, Effect::Motion] {
      self.effects[effect as usize].enabled = None;
      self.start_effect(effect, false);
    }
  }

  fn start_effect(&mut self, effect: Effect, toggle: bool) {
    let state = &mut self.effects[effect as usize];
    if state.pending.is_some() {
      return;
    }
    self.effect_status.clear();
    let (sender, receiver) = mpsc::channel();
    state.pending = Some(receiver);
    std::thread::spawn(move || {
      let _ = sender.send(update_effect(effect, toggle, output));
    });
  }

  pub(crate) fn open_ocr(&mut self) {
    self.reset();
    self.section = Some(Page::Ocr);
    self.ocr_status = None;
    if self.ocr_job.is_none() {
      self.start_ocr_job(None);
    }
  }

  fn start_ocr_job(&mut self, language: Option<String>) {
    self.ocr_saving = language.is_some();
    let (sender, receiver) = mpsc::channel();
    self.ocr_job = Some(receiver);
    std::thread::spawn(move || {
      let result = (|| {
        if let Some(code) = &language {
          output(&["ocr", "language", code])?;
        }
        let status = OcrStatus::load()?;
        if let Some(code) = &language
          && status.effective.as_ref() != Some(code)
        {
          return Err(format!("OCR language readback differs from {code}"));
        }
        Ok(status)
      })();
      let _ = sender.send(result);
    });
  }

  fn poll_ocr(&mut self) -> bool {
    let Some(job) = &self.ocr_job else {
      return false;
    };
    let result = match job.try_recv() {
      Ok(result) => result,
      Err(mpsc::TryRecvError::Empty) => return false,
      Err(error) => Err(error.to_string()),
    };
    self.ocr_job = None;
    match result {
      Ok(status) => {
        self.ocr_status = if status.installed.is_empty() {
          Some("control_center.ocr_no_models")
        } else if status.effective.is_none() && status.saved.is_some() {
          Some("control_center.ocr_model_missing")
        } else if self.ocr_saving {
          Some("control_center.ocr_applied")
        } else {
          None
        };
        self.ocr = Some(status);
        if self.ocr_saving && self.ocr_choice {
          self.ocr_choice = false;
          self.selected = 1;
        }
      }
      Err(error) => {
        eprintln!("OCR: {error}");
        self.ocr_status = Some(if self.ocr_saving {
          "control_center.ocr_save_failed"
        } else {
          "control_center.ocr_load_failed"
        });
      }
    }
    self.ocr_saving = false;
    true
  }

  pub(crate) fn click_ocr(&mut self, column: u16, row: u16) {
    if !matches!(self.section, Some(Page::Ocr)) || !self.ocr_area.contains((column, row).into()) {
      return;
    }
    let count = if self.ocr_choice {
      self.ocr.as_ref().map_or(0, |status| status.installed.len())
    } else {
      Page::Ocr.rows().len()
    };
    let height = usize::from(self.ocr_area.height).max(1);
    let offset = self
      .selected
      .saturating_sub(height - 1)
      .min(count.saturating_sub(height));
    let index = offset + usize::from(row - self.ocr_area.y);
    if index < count {
      self.selected = index;
      self.handle(Page::AssistiveTools, KeyCode::Enter);
    }
  }

  pub(crate) fn back_section(&mut self) -> bool {
    if self.ocr_choice {
      if !self.ocr_saving {
        self.ocr_choice = false;
        self.selected = 1;
      }
      return true;
    }
    if self.section.is_none() {
      return false;
    }
    self.reset();
    true
  }

  fn current_page(&self, page: Page) -> Page {
    if matches!(page, Page::AssistiveTools) {
      self.section.unwrap_or(page)
    } else {
      page
    }
  }

  pub(crate) fn poll(&mut self, lang: Lang) -> bool {
    let mut effects_updated = self.poll_ocr();
    for effect in [Effect::Contrast, Effect::Motion] {
      effects_updated |= self.poll_effect(effect, lang);
    }
    let Some(pending) = &self.pending else {
      return effects_updated;
    };
    let result = match pending.try_recv() {
      Ok(result) => result,
      Err(mpsc::TryRecvError::Empty) => return effects_updated,
      Err(error) => Err(error.to_string()),
    };
    self.pending = None;
    self.status = match result {
      Ok(text) if text.is_empty() => tr(lang, "control_center.ready").to_string(),
      Ok(text) => terminal_text(&text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" "),
      Err(error) => format!(
        "{} {}",
        tr(lang, "control_center.error"),
        terminal_text(&error).trim()
      ),
    };
    true
  }

  fn poll_effect(&mut self, effect: Effect, lang: Lang) -> bool {
    let state = &mut self.effects[effect as usize];
    let Some(pending) = &state.pending else {
      return false;
    };
    let result = match pending.try_recv() {
      Ok(result) => result,
      Err(mpsc::TryRecvError::Empty) => return false,
      Err(error) => EffectResult {
        enabled: None,
        error: Some(error.to_string()),
        applied: false,
      },
    };
    state.pending = None;
    state.enabled = result.enabled;
    if let Some(error) = result.error {
      self.effect_status = format!(
        "{} {}",
        tr(lang, "control_center.error"),
        terminal_text(&error).trim()
      );
    } else if result.applied {
      self.effect_status = tr(lang, "control_center.setting_applied").into();
    }
    true
  }

  pub(crate) fn handle(&mut self, page: Page, key: KeyCode) {
    if self.ocr_choice {
      let Some(status) = &self.ocr else { return };
      let count = status.installed.len();
      match key {
        KeyCode::Up | KeyCode::BackTab | KeyCode::Char('k') => {
          self.selected = self.selected.saturating_sub(1)
        }
        KeyCode::Down | KeyCode::Tab | KeyCode::Char('j') => {
          self.selected = (self.selected + 1).min(count.saturating_sub(1))
        }
        KeyCode::Enter | KeyCode::Right | KeyCode::Char(' ') if self.ocr_job.is_none() => {
          if let Some(code) = status.installed.get(self.selected).cloned() {
            self.start_ocr_job(Some(code));
          }
        }
        _ => {}
      }
      return;
    }
    let rows = self.current_page(page).rows();
    match key {
      KeyCode::Up | KeyCode::BackTab | KeyCode::Char('k') => {
        self.selected = self.selected.saturating_sub(1)
      }
      KeyCode::Down | KeyCode::Tab | KeyCode::Char('j') => {
        self.selected = (self.selected + 1).min(rows.len() - 1)
      }
      KeyCode::Enter | KeyCode::Right | KeyCode::Char(' ') if self.pending.is_none() => {
        let action = rows[self.selected].action;
        if matches!(action, Action::OcrLanguage) {
          if self.ocr_job.is_none() {
            if let Some(status) = self
              .ocr
              .as_ref()
              .filter(|status| !status.installed.is_empty())
            {
              self.ocr_choice = true;
              self.selected = status
                .effective
                .as_ref()
                .and_then(|code| status.installed.iter().position(|item| item == code))
                .unwrap_or(0);
            } else {
              self.start_ocr_job(None);
            }
          }
          return;
        }
        if let Action::Section(section) = action {
          if matches!(section, Page::Ocr) {
            self.open_ocr();
            return;
          }
          self.section = Some(section);
          self.selected = 0;
          self.status.clear();
          let args: Option<&'static [&'static str]> = match section {
            Page::Reader => Some(&["screen-reader", "status"]),
            Page::Speech => Some(&["dictation", "status"]),
            _ => None,
          };
          if let Some(args) = args {
            let (sender, receiver) = mpsc::channel();
            self.pending = Some(receiver);
            std::thread::spawn(move || {
              let _ = sender.send(output(args));
            });
          }
          return;
        }
        if let Action::Toggle(effect) = action {
          self.status.clear();
          self.start_effect(effect, true);
          return;
        }
        let (sender, receiver) = mpsc::channel();
        self.pending = Some(receiver);
        std::thread::spawn(move || {
          let _ = sender.send(run(action));
        });
      }
      _ => {}
    }
  }

  pub(crate) fn draw(
    &mut self,
    page: Page,
    frame: &mut Frame,
    lang: Lang,
    theme: &Theme,
    area: Rect,
  ) {
    let page = self.current_page(page);
    let breadcrumb = page.breadcrumb(lang);
    if matches!(page, Page::Ocr) {
      use argvus_tui::{
        components::{StatusKind, StatusMessage},
        page::{PageStatus, shell_with_status},
      };
      let language_label = tr(lang, "control_center.ocr_language");
      let status_key = if self.ocr_job.is_some() {
        Some(if self.ocr_saving {
          "control_center.ocr_saving"
        } else {
          "control_center.loading"
        })
      } else {
        self.ocr_status
      };
      let status = status_key
        .map(|key| tr(lang, key))
        .or_else(|| (!self.status.is_empty()).then_some(self.status.as_str()))
        .map(|message| StatusMessage {
          kind: StatusKind::Info,
          text: message.to_owned(),
        });
      let breadcrumb = if self.ocr_choice {
        format!("{breadcrumb} > {language_label}")
      } else {
        breadcrumb
      };
      let body = shell_with_status(
        frame,
        area,
        theme,
        lang,
        &breadcrumb,
        tr(lang, "control_center.navigate_enter_open_esc_back_help"),
        PageStatus {
          message: status.as_ref(),
          admin_required: false,
        },
      );
      self.ocr_area = body;
      let mut rows = Vec::new();
      if self.ocr_choice {
        if let Some(status) = &self.ocr {
          rows.extend(status.installed.iter().map(|code| {
            let mark = if status.effective.as_ref() == Some(code) {
              "✓"
            } else {
              " "
            };
            format!("{mark} {}", ocr_language_label(lang, code))
          }));
        }
      } else {
        let capture = tr(lang, "control_center.ocr_capture");
        let shortcut = self
          .ocr
          .as_ref()
          .and_then(|state| state.shortcut.as_deref());
        rows
          .push(shortcut.map_or_else(|| capture.to_owned(), |keys| format!("{capture} · {keys}")));
        let code = self
          .ocr
          .as_ref()
          .and_then(|state| state.effective.as_ref().or(state.saved.as_ref()));
        rows.push(code.map_or_else(
          || language_label.to_owned(),
          |code| format!("{language_label} · {}", ocr_language_label(lang, code)),
        ));
      }
      list(frame, body, theme, &rows, self.selected);
      return;
    }
    let hint = if matches!(page, Page::Accessibility)
      && self.effects.iter().any(|state| state.pending.is_some())
    {
      tr(lang, "control_center.loading")
    } else if matches!(page, Page::Accessibility) && !self.effect_status.is_empty() {
      &self.effect_status
    } else if matches!(page, Page::Accessibility) && self.status.is_empty() {
      tr(
        lang,
        "control_center.navigate_enter_space_toggle_esc_back_help",
      )
    } else if self.status.is_empty() {
      tr(lang, "control_center.navigate_enter_open_esc_back_help")
    } else {
      &self.status
    };
    let body = shell(frame, area, theme, lang, &breadcrumb, hint);
    let rows = page
      .rows()
      .iter()
      .map(|row| {
        let label = if row.label.starts_with("control_center.") {
          tr(lang, row.label)
        } else {
          row.label
        };
        let enabled = match row.action {
          Action::Toggle(effect) => self.effects[effect as usize].enabled,
          _ => None,
        };
        match enabled {
          Some(true) => format!("[x] {label}"),
          Some(false) => format!("[ ] {label}"),
          None => format!("  {label}"),
        }
      })
      .collect::<Vec<_>>();
    list(frame, body, theme, &rows, self.selected);
  }
}

fn update_effect(
  effect: Effect,
  toggle: bool,
  run: impl Fn(&[&str]) -> Result<String, String>,
) -> EffectResult {
  let command = effect.command();
  let read = || match run(&["accessibility", command])?.trim() {
    "on" => Ok(true),
    "off" => Ok(false),
    other => Err(other.to_owned()),
  };
  let result = if toggle {
    read().and_then(|enabled| {
      run(&["accessibility", command, if enabled { "off" } else { "on" }])?;
      read()
    })
  } else {
    read()
  };
  match result {
    Ok(enabled) => EffectResult {
      enabled: Some(enabled),
      error: None,
      applied: toggle,
    },
    Err(error) => EffectResult {
      enabled: if toggle { read().ok() } else { None },
      error: Some(error),
      applied: false,
    },
  }
}

fn run(action: Action) -> Result<String, String> {
  match action {
    Action::Run(args) => output(args),
    Action::Launch(&["ocr"]) => output(&["ocr"]),
    Action::Launch(args) => {
      let mut child = command("argvus")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
      if args == ["accessibility", "reader", "start"] {
        std::thread::spawn(move || {
          let _ = child.wait();
        });
        return Ok(String::new());
      }
      let status = child.wait().map_err(|error| error.to_string())?;
      if status.success() {
        Ok(String::new())
      } else {
        Err(status.to_string())
      }
    }
    Action::Section(_) | Action::Toggle(_) | Action::OcrLanguage => Ok(String::new()),
  }
}

fn output(args: &[&str]) -> Result<String, String> {
  let output = command("argvus")
    .args(args)
    .output()
    .map_err(|error| error.to_string())?;
  if output.status.success() {
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
  } else {
    let error = String::from_utf8_lossy(&output.stderr);
    if error.trim().is_empty() {
      Err(output.status.to_string())
    } else {
      Err(error.into_owned())
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn ocr_only_marks_a_language_after_successful_readback() {
    let mut menu = Menu {
      section: Some(Page::Ocr),
      ocr_choice: true,
      ocr: Some(OcrStatus {
        effective: Some("eng".into()),
        ..OcrStatus::default()
      }),
      ..Menu::default()
    };
    for response in [
      Err("write refused".into()),
      Ok(OcrStatus {
        installed: vec!["eng".into(), "por".into()],
        saved: Some("por".into()),
        effective: Some("por".into()),
        ..OcrStatus::default()
      }),
    ] {
      let (send, job) = mpsc::channel();
      let succeeded = response.is_ok();
      send.send(response).unwrap();
      menu.ocr_job = Some(job);
      menu.ocr_saving = true;
      assert!(menu.poll_ocr());
      assert_eq!(menu.ocr_choice, !succeeded);
      assert_eq!(
        menu.ocr.as_ref().unwrap().effective.as_deref(),
        Some(if succeeded { "por" } else { "eng" })
      );
    }
  }

  #[test]
  fn escaping_the_ocr_selector_keeps_the_ocr_page() {
    let mut menu = Menu {
      section: Some(Page::Ocr),
      ocr_choice: true,
      ..Menu::default()
    };
    assert!(menu.back_section());
    assert!(!menu.ocr_choice);
    assert_eq!(menu.selected, 1);
    assert!(matches!(menu.section, Some(Page::Ocr)));
    assert_eq!(
      Page::Ocr.breadcrumb(Lang::for_locale("en-US")),
      "Tools & Diagnostics > Assistive Tools > OCR"
    );
  }

  #[test]
  fn checkboxes_render_independent_states() {
    let lang = Lang::for_locale("en-US");
    let theme = Theme::load();
    for (enabled, contrast, motion) in [
      (true, "[x] High Contrast", "[ ] Reduce Motion"),
      (false, "[ ] High Contrast", "[x] Reduce Motion"),
    ] {
      let mut menu = Menu::default();
      menu.effects[Effect::Contrast as usize].enabled = Some(enabled);
      menu.effects[Effect::Motion as usize].enabled = Some(!enabled);
      let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
      terminal
        .draw(|frame| menu.draw(Page::Accessibility, frame, lang, &theme, frame.area()))
        .unwrap();
      let screen: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect();
      assert!(screen.contains(contrast));
      assert!(screen.contains(motion));
    }
  }

  #[test]
  fn accessibility_contains_only_the_two_effects() {
    let rows = Page::Accessibility.rows();
    assert_eq!(
      rows.iter().map(|row| row.label).collect::<Vec<_>>(),
      [
        "control_center.high_contrast",
        "control_center.reduced_motion"
      ]
    );
  }

  #[test]
  fn reads_and_toggles_each_effect() {
    for effect in [Effect::Contrast, Effect::Motion] {
      let enabled = std::cell::Cell::new(false);
      let backend = |args: &[&str]| {
        match args {
          ["accessibility", name] if *name == effect.command() => {}
          ["accessibility", name, value] if *name == effect.command() => {
            enabled.set(*value == "on")
          }
          _ => panic!("unexpected command: {args:?}"),
        }
        Ok(if enabled.get() { "on" } else { "off" }.to_owned())
      };
      assert_eq!(update_effect(effect, false, backend).enabled, Some(false));
      assert_eq!(update_effect(effect, true, backend).enabled, Some(true));
      assert_eq!(update_effect(effect, true, backend).enabled, Some(false));
    }
  }

  #[test]
  fn reduced_motion_reads_back_after_partial_failure() {
    let enabled = std::cell::Cell::new(false);
    let result = update_effect(Effect::Motion, true, |args| {
      if args.ends_with(&["on"]) {
        enabled.set(true);
        Err("reload failed".into())
      } else {
        Ok(if enabled.get() { "on" } else { "off" }.into())
      }
    });
    assert_eq!(result.enabled, Some(true));
    assert_eq!(result.error.as_deref(), Some("reload failed"));
    assert!(!result.applied);
  }

  #[test]
  fn home_search_and_cli_share_the_same_page() {
    use crate::{
      app::{InitialRoute, search_catalog::build_search_registry},
      cli,
      home::HomeDestination,
    };

    let lang = Lang::for_locale("en-US");
    let registry = build_search_registry(lang);
    for (page, route, initial, destination, breadcrumb) in [
      (
        Page::Accessibility,
        "accessibility",
        InitialRoute::Accessibility,
        HomeDestination::Accessibility,
        "Desktop & Input > Accessibility",
      ),
      (
        Page::AssistiveTools,
        "assistive-tools",
        InitialRoute::AssistiveTools,
        HomeDestination::AssistiveTools,
        "Tools & Diagnostics > Assistive Tools",
      ),
    ] {
      assert_eq!(page.breadcrumb(lang), breadcrumb);
      if route == "assistive-tools" && !argvus_config_core::keybindings::assistive_tools_available()
      {
        assert!(cli::parse(&[route.to_owned()]).is_err());
        continue;
      }
      assert_eq!(cli::parse(&[route.to_owned()]).unwrap(), Some(initial));
      assert!(
        registry
          .entries()
          .iter()
          .any(|entry| entry.id == route && entry.route == route)
      );
      assert!(!destination.glyph().is_empty());
    }
  }
}
