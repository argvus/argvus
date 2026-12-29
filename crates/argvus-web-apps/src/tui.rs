//! Terminal interface of Web Apps: state, actions and event loop.
mod view;

use crate::{FIELDS, Form};
use argvus_i18n::{Lang, tr};
use argvus_tui::{
  confirm::{ConfirmOutcome, ConfirmState},
  terminal::{TerminalGuard, install_panic_hook},
  text_editor::{EditorOutcome, TextEditor, text_character},
};
use argvus_web_apps_core::{App, Error, Store};
use crossterm::event::{
  self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
  MouseEventKind,
};
use ratatui::layout::Position;
use std::{
  sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
  },
  thread::{self, JoinHandle},
  time::Duration,
};
use view::{Labels, Regions, Target};

/// Entries the selection moves per step of the mouse wheel.
const WHEEL_STEP: isize = 3;
/// How often the theme, the signals and the background job are checked.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// What the buttons beside the list do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
  Launch,
  New,
  Edit,
  Remove,
}

/// Where the keyboard focus of the list page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
  List,
  Button(Action),
}

/// Where the keyboard focus of the form is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormFocus {
  /// Position in [`FIELDS`].
  Field(usize),
  Save,
  Cancel,
}

impl FormFocus {
  fn position(self) -> usize {
    match self {
      Self::Field(field) => field,
      Self::Save => FIELDS.len(),
      Self::Cancel => FIELDS.len() + 1,
    }
  }

  /// The next or previous stop, going around the fields and the buttons.
  fn cycle(self, is_backwards: bool) -> Self {
    let count = FIELDS.len() + 2;
    let step = if is_backwards { count - 1 } else { 1 };
    match (self.position() + step) % count {
      field if field < FIELDS.len() => Self::Field(field),
      save if save == FIELDS.len() => Self::Save,
      _ => Self::Cancel,
    }
  }
}

struct FormPage {
  form: Form,
  focus: FormFocus,
  editor: Option<TextEditor>,
}

struct Removal {
  app: App,
  /// Whether the dedicated browser data is deleted too.
  purge: bool,
  confirm: ConfirmState,
}

enum Page {
  List,
  Form(Box<FormPage>),
  Confirm(Removal),
}

