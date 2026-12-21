mod keypad;
mod view;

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
  text_editor::{TextEditor, text_character},
};
use crossterm::event::{
  self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use ratatui::{
  Frame,
  layout::Position,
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

/// Keyboard focus on the Calculator page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Focus {
  /// An input field: 0 is the expression, then the financial fields.
  Field(usize),
  /// A keypad key, in [`keypad::keys`] order.
  Key(usize),
  Evaluate,
  ClearHistory,
}

/// Longest text accepted in an input field, in characters.
const MAX_INPUT_CHARS: usize = 4096;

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
  /// Row selected on the Settings and History pages.
  selected: usize,
  focus: Focus,
  /// Field that receives typing and keypad keys.
  field: usize,
  hits: view::Hits,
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
      settings_path,
      history_path,
      status,
      ..Self::new(
        config.ok().flatten().unwrap_or_default(),
        records.ok().flatten().unwrap_or_default(),
      )
    }
  }

  /// State that keeps settings and history in memory only.
  fn new(config: Preferences, records: Vec<Record>) -> Self {
    Self {
      page: Page::Calculator,
      selected: 0,
      focus: Focus::Field(0),
      field: 0,
      hits: view::Hits::default(),
      input: edit(""),
      fields: ["0", "12", "0"].map(edit),
      drafts: Default::default(),
      result: String::new(),
      config,
      records,
      settings_path: None,
      history_path: None,
      status: None,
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

  /// Number of input fields: the expression and the financial fields.
  fn input_count(&self) -> usize {
    1 + self.finance_fields().len()
  }

  /// Label key and editor of every input field, the expression first.
  fn inputs(&self) -> impl Iterator<Item = (&'static str, &TextEditor)> {
    std::iter::once((self.expression_label(), &self.input))
      .chain(self.finance_fields().iter().copied().zip(&self.fields))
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
    self.clamp_focus();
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
    if self.focus == Focus::ClearHistory {
      self.focus = Focus::Evaluate;
    }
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
    self.field = 0;
    self.focus = Focus::Field(0);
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
    if self.field == 0 {
      &mut self.input
    } else {
      &mut self.fields[self.field - 1]
    }
  }

  /// Inserts `value` at the cursor of the active field, within its limit.
  fn insert(&mut self, value: &str) {
    let input = self.input();
    let remaining = MAX_INPUT_CHARS.saturating_sub(input.text().chars().count());
    input.paste(&value.chars().take(remaining).collect::<String>());
  }

  /// Keeps the focus on a field and a key that exist after a profile change.
  fn clamp_focus(&mut self) {
    self.field = self.field.min(self.input_count() - 1);
    match self.focus {
      Focus::Field(_) => self.focus = Focus::Field(self.field),
      Focus::Key(index) => {
        let count = keypad::keys(self.config.profile).len();
        self.focus = Focus::Key(index.min(count - 1));
      }
      Focus::Evaluate | Focus::ClearHistory => {}
    }
  }

  fn focus_on(&mut self, focus: Focus) {
    if let Focus::Field(index) = focus {
      self.field = index;
    }
    self.focus = focus;
  }

  /// Whether the Clear history button is shown and has something to clear.
  fn can_clear_history(&self) -> bool {
    self.hits.clear_history.is_some() && !self.records.is_empty()
  }

  /// Tab order: input fields, keypad, Evaluate, Clear history.
  fn cycle_focus(&mut self, direction: isize) {
    let mut stops: Vec<Focus> = (0..self.input_count()).map(Focus::Field).collect();
    stops.extend([Focus::Key(0), Focus::Evaluate]);
    if self.can_clear_history() {
      stops.push(Focus::ClearHistory);
    }
    let current = match self.focus {
      Focus::Key(_) => Focus::Key(0),
      focus => focus,
    };
    let index = stops
      .iter()
      .position(|stop| *stop == current)
      .map_or(0, |index| step(index, stops.len(), direction));
    self.focus_on(stops[index]);
  }

  /// Arrow keys outside the input fields: move on the keypad grid and
  /// between the buttons below and beside it.
  fn move_focus(&mut self, code: KeyCode) {
    let count = keypad::keys(self.config.profile).len();
    let last_row = (count - 1) / keypad::COLUMNS * keypad::COLUMNS;
    let next = match (self.focus, code) {
      (Focus::Key(index), KeyCode::Left) if index % keypad::COLUMNS > 0 => Focus::Key(index - 1),
      (Focus::Key(index), KeyCode::Right)
        if index % keypad::COLUMNS + 1 < keypad::COLUMNS && index + 1 < count =>
      {
        Focus::Key(index + 1)
      }
      (Focus::Key(index), KeyCode::Up) if index >= keypad::COLUMNS => {
        Focus::Key(index - keypad::COLUMNS)
      }
      (Focus::Key(_), KeyCode::Up) => Focus::Field(self.input_count() - 1),
      (Focus::Key(index), KeyCode::Down) if index + keypad::COLUMNS < count => {
        Focus::Key(index + keypad::COLUMNS)
      }
      (Focus::Key(_), KeyCode::Down) => Focus::Evaluate,
      (Focus::Evaluate, KeyCode::Up) => Focus::Key(last_row),
      (Focus::Evaluate, KeyCode::Right) if self.can_clear_history() => Focus::ClearHistory,
      (Focus::ClearHistory, KeyCode::Left | KeyCode::Up | KeyCode::Down) => Focus::Evaluate,
      (focus, _) => focus,
    };
    self.focus_on(next);
  }

  /// Presses the keypad key at `index`; disabled keys do nothing.
  fn press(&mut self, index: usize) {
    let Some(key) = keypad::keys(self.config.profile).get(index).copied() else {
      return;
    };
    if !keypad::enabled(&key, &self.config) {
      return;
    }
    match key.action {
      keypad::Action::Insert(value) => self.insert(value),
      keypad::Action::Clear => {
        *self.input() = edit("");
        self.result.clear();
      }
    }
  }

  fn request_clear_history(&mut self) {
    if !self.records.is_empty() {
      self.confirm_clear = true;
    }
  }

  /// Enter on the Calculator page acts on the focused control.
  fn activate(&mut self) {
    match self.focus {
      Focus::Field(_) | Focus::Evaluate => self.calculate(),
      Focus::Key(index) => self.press(index),
      Focus::ClearHistory => self.request_clear_history(),
    }
  }

  /// Left click on the Calculator page; returns whether a control was hit.
  fn click(&mut self, column: u16, row: u16) -> bool {
    if self.job.is_some() || self.confirm_clear || self.page != Page::Calculator {
      return false;
    }
    let position = Position::new(column, row);
    let hit =
      |areas: &[ratatui::layout::Rect]| areas.iter().position(|area| area.contains(position));
    self.status = None;
    if let Some(index) = hit(&self.hits.fields) {
      self.focus_on(Focus::Field(index));
    } else if let Some(index) = hit(&self.hits.keys) {
      self.focus_on(Focus::Key(index));
      self.press(index);
    } else if self
      .hits
      .evaluate
      .is_some_and(|area| area.contains(position))
    {
      self.focus_on(Focus::Evaluate);
      self.calculate();
    } else if self
      .hits
      .clear_history
      .is_some_and(|area| area.contains(position))
    {
      self.focus_on(Focus::ClearHistory);
      self.request_clear_history();
    } else {
      return false;
    }
    true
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
        self.cycle_focus(if key.code == KeyCode::BackTab { -1 } else { 1 });
      }
      (KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right, _, Page::Calculator)
        if !matches!(self.focus, Focus::Field(_)) =>
      {
        self.move_focus(key.code)
      }
      (KeyCode::Up, _, Page::Calculator) => {
        self.focus_on(Focus::Field(self.field.saturating_sub(1)))
      }
      (KeyCode::Down, _, Page::Calculator) => {
        self.focus_on(if self.field + 1 < self.input_count() {
          Focus::Field(self.field + 1)
        } else {
          Focus::Key(0)
        })
      }
      (KeyCode::Up | KeyCode::Down, _, page) => {
        let count = match page {
          Page::Calculator => 0,
          Page::Settings => self.options().len(),
          Page::History => self.records.len(),
        };
        self.selected = if key.code == KeyCode::Up {
          self.selected.saturating_sub(1)
        } else {
          (self.selected + 1).min(count.saturating_sub(1))
        };
      }
      (KeyCode::Enter, _, Page::Calculator) => self.activate(),
      (_, _, Page::Calculator) => {
        // Typing from a button returns to the active field, so no key is lost.
        let edits = text_character(key).is_some()
          || matches!(
            key.code,
            KeyCode::Backspace | KeyCode::Delete | KeyCode::Home | KeyCode::End
          );
        if matches!(self.focus, Focus::Field(_)) || edits {
          self.focus = Focus::Field(self.field);
          let _ = self.input().handle(key);
        }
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

/// Key hints of the current page and state.
fn actions(app: &App, controls: Lang, clipboard: Lang) -> Vec<(&'static str, &'static str)> {
  if app.confirm_clear {
    return vec![
      ("Enter", tr(controls, "control_center.hint.confirm")),
      ("Esc", tr(clipboard, "cancel")),
    ];
  }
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
    ("Esc", tr(clipboard, "close")),
  ]);
  keys
}

/// Draws the current page; returns the control areas of the Calculator page.
fn draw(
  frame: &mut Frame,
  theme: &Theme,
  app: &App,
  controls: Lang,
  clipboard: Lang,
) -> view::Hits {
  let actions = actions(app, controls, clipboard);
  let too_small = tr(controls, "control_center.terminal_window_is_too_small");
  if app.page == Page::Calculator {
    return view::calculator(frame, theme, app, &actions, too_small);
  }
  let title = text("app.name")
    .strip_prefix("ARGVUS ")
    .unwrap_or_else(|| text("app.name"));
  let Some(view) = picker::layout(frame, theme, title, 2, too_small) else {
    return view::Hits::default();
  };
  let label = match app.page {
    Page::Settings => text("settings"),
    Page::Calculator | Page::History => text("history"),
  };
  frame.render_widget(
    Paragraph::new(vec![
      Line::default(),
      Line::from(Span::styled(format!(" {label} "), picker::selected(theme))),
    ]),
    view.controls,
  );
  let rows: Vec<_> = match app.page {
    Page::Settings => app
      .options()
      .into_iter()
      .map(|(_, label)| Line::from(label))
      .collect(),
    Page::Calculator | Page::History => app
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
  picker::footer(frame, view.footer, theme, &actions);
  view::Hits::default()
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
      let mut hits = view::Hits::default();
      terminal
        .terminal_mut()
        .draw(|frame| hits = draw(frame, &theme, &app, controls, clipboard))?;
      app.hits = hits;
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
          app.insert(&value);
          dirty = true;
        }
        Event::Mouse(mouse) if mouse.kind == MouseEventKind::Down(MouseButton::Left) => {
          dirty |= app.click(mouse.column, mouse.row);
        }
        Event::Resize(_, _) => dirty = true,
        _ => {}
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

  fn app(profile: Profile) -> App {
    App::new(
      Preferences {
        profile,
        ..Preferences::default()
      },
      Vec::new(),
    )
  }

  fn render(app: &mut App, width: u16, height: u16) -> Buffer {
    let theme = Theme::load_for_theme_name_and_accent("argvus-dark", Some("#3070c0"));
    let lang = Lang::for_domain("en-US", "control-center");
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    let mut hits = view::Hits::default();
    terminal
      .draw(|frame| hits = draw(frame, &theme, app, lang, lang))
      .unwrap();
    app.hits = hits;
    terminal.backend().buffer().clone()
  }

  fn press_key(app: &mut App, code: KeyCode) {
    app.key(KeyEvent::new(code, KeyModifiers::NONE));
  }

  fn key_index(app: &App, label: &str) -> usize {
    keypad::keys(app.config.profile)
      .iter()
      .position(|key| key.label == label)
      .unwrap()
  }

  fn click(app: &mut App, area: ratatui::layout::Rect) -> bool {
    app.click(area.x + area.width / 2, area.y + area.height / 2)
  }

  fn row_text(buffer: &Buffer, area: ratatui::layout::Rect) -> String {
    let y = area.y + area.height / 2;
    (area.x..area.right())
      .map(|x| buffer[(x, y)].symbol())
      .collect()
  }

  #[test]
  fn scientific_page_draws_the_keypad_and_the_history_column() {
    let mut app = app(Profile::Scientific);
    let buffer = render(&mut app, 92, 30);
    assert_eq!(app.hits.keys.len(), 28);
    assert!(app.hits.evaluate.is_some());
    assert!(app.hits.clear_history.is_some());
    assert_eq!(row_text(&buffer, app.hits.keys[0]).trim(), "sin");
    let seven = app.hits.keys[key_index(&app, "7")];
    assert_eq!(row_text(&buffer, seven).trim(), "7");
    // Keys of a row share their line, from left to right.
    assert_eq!(app.hits.keys[0].y, app.hits.keys[3].y);
    assert!(app.hits.keys[0].x < app.hits.keys[1].x);
  }

  #[test]
  fn narrow_and_tiny_terminals_drop_the_history_and_then_the_page() {
    let mut app = app(Profile::Programming);
    render(&mut app, 60, 30);
    assert_eq!(app.hits.keys.len(), 32);
    assert!(app.hits.clear_history.is_none());
    render(&mut app, 20, 8);
    assert!(app.hits.keys.is_empty());
    assert!(app.hits.evaluate.is_none());
  }

  #[test]
  fn tab_visits_fields_keypad_evaluate_and_clear_history() {
    let mut app = app(Profile::Financial);
    app.records.push(Record {
      expression: "1+1".into(),
      result: "2".into(),
      context: None,
    });
    render(&mut app, 92, 30);
    let count = app.input_count();
    let mut visited = Vec::new();
    for _ in 0..count + 3 {
      press_key(&mut app, KeyCode::Tab);
      visited.push(app.focus);
    }
    let mut expected: Vec<Focus> = (1..count).map(Focus::Field).collect();
    expected.extend([
      Focus::Key(0),
      Focus::Evaluate,
      Focus::ClearHistory,
      Focus::Field(0),
    ]);
    assert_eq!(visited, expected);
    press_key(&mut app, KeyCode::BackTab);
    assert_eq!(app.focus, Focus::ClearHistory);
  }

  #[test]
  fn arrows_move_on_the_grid_and_typing_returns_to_the_field() {
    let mut app = app(Profile::Basic);
    render(&mut app, 92, 30);
    app.focus_on(Focus::Key(0));
    press_key(&mut app, KeyCode::Right);
    press_key(&mut app, KeyCode::Down);
    assert_eq!(app.focus, Focus::Key(5));
    press_key(&mut app, KeyCode::Up);
    press_key(&mut app, KeyCode::Up);
    assert_eq!(app.focus, Focus::Field(0));
    app.focus_on(Focus::Key(17));
    press_key(&mut app, KeyCode::Down);
    assert_eq!(app.focus, Focus::Evaluate);
    press_key(&mut app, KeyCode::Char('4'));
    assert_eq!(app.focus, Focus::Field(0));
    assert_eq!(app.input.text(), "4");
  }

  #[test]
  fn keypad_keys_insert_evaluator_operators_and_clear() {
    let mut app = app(Profile::Scientific);
    for label in ["sqrt", "9", ")", "÷", "3", "×", "π"] {
      app.press(key_index(&app, label));
    }
    assert_eq!(app.input.text(), "sqrt(9)/3*pi");
    app.focus_on(Focus::Key(key_index(&app, "AC")));
    app.result = "1".into();
    press_key(&mut app, KeyCode::Enter);
    assert_eq!(app.input.text(), "");
    assert!(app.result.is_empty());
  }

  #[test]
  fn programming_ignores_digits_outside_the_base() {
    let mut app = app(Profile::Programming);
    app.config.programming.base = programming::Base::Octal;
    app.press(key_index(&app, "9"));
    app.press(key_index(&app, "7"));
    assert_eq!(app.input.text(), "7");
  }

  #[test]
  fn clicks_press_keys_evaluate_and_ask_before_clearing_history() {
    let mut app = app(Profile::Basic);
    render(&mut app, 92, 30);
    for label in ["7", "×", "6"] {
      let area = app.hits.keys[key_index(&app, label)];
      assert!(click(&mut app, area));
    }
    assert_eq!(app.input.text(), "7*6");
    let evaluate = app.hits.evaluate.unwrap();
    assert!(click(&mut app, evaluate));
    assert_eq!(app.result, "42");
    assert_eq!(app.records.len(), 1);
    assert_eq!(app.focus, Focus::Evaluate);
    let clear = app.hits.clear_history.unwrap();
    assert!(click(&mut app, clear));
    assert!(app.confirm_clear);
    // The confirmation takes the keys; clicks wait for it.
    assert!(!click(&mut app, clear));
    press_key(&mut app, KeyCode::Enter);
    assert!(app.records.is_empty());
    assert_eq!(app.focus, Focus::Evaluate);
    let expression = app.hits.fields[0];
    assert!(click(&mut app, expression));
    assert_eq!(app.focus, Focus::Field(0));
  }

  #[test]
  fn a_profile_change_keeps_the_focus_inside_the_new_keypad() {
    let mut app = app(Profile::Programming);
    app.focus_on(Focus::Key(31));
    app.apply_preferences(Preferences::default());
    assert_eq!(app.focus, Focus::Key(19));
  }
}
