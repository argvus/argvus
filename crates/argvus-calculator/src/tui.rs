use crate::{
  calculation, conversion, financial,
  history::{self, Context, Record},
  preferences::{self, Preferences, Profile},
  programming, text,
};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  picker,
  terminal::{TerminalGuard, install_panic_hook},
  text_editor::TextEditor,
};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
  Frame,
  style::Style,
  text::{Line, Span},
  widgets::Paragraph,
};
use std::{
  io::{self, IsTerminal, Write},
  path::PathBuf,
  process::{Command, Stdio},
  thread::{self, JoinHandle},
  time::Duration,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
  Calculator,
  Settings,
  History,
}

#[derive(Clone, Copy)]
enum Setting {
  Profile,
  Radians,
  Base,
  Bits,
  Signed,
  Operation,
  Category,
  From,
  To,
}

enum Update {
  Records(Vec<Record>),
  Preferences(Preferences),
  Copied,
}

struct App {
  page: Page,
  selected: usize,
  input: TextEditor,
  fields: [TextEditor; 3],
  drafts: [String; 5],
  result: String,
  config: Preferences,
  records: Vec<Record>,
  settings_path: Option<PathBuf>,
  history_path: Option<PathBuf>,
  status: Option<(&'static str, bool)>,
  confirm_clear: bool,
  job: Option<JoinHandle<Result<Update, &'static str>>>,
}

impl App {
  fn load() -> Self {
    let settings_path = preferences::path().ok();
    let history_path = history::path().ok();
    let config = settings_path.as_deref().map(preferences::load).transpose();
    let records = history_path.as_deref().map(history::load).transpose();
    let status = if config.is_err() {
      Some(("error.settings", true))
    } else if records.is_err() {
      Some(("error.history", true))
    } else {
      None
    };
    Self {
      page: Page::Calculator,
      selected: 0,
      input: edit(""),
      fields: ["0", "12", "0"].map(edit),
      drafts: Default::default(),
      result: String::new(),
      config: config.ok().flatten().unwrap_or_default(),
      records: records.ok().flatten().unwrap_or_default(),
      settings_path,
      history_path,
      status,
      confirm_clear: false,
      job: None,
    }
  }

  fn finance_fields(&self) -> &[&'static str] {
    match (self.config.profile, self.config.financial) {
      (Profile::Financial, financial::Operation::Change) => &["finance.final"],
      (Profile::Financial, financial::Operation::Present | financial::Operation::Future) => &[
        "finance.rate",
        "finance.periods",
        "finance.periodic_payment",
      ],
      (Profile::Financial, _) => &["finance.rate", "finance.periods"],
      _ => &[],
    }
  }

  fn expression_label(&self) -> &'static str {
    match (self.config.profile, self.config.financial) {
      (Profile::Financial, financial::Operation::Change) => "finance.original",
      (Profile::Financial, financial::Operation::Present) => "finance.future_amount",
      (Profile::Financial, _) => "finance.principal",
      _ => "expression",
    }
  }

  fn options(&self) -> Vec<(Setting, String)> {
    use Setting::*;
    let config = &self.config;
    let mut rows = vec![(
      Profile,
      format!("{} · {}", text("profile"), text(config.profile.key())),
    )];
    match config.profile {
      crate::preferences::Profile::Basic => {}
      crate::preferences::Profile::Scientific => rows.push((
        Radians,
        format!(
          "{} · {}",
          text("angle.units"),
          text(if config.radians {
            "angle.radians"
          } else {
            "angle.degrees"
          })
        ),
      )),
      crate::preferences::Profile::Programming => rows.extend([
        (
          Base,
          format!(
            "{} · {}",
            text("program.base"),
            config.programming.base.radix()
          ),
        ),
        (
          Bits,
          format!("{} · {}", text("program.bits"), config.programming.bits),
        ),
        (
          Signed,
          text(if config.programming.signed {
            "program.signed"
          } else {
            "program.unsigned"
          })
          .into(),
        ),
      ]),
      crate::preferences::Profile::Financial => {
        rows.push((Operation, text(config.financial.key()).into()))
      }
      crate::preferences::Profile::Conversion => rows.extend([
        (Category, text(config.category.key()).into()),
        (
          From,
          format!(
            "{} · {}",
            text("conversion.from"),
            config.category.units()[config.from].symbol
          ),
        ),
        (
          To,
          format!(
            "{} · {}",
            text("conversion.to"),
            config.category.units()[config.to].symbol
          ),
        ),
      ]),
    }
    rows
  }