/// Result of the last operation, as a key of the `web-apps` catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
  Done(&'static str),
  Failed(&'static str),
}

/// What an input event leaves for the event loop to do.
enum Request {
  None,
  Close,
  Open(Option<App>),
  Launch(String),
  Save(Box<Form>),
  Remove { id: String, purge: bool },
}

enum Update {
  Apps(Vec<App>),
  Form(Box<Form>),
  Launched,
}

struct State {
  page: Page,
  apps: Vec<App>,
  query: String,
  /// Positions in `apps` that match the query.
  results: Vec<usize>,
  /// Position of the selection in `results`.
  index: usize,
  /// First result shown by the list.
  scroll: usize,
  focus: Focus,
  status: Option<Status>,
  /// An operation is in progress; input is ignored.
  is_busy: bool,
}

impl State {
  fn new() -> Self {
    Self {
      page: Page::List,
      apps: Vec::new(),
      query: String::new(),
      results: Vec::new(),
      index: 0,
      scroll: 0,
      focus: Focus::List,
      status: None,
      is_busy: false,
    }
  }

  fn selected(&self) -> Option<&App> {
    self.apps.get(*self.results.get(self.index)?)
  }

  /// The buttons in the order Tab goes through them.
  fn actions(&self) -> &'static [Action] {
    if self.selected().is_some() {
      &[Action::Launch, Action::New, Action::Edit, Action::Remove]
    } else {
      &[Action::New]
    }
  }

  /// What Enter does, if anything.
  fn enter_action(&self) -> Option<Action> {
    match self.focus {
      Focus::Button(action) => Some(action),
      Focus::List if self.selected().is_some() => Some(Action::Launch),
      Focus::List => self.apps.is_empty().then_some(Action::New),
    }
  }

  fn select(&mut self, index: usize) {
    self.index = index.min(self.results.len().saturating_sub(1));
  }

  fn move_selection(&mut self, step: isize) {
    self.select(self.index.saturating_add_signed(step));
  }

  /// Searches again, keeping the app `selected` when it still matches.
  fn refresh(&mut self, selected: Option<&str>) {
    self.results = (0..self.apps.len())
      .filter(|index| self.apps[*index].matches(&self.query))
      .collect();
    self.index = self
      .results
      .iter()
      .position(|index| Some(self.apps[*index].id.as_str()) == selected)
      .unwrap_or(0);
    // The focused button may be gone with the selection.
    if matches!(self.focus, Focus::Button(action) if !self.actions().contains(&action)) {
      self.focus = Focus::List;
    }
  }

  fn edit_query(&mut self, edit: impl FnOnce(&mut String)) {
    let selected = self.selected().map(|app| app.id.clone());
    edit(&mut self.query);
    self.focus = Focus::List;
    self.refresh(selected.as_deref());
  }

  fn cycle_focus(&mut self, is_backwards: bool) {
    let mut stops = vec![Focus::List];
    stops.extend(self.actions().iter().copied().map(Focus::Button));
    let current = stops
      .iter()
      .position(|stop| *stop == self.focus)
      .unwrap_or(0);
    let step = if is_backwards { stops.len() - 1 } else { 1 };
    self.focus = stops[(current + step) % stops.len()];
  }

  fn run(&mut self, action: Action) -> Request {
    let selected = self.selected().cloned();
    match (action, selected) {
      (Action::New, _) => Request::Open(None),
      (Action::Launch, Some(app)) => Request::Launch(app.id),
      (Action::Edit, Some(app)) => Request::Open(Some(app)),
      (Action::Remove, Some(app)) => {
        self.page = Page::Confirm(Removal {
          app,
          purge: false,
          confirm: ConfirmState::new(),
        });
        Request::None
      }
      (_, None) => Request::None,
    }
  }

  fn apply(&mut self, result: Result<Update, Error>) {
    self.status = None;
    match result {
      Ok(Update::Apps(apps)) => {
        let selected = self.selected().map(|app| app.id.clone());
        self.apps = apps;
        self.page = Page::List;
        self.refresh(selected.as_deref());
      }
      Ok(Update::Form(form)) => {
        self.page = Page::Form(Box::new(FormPage {
          form: *form,
          focus: FormFocus::Field(0),
          editor: None,
        }));
      }
      Ok(Update::Launched) => self.status = Some(Status::Done("launched")),
      Err(error) => {
        self.status = Some(Status::Failed(error.key()));
        // The dialog would cover the message.
        if matches!(self.page, Page::Confirm(_)) {
          self.page = Page::List;
        }
      }
    }
  }

  fn paste(&mut self, text: &str) {
    if self.is_busy {
      return;
    }
    match &mut self.page {
      Page::Form(page) => {
        if let Some(editor) = &mut page.editor {
          editor.paste(text);
        }
      }
      Page::List => self.edit_query(|query| {
        query.extend(text.chars().filter(|character| !character.is_control()));
      }),
      Page::Confirm(_) => {}
    }
  }

  fn press(&mut self, key: KeyEvent, lang: Lang) -> Request {
    if self.is_busy {
      return Request::None;
    }
    let is_control = key.modifiers.contains(KeyModifiers::CONTROL);
    let is_editing = matches!(&self.page, Page::Form(page) if page.editor.is_some());
    if is_control && key.code == KeyCode::Char('c') && !is_editing {
      return Request::Close;
    }
    self.status = None;
    match &mut self.page {
      Page::List => self.press_list(key, is_control),
      Page::Form(page) => {
        let request = page.press(key, is_control, lang);
        self.leave_form(request)
      }
      Page::Confirm(removal) => {
        if removal.app.isolated && !removal.purge && is_control && key.code == KeyCode::Delete {
          removal.purge = true;
          removal.confirm = ConfirmState::new();
          return Request::None;
        }
        match removal.confirm.handle(key.code) {
          ConfirmOutcome::Confirmed => Request::Remove {
            id: removal.app.id.clone(),
            purge: removal.purge,
          },
          ConfirmOutcome::Cancelled => {
            self.page = Page::List;
            Request::None
          }
          ConfirmOutcome::Pending => Request::None,
        }
      }
    }
  }

  /// Closing the form returns to the list instead of ending the application.
  fn leave_form(&mut self, request: Request) -> Request {
    if matches!(request, Request::Close) {
      self.page = Page::List;
      return Request::None;
    }
    request
  }

  fn press_list(&mut self, key: KeyEvent, is_control: bool) -> Request {
    match key.code {
      KeyCode::Esc => return Request::Close,
      KeyCode::Up => self.move_selection(-1),
      KeyCode::Down => self.move_selection(1),
      KeyCode::BackTab => self.cycle_focus(true),
      KeyCode::Tab => self.cycle_focus(key.modifiers.contains(KeyModifiers::SHIFT)),
      KeyCode::Char('n') if is_control => return self.run(Action::New),
      KeyCode::Char('e') if is_control => return self.run(Action::Edit),
      KeyCode::Delete if is_control => return self.run(Action::Remove),
      KeyCode::Enter => {
        if let Some(action) = self.enter_action() {
          return self.run(action);
        }
      }
      KeyCode::Backspace => self.edit_query(|query| {
        query.pop();
      }),
      _ => {
        if let Some(character) = text_character(key) {
          self.edit_query(|query| query.push(character));
        }
      }
    }
    Request::None
  }

  /// Handles the pointer. Dialogs and the text editor only use the keyboard.
  fn point(&mut self, mouse: MouseEvent, regions: &Regions, lang: Lang) -> Request {
    if self.is_busy {
      return Request::None;
    }
    let position = Position::new(mouse.column, mouse.row);
    let is_over_list = matches!(self.page, Page::List) && regions.list.contains(position);
    match mouse.kind {
      MouseEventKind::ScrollUp if is_over_list => self.move_selection(-WHEEL_STEP),
      MouseEventKind::ScrollDown if is_over_list => self.move_selection(WHEEL_STEP),
      MouseEventKind::Down(MouseButton::Left) => {
        if let Some(target) = regions.target(position) {
          return self.click(target, lang);
        }
      }
      _ => {}
    }
    Request::None
  }

  fn click(&mut self, target: Target, lang: Lang) -> Request {
    match (&mut self.page, target) {
      (Page::List, Target::Row(index)) => {
        self.status = None;
        self.focus = Focus::List;
        self.select(index);
      }
      (Page::List, Target::Button(action)) => {
        self.status = None;
        self.focus = Focus::Button(action);
        return self.run(action);
      }
      (Page::Form(page), Target::Form(focus)) if page.editor.is_none() => {
        self.status = None;
        // The first click on a field only selects it.
        let is_field = matches!(focus, FormFocus::Field(_));
        let activates = !is_field || page.focus == focus;
        page.focus = focus;
        if activates {
          let request = page.activate(false, lang);
          return self.leave_form(request);
        }
      }
      _ => {}
    }
    Request::None
  }
}