  fn save_preferences(&mut self, next: Preferences) {
    if let Some(path) = self.settings_path.clone() {
      let previous = self.config.clone();
      self.job = Some(thread::spawn(move || {
        preferences::save_changes(&path, &previous, &next)
          .map(Update::Preferences)
          .map_err(|_| "error.settings")
      }));
    } else {
      self.apply_preferences(next);
    }
  }

  fn apply_preferences(&mut self, mut next: Preferences) {
    next.validate();
    if self.config.profile != next.profile {
      self.drafts[self.config.profile.index()] = self.input.text();
      self.input = edit(&self.drafts[next.profile.index()]);
    }
    self.config = next;
    if self.page == Page::Calculator {
      self.selected = self.selected.min(self.finance_fields().len());
    }
    if self.page == Page::Settings {
      self.selected = self.selected.min(self.options().len().saturating_sub(1));
    }
  }

  fn adjust(&mut self, option: Setting, direction: isize) {
    let mut next = self.config.clone();
    use Setting::*;
    match option {
      Profile => next.profile = cycle(next.profile, &crate::preferences::Profile::ALL, direction),
      Radians => next.radians = !next.radians,
      Base => {
        next.programming.base = cycle(
          next.programming.base,
          &[
            programming::Base::Binary,
            programming::Base::Octal,
            programming::Base::Decimal,
            programming::Base::Hexadecimal,
          ],
          direction,
        )
      }
      Bits => next.programming.bits = cycle(next.programming.bits, &[8, 16, 32, 64], direction),
      Signed => next.programming.signed = !next.programming.signed,
      Operation => next.financial = cycle(next.financial, &financial::Operation::ALL, direction),
      Category => {
        next.category = cycle(next.category, &conversion::Category::ALL, direction);
        next.from = 0;
        next.to = 1;
      }
      From => next.from = step(next.from, next.category.units().len(), direction),
      To => next.to = step(next.to, next.category.units().len(), direction),
    }
    self.save_preferences(next);
  }

  fn calculate(&mut self) {
    let expression = self.input.text();
    let fields = std::array::from_fn(|index| self.fields[index].text());
    match calculation::evaluate(&expression, &fields, &self.config) {
      Ok(result) => {
        self.result = result.clone();
        let record = Record {
          expression,
          result,
          context: Some(Context {
            preferences: self.config.clone(),
            fields,
          }),
        };
        if let Some(path) = self.history_path.clone() {
          self.job = Some(thread::spawn(move || {
            history::append(&path, record)
              .map(Update::Records)
              .map_err(|_| "error.history")
          }));
        } else {
          self.records.push(record);
          if self.records.len() > 100 {
            self.records.remove(0);
          }
        }
      }
      Err(error) => self.status = Some((calculation::error_key(error), true)),
    }
  }

  fn clear_history(&mut self) {
    if let Some(path) = self.history_path.clone() {
      self.job = Some(thread::spawn(move || {
        history::clear(&path)
          .map(|()| Update::Records(Vec::new()))
          .map_err(|_| "error.history")
      }));
    } else {
      self.records.clear();
    }
    self.selected = 0;
  }

  fn open_history(&mut self) {
    self.page = Page::History;
    self.selected = 0;
    if let Some(path) = self.history_path.clone() {
      self.job = Some(thread::spawn(move || {
        history::load(&path)
          .map(Update::Records)
          .map_err(|_| "error.history")
      }));
    }
  }

  fn reuse(&mut self) {
    let Some(record) = self.records.iter().rev().nth(self.selected).cloned() else {
      return;
    };
    self.page = Page::Calculator;
    self.selected = 0;
    let mut config = Preferences::default();
    if let Some(context) = record.context {
      self.fields = context.fields.map(|value| edit(&value));
      config = context.preferences;
    }
    self.apply_preferences(config);
    self.input = edit(&record.expression);
    self.result = record.result;
  }

  fn copy(&mut self) {
    if !self.result.is_empty() {
      let result = self.result.clone();
      self.job = Some(thread::spawn(move || {
        copy_result(&result)
          .map(|()| Update::Copied)
          .map_err(|_| "error.copy")
      }));
    }
  }

  fn poll(&mut self) -> bool {
    if self.job.as_ref().is_some_and(JoinHandle::is_finished)
      && let Some(job) = self.job.take()
    {
      match job.join().unwrap_or(Err("error.settings")) {
        Ok(Update::Records(records)) => {
          self.records = records;
          if self.page == Page::History {
            self.selected = self.selected.min(self.records.len().saturating_sub(1));
          }
        }
        Ok(Update::Preferences(preferences)) => self.apply_preferences(preferences),
        Ok(Update::Copied) => self.status = Some(("copied", false)),
        Err(key) => self.status = Some((key, true)),
      }
      true
    } else {
      false
    }
  }

  fn input(&mut self) -> &mut TextEditor {
    if self.selected == 0 {
      &mut self.input
    } else {
      &mut self.fields[self.selected - 1]
    }
  }

  fn key(&mut self, key: KeyEvent) -> bool {
    if self.job.is_some() {
      return false;
    }
    if self.confirm_clear {
      match key.code {
        KeyCode::Enter if key.kind == KeyEventKind::Press => {
          self.confirm_clear = false;
          self.clear_history();
        }
        KeyCode::Esc => self.confirm_clear = false,
        _ => {}
      }
      return false;
    }
    self.status = None;
    match (key.code, key.modifiers, self.page) {
      (KeyCode::Esc, _, Page::Calculator) => return true,
      (KeyCode::Esc, _, _) => {
        self.page = Page::Calculator;
        self.selected = 0;
      }
      (KeyCode::F(2), _, _) => {
        self.page = Page::Settings;
        self.selected = 0;
      }
      (KeyCode::F(3), _, _) => self.open_history(),
      (KeyCode::Char('c'), KeyModifiers::CONTROL, _) => self.copy(),
      (KeyCode::Delete, _, Page::History) if !self.records.is_empty() => self.confirm_clear = true,
      (KeyCode::Enter, _, Page::History) => self.reuse(),
      (KeyCode::Enter | KeyCode::Left | KeyCode::Right, _, Page::Settings) => {
        if let Some((option, _)) = self.options().get(self.selected) {
          self.adjust(*option, if key.code == KeyCode::Left { -1 } else { 1 });
        }
      }
      (KeyCode::Tab | KeyCode::BackTab, _, Page::Calculator) => {
        self.selected = step(
          self.selected,
          1 + self.finance_fields().len(),
          if key.code == KeyCode::BackTab { -1 } else { 1 },
        );
      }
      (KeyCode::Up | KeyCode::Down, _, page) => {
        let count = match page {
          Page::Calculator => 1 + self.finance_fields().len(),
          Page::Settings => self.options().len(),
          Page::History => self.records.len(),
        };
        self.selected = if key.code == KeyCode::Up {
          self.selected.saturating_sub(1)
        } else {
          (self.selected + 1).min(count.saturating_sub(1))
        };
      }
      (KeyCode::Enter, _, Page::Calculator) => self.calculate(),
      (_, _, Page::Calculator) => {
        let _ = self.input().handle(key);
      }
      _ => {}
    }
    false
  }
}

fn edit(value: &str) -> TextEditor {
  TextEditor::single_line("", value)
}

fn step(index: usize, count: usize, direction: isize) -> usize {
  (index as isize + direction).rem_euclid(count as isize) as usize
}

fn cycle<T: Copy + PartialEq>(value: T, values: &[T], direction: isize) -> T {
  let index = values.iter().position(|item| *item == value).unwrap_or(0);
  values[step(index, values.len(), direction)]
}

fn copy_result(result: &str) -> io::Result<()> {
  let mut child = Command::new("wl-copy")
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()?;
  let written = child
    .stdin
    .take()
    .ok_or_else(|| io::Error::other("clipboard input unavailable"))?
    .write_all(result.as_bytes());
  let status = child.wait()?;
  written?;
  if status.success() {
    Ok(())
  } else {
    Err(io::Error::other(status.to_string()))
  }
}