impl FormPage {
  /// Handles a key; [`Request::Close`] leaves the form without saving.
  fn press(&mut self, key: KeyEvent, is_control: bool, lang: Lang) -> Request {
    if let Some(editor) = &mut self.editor {
      match editor.handle(key) {
        EditorOutcome::Saved(value) => {
          if let FormFocus::Field(field) = self.focus {
            self.form.values[field] = value;
          }
          self.editor = None;
        }
        EditorOutcome::Cancelled => self.editor = None,
        EditorOutcome::Pending => {}
      }
      return Request::None;
    }
    match key.code {
      KeyCode::Esc => return Request::Close,
      KeyCode::Up | KeyCode::BackTab => self.focus = self.focus.cycle(true),
      KeyCode::Tab => {
        let is_backwards = key.modifiers.contains(KeyModifiers::SHIFT);
        self.focus = self.focus.cycle(is_backwards);
      }
      KeyCode::Down => self.focus = self.focus.cycle(false),
      KeyCode::Char('s') if is_control => return Request::Save(Box::new(self.form.clone())),
      KeyCode::Enter => return self.activate(false, lang),
      KeyCode::Left | KeyCode::Right => match self.focus {
        FormFocus::Field(_) => return self.activate(key.code == KeyCode::Left, lang),
        FormFocus::Save => self.focus = FormFocus::Cancel,
        FormFocus::Cancel => self.focus = FormFocus::Save,
      },
      _ => {}
    }
    Request::None
  }

  /// Runs the focused button, opens the editor of a text field, or takes the
  /// next or previous option of a field with choices.
  fn activate(&mut self, is_backwards: bool, lang: Lang) -> Request {
    let field = match self.focus {
      FormFocus::Field(field) => field,
      FormFocus::Save => return Request::Save(Box::new(self.form.clone())),
      FormFocus::Cancel => return Request::Close,
    };
    let choices = self.form.choices(field);
    if choices.is_empty() {
      let label = tr(lang, FIELDS[field]);
      self.editor = Some(TextEditor::single_line(label, &self.form.values[field]));
      return Request::None;
    }
    let current = choices
      .iter()
      .position(|choice| *choice == self.form.values[field])
      .unwrap_or_default();
    let step = if is_backwards { choices.len() - 1 } else { 1 };
    self.form.values[field] = choices[(current + step) % choices.len()].into();
    Request::None
  }
}

pub(crate) fn run(store: Store, lang: Lang) -> Result<(), Error> {
  install_panic_hook();
  let stopped = Arc::new(AtomicBool::new(false));
  let mut signals = Vec::new();
  for signal in [
    signal_hook::consts::SIGINT,
    signal_hook::consts::SIGTERM,
    signal_hook::consts::SIGHUP,
  ] {
    signals.push(signal_hook::flag::register(signal, Arc::clone(&stopped))?);
  }
  let result = event_loop(store, lang, &stopped);
  for signal in signals {
    signal_hook::low_level::unregister(signal);
  }
  result
}

fn event_loop(store: Store, lang: Lang, stopped: &AtomicBool) -> Result<(), Error> {
  let labels = Labels::new(&argvus_i18n::user_locale(), lang);
  let mut state = State::new();
  let mut job = Some(start(&store, |store| store.list().map(Update::Apps)));
  state.is_busy = true;
  let mut theme = argvus_theme::LiveTheme::default();
  let mut regions = Regions::default();
  let mut is_dirty = true;
  let mut terminal = TerminalGuard::new()?;
  while !stopped.load(Ordering::Relaxed) {
    is_dirty |= theme.refresh();
    if let Some(finished) = job.take_if(|job| job.is_finished()) {
      state.is_busy = false;
      match finished.join() {
        Ok(result) => state.apply(result),
        Err(_) => state.status = Some(Status::Failed("error.storage")),
      }
      is_dirty = true;
    }
    if is_dirty {
      terminal
        .terminal_mut()
        .draw(|frame| regions = view::draw(frame, &theme, &state, labels))?;
      state.scroll = regions.scroll;
      is_dirty = false;
    }
    if !event::poll(POLL_INTERVAL)? {
      continue;
    }
    let request = match event::read()? {
      Event::Key(key) if key.kind != KeyEventKind::Release => state.press(key, lang),
      Event::Mouse(mouse) if mouse.kind != MouseEventKind::Moved => {
        state.point(mouse, &regions, lang)
      }
      Event::Paste(text) => {
        state.paste(&text);
        Request::None
      }
      Event::Resize(_, _) => Request::None,
      _ => continue,
    };
    is_dirty = true;
    job = match request {
      Request::None => continue,
      Request::Close => return Ok(()),
      Request::Open(app) => Some(start(&store, |_| {
        Ok(Update::Form(Box::new(Form::new(app))))
      })),
      Request::Launch(id) => Some(start(&store, move |store| {
        store.launch(&id).map(|()| Update::Launched)
      })),
      Request::Save(form) => Some(start(&store, move |store| {
        form.save(&store)?;
        store.list().map(Update::Apps)
      })),
      Request::Remove { id, purge } => Some(start(&store, move |store| {
        store.remove(&id, purge)?;
        store.list().map(Update::Apps)
      })),
    };
    state.is_busy = true;
  }
  Ok(())
}

fn start(
  store: &Store,
  operation: impl FnOnce(Store) -> Result<Update, Error> + Send + 'static,
) -> JoinHandle<Result<Update, Error>> {
  let store = store.clone();
  thread::spawn(move || operation(store))
}

#[cfg(test)]
mod tests;