fn draw(frame: &mut Frame, theme: &Theme, app: &App, controls: Lang, clipboard: Lang) {
  let title = text("app.name")
    .strip_prefix("ARGVUS ")
    .unwrap_or_else(|| text("app.name"));
  let Some(view) = picker::layout(
    frame,
    theme,
    title,
    2,
    tr(controls, "control_center.terminal_window_is_too_small"),
  ) else {
    return;
  };
  let label = match app.page {
    Page::Calculator => text(app.config.profile.key()),
    Page::Settings => text("settings"),
    Page::History => text("history"),
  };
  frame.render_widget(
    Paragraph::new(vec![
      Line::default(),
      Line::from(Span::styled(format!(" {label} "), picker::selected(theme))),
    ]),
    view.controls,
  );
  let rows: Vec<_> = match app.page {
    Page::Calculator => std::iter::once((app.expression_label(), &app.input))
      .chain(
        app
          .finance_fields()
          .iter()
          .zip(&app.fields)
          .map(|(key, value)| (*key, value)),
      )
      .enumerate()
      .map(|(index, (key, input))| {
        let value = if index == app.selected {
          input.inline_value()
        } else {
          input.text()
        };
        Line::from(format!("{} · {value}", text(key)))
      })
      .collect(),
    Page::Settings => app
      .options()
      .into_iter()
      .map(|(_, label)| Line::from(label))
      .collect(),
    Page::History => app
      .records
      .iter()
      .rev()
      .map(|record| Line::from(format!("{} = {}", record.expression, record.result)))
      .collect(),
  };
  let selected = (!rows.is_empty()).then_some(app.selected);
  picker::results(frame, view.results, theme, rows, selected);
  let detail = if app.confirm_clear {
    vec![Line::styled(
      text("action.clear_history"),
      picker::accent(theme),
    )]
  } else if let Some((key, error)) = app.status {
    let label = text(key);
    let color = if error { theme.error } else { theme.success };
    vec![Line::styled(label, Style::new().fg(color))]
  } else if let Some(record) = (app.page == Page::History)
    .then(|| app.records.iter().rev().nth(app.selected))
    .flatten()
  {
    vec![
      Line::styled(&record.result, picker::accent(theme)),
      Line::from(record.expression.as_str()),
    ]
  } else {
    vec![Line::styled(&app.result, picker::accent(theme))]
  };
  picker::preview(frame, view.preview, theme, detail);
  let back = tr(clipboard, "close");
  let actions = if app.confirm_clear {
    vec![
      ("Enter", tr(controls, "control_center.hint.confirm")),
      ("Esc", tr(clipboard, "cancel")),
    ]
  } else {
    let mut keys = match app.page {
      Page::Calculator => vec![
        ("Tab", tr(clipboard, "navigate")),
        ("Enter", "="),
        ("Ctrl+C", text("action.copy")),
      ],
      Page::Settings => vec![("←→/Enter", tr(controls, "control_center.hint.adjust"))],
      Page::History => vec![
        ("Enter", tr(controls, "control_center.hint.open")),
        ("Del", text("action.clear_history")),
      ],
    };
    keys.extend([
      ("F2", text("settings")),
      ("F3", text("history")),
      ("Esc", back),
    ]);
    keys
  };
  picker::footer(frame, view.footer, theme, &actions);
}

pub(crate) fn run() -> io::Result<()> {
  if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
    return Err(io::Error::other("TTY required"));
  }
  let locale = argvus_i18n::user_locale();
  let controls = Lang::for_domain(&locale, "control-center");
  let clipboard = Lang::for_domain(&locale, "clipboard");
  let mut app = App::load();
  let mut theme = argvus_theme::LiveTheme::default();
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  let mut dirty = true;
  loop {
    dirty |= theme.refresh();
    dirty |= app.poll();
    if dirty {
      terminal
        .terminal_mut()
        .draw(|frame| draw(frame, &theme, &app, controls, clipboard))?;
      dirty = false;
    }
    if event::poll(Duration::from_millis(80))? {
      match event::read()? {
        Event::Key(key) if key.kind != KeyEventKind::Release => {
          if app.key(key) {
            return Ok(());
          }
          dirty = true;
        }
        Event::Paste(value) if app.page == Page::Calculator && app.job.is_none() => {
          let input = app.input();
          let remaining = 4096usize.saturating_sub(input.text().chars().count());
          input.paste(&value.chars().take(remaining).collect::<String>());
          dirty = true;
        }
        Event::Resize(_, _) => dirty = true,
        _ => {}
      }
    }
  }
}
