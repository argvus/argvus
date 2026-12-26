//! State, keys and drawing of the Printers page.
use crate::{
  backend::PrintersBackend,
  helper::{self, Operation},
  model::{
    Connection, FoundPrinter, Overview, PrintJob, Printer, PrinterState, Service, host, queue_name,
    typed_address,
  },
};
use argvus_control_center_core::{
  capabilities::resolve_executable,
  config::AppConfig,
  format::human_bytes,
  jobs::{JobHandle, JobManager, JobState},
  navigation::{HomeCardId, join},
  privileged::{PrivilegedOperation, PrivilegedRequest, SystemSettingsOperation},
  process::SystemProcessRunner,
  sanitize::terminal_text,
};
use argvus_i18n::{Lang, tr};
use argvus_theme::Theme;
use argvus_tui::{
  components::{StatusKind, StatusMessage},
  confirm::{ConfirmDialog, ConfirmOutcome, ConfirmState, draw_confirm},
  hints::{HintContext, hints},
  icons,
  menu::{MenuEvent, MenuState, MenuStyle, Row, draw_menu},
  screen::Screen,
  text_editor::{EditorOutcome, TextEditor},
};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{Frame, layout::Rect};
use std::time::{Duration, Instant};

/// How often the queue is read again while the page is open.
const QUEUE_REFRESH: Duration = Duration::from_secs(5);
/// Rows of a PgUp/PgDn step.
const PAGE_STEP: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Page {
  Home,
  Search,
  /// One printer, by name: its place in the list may change.
  Printer(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
  StartService,
  Printer(usize),
  Search,
  Address,
  Found(usize),
  TestPage,
  Default,
  Resume,
  Job(usize),
  Remove,
}

/// An action that waits for a confirmation. It keeps names, not positions,
/// because the lists are read again in the background.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Pending {
  Remove(String),
  CancelJob(String),
}

/// What an action changes, to report it and to update the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
  Started,
  Added,
  Removed,
  Resumed,
  DefaultChanged,
  TestSent,
  JobCancelled,
}

impl Outcome {
  fn message_key(self) -> &'static str {
    match self {
      Self::Started => "control_center.printers.service_started",
      Self::Added => "control_center.printers.added",
      Self::Removed => "control_center.printers.removed",
      Self::Resumed => "control_center.printers.resumed",
      Self::DefaultChanged => "control_center.printers.default_changed",
      Self::TestSent => "control_center.printers.test_sent",
      Self::JobCancelled => "control_center.printers.job_cancelled",
    }
  }
}

pub struct PrintersApp {
  pub lang: Lang,
  pub theme: Theme,
  /// Whether the page is on the screen; only then the queue is read again.
  pub visible: bool,
  page: Page,
  menu: MenuState,
  /// Where the rows were drawn, for the pointer.
  area: Rect,
  overview: Option<Overview>,
  read_at: Instant,
  found: Vec<FoundPrinter>,
  jobs: JobManager,
  reading: Option<JobHandle<Overview>>,
  searching: Option<JobHandle<Vec<FoundPrinter>>>,
  action: Option<JobHandle<Outcome>>,
  editor: Option<TextEditor>,
  confirmation: Option<(ConfirmState, Pending)>,
  status: Option<StatusMessage>,
}

impl PrintersApp {
  pub fn new(lang: Lang, theme: Theme) -> Self {
    Self {
      lang,
      theme,
      visible: false,
      page: Page::Home,
      menu: MenuState::default(),
      area: Rect::default(),
      overview: None,
      read_at: Instant::now(),
      found: Vec::new(),
      jobs: JobManager::default(),
      reading: None,
      searching: None,
      action: None,
      editor: None,
      confirmation: None,
      status: None,
    }
  }

  pub fn set_theme(&mut self, theme: &Theme) {
    self.theme = theme.clone();
  }

  /// Opens the first page and reads the printers.
  pub fn open(&mut self) {
    self.show(Page::Home);
    self.status = None;
    self.reload();
  }

  /// Whether exiting could abandon an operation whose result is still pending.
  pub fn has_pending_action(&self) -> bool {
    self.action.is_some()
  }

  pub fn busy(&self) -> bool {
    self.reading.is_some() || self.searching.is_some() || self.action.is_some()
  }

  pub fn captures_text(&self) -> bool {
    self.editor.is_some() || self.confirmation.is_some()
  }

  pub fn blocks_global_search(&self) -> bool {
    self.captures_text()
  }

  pub fn paste(&mut self, text: &str) {
    if let Some(editor) = &mut self.editor {
      editor.paste(text);
    }
  }

  fn text(&self, name: &str) -> &'static str {
    tr(self.lang, &format!("control_center.printers.{name}"))
  }

  fn show(&mut self, page: Page) {
    self.page = page;
    self.menu = MenuState::default();
  }

  fn printers(&self) -> &[Printer] {
    self
      .overview
      .as_ref()
      .map_or(&[], |overview| &overview.printers)
  }

  fn open_printer(&self) -> Option<&Printer> {
    let Page::Printer(name) = &self.page else {
      return None;
    };
    self.printers().iter().find(|printer| printer.name == *name)
  }

  /// The jobs of one printer, in the order they will print.
  fn queue(&self, printer: &str) -> Vec<&PrintJob> {
    self
      .overview
      .iter()
      .flat_map(|overview| &overview.jobs)
      .filter(|job| job.belongs_to(printer))
      .collect()
  }

  // Background work.

  pub fn reload(&mut self) {
    if self.reading.is_some() {
      return;
    }
    self.reading = Some(self.jobs.spawn(|_| {
      PrintersBackend::new(SystemProcessRunner).overview(resolve_executable("lpstat").is_some())
    }));
  }

  fn search(&mut self) {
    if self.searching.is_some() {
      return;
    }
    self.found.clear();
    let installed = self.printers().to_vec();
    self.searching = Some(
      self
        .jobs
        .spawn(move |_| PrintersBackend::new(SystemProcessRunner).search(&installed)),
    );
  }

  fn start(
    &mut self,
    outcome: Outcome,
    task: impl FnOnce() -> Result<(), String> + Send + 'static,
  ) {
    if self.action.is_some() {
      return;
    }
    let waiting = match outcome {
      Outcome::Added => self.text("adding"),
      _ => tr(self.lang, "control_center.applying"),
    };
    self.report(StatusKind::Info, waiting.into());
    self.action = Some(self.jobs.spawn(move |_| task().map(|()| outcome)));
  }

  fn start_as_root(&mut self, outcome: Outcome, operation: Operation) {
    self.start(outcome, move || run_as_root(&operation));
  }

  pub fn poll(&mut self) -> bool {
    let mut changed = false;
    if let Some(result) = finished(&mut self.reading) {
      self.read_at = Instant::now();
      match result {
        Ok(overview) => {
          changed |= self.overview.as_ref() != Some(&overview);
          self.overview = Some(overview);
          if matches!(self.page, Page::Printer(_)) && self.open_printer().is_none() {
            self.show(Page::Home);
          }
        }
        Err(error) => {
          self.report(StatusKind::Error, error);
          changed = true;
        }
      }
    }
    if let Some(result) = finished(&mut self.searching) {
      match result {
        Ok(found) => self.found = found,
        Err(error) => self.report(StatusKind::Error, error),
      }
      changed = true;
    }
    if let Some(result) = finished(&mut self.action) {
      match result {
        Ok(outcome) => {
          let text = tr(self.lang, outcome.message_key());
          self.report(StatusKind::Success, text.into());
          if matches!(outcome, Outcome::Added | Outcome::Removed) {
            self.show(Page::Home);
          }
        }
        Err(error) => {
          let text = self.explain(&error);
          self.report(StatusKind::Error, text);
        }
      }
      self.reload();
      changed = true;
    }
    let has_jobs = self
      .overview
      .as_ref()
      .is_some_and(|overview| !overview.jobs.is_empty());
    if self.visible && has_jobs && !self.busy() && self.read_at.elapsed() >= QUEUE_REFRESH {
      self.reload();
    }
    changed
  }

  fn report(&mut self, kind: StatusKind, text: String) {
    self.status = Some(StatusMessage { kind, text });
  }

  /// The text for an error: the known ones say what to do.
  fn explain(&self, error: &str) -> String {
    let known = [
      (helper::NO_DRIVER, "error_no_driver"),
      (helper::NOT_CONNECTED, "error_not_connected"),
      (helper::NO_ANSWER, "error_no_answer"),
    ];
    if error == AUTHORIZATION_CANCELLED {
      return tr(self.lang, "control_center.power_authorization_cancelled").into();
    }
    if error == AUTHORIZATION_DENIED {
      return tr(self.lang, "control_center.power_authorization_denied").into();
    }
    known
      .into_iter()
      .find(|(code, _)| error.contains(code))
      .map_or_else(|| error.to_owned(), |(_, key)| self.text(key).to_owned())
  }

  // Keys.

  /// Handles a key and tells whether the page should close.
  pub fn handle_key(&mut self, key: KeyEvent) -> bool {
    if let Some(editor) = &mut self.editor {
      match editor.handle(key) {
        EditorOutcome::Pending => {}
        EditorOutcome::Cancelled => self.editor = None,
        EditorOutcome::Saved(text) => {
          self.editor = None;
          self.add_by_address(&text);
        }
      }
      return false;
    }
    if let Some((state, _)) = &mut self.confirmation {
      match state.handle(key.code) {
        ConfirmOutcome::Pending => {}
        ConfirmOutcome::Cancelled => self.confirmation = None,
        ConfirmOutcome::Confirmed => {
          if let Some((_, pending)) = self.confirmation.take() {
            self.confirmed(pending);
          }
        }
      }
      return false;
    }
    if key.code == KeyCode::Char('r') {
      self.status = None;
      self.reload();
      if self.page == Page::Search {
        self.search();
      }
      return false;
    }
    let rows = self.rows();
    match self.menu.handle(key.code, &rows, PAGE_STEP) {
      MenuEvent::Activate(item) | MenuEvent::Confirm(item) => self.activate(item),
      MenuEvent::Back => return self.back(),
      _ => {}
    }
    false
  }

  /// A left click selects a row and activates it.
  pub fn click(&mut self, column: u16, row: u16) {
    if self.captures_text() || !self.area.contains((column, row).into()) {
      return;
    }
    let rows = self.rows();
    let position = self.menu.offset() + usize::from(row - self.area.y);
    let item = rows
      .get(position)
      .filter(|row| row.is_selectable())
      .and_then(|row| row.id().copied());
    if let Some(item) = item {
      self.menu.select(&rows, &item);
      self.activate(item);
    }
  }

  fn back(&mut self) -> bool {
    self.status = None;
    if self.page == Page::Home {
      return true;
    }
    self.show(Page::Home);
    false
  }

  fn activate(&mut self, item: Item) {
    match item {
      Item::StartService => self.start_as_root(Outcome::Started, Operation::Start),
      Item::Printer(index) => {
        if let Some(printer) = self.printers().get(index) {
          let name = printer.name.clone();
          self.status = None;
          self.show(Page::Printer(name));
        }
      }
      Item::Search => {
        self.status = None;
        self.show(Page::Search);
        self.search();
      }
      Item::Address => {
        self.editor = Some(TextEditor::single_line(self.text("address_prompt"), ""));
      }
      Item::Found(index) => {
        if let Some(printer) = self.found.get(index).cloned() {
          self.add(printer);
        }
      }
      Item::TestPage => self.start_as_user(Outcome::TestSent, PrintersBackend::print_test_page),
      Item::Default => self.start_as_user(Outcome::DefaultChanged, PrintersBackend::set_default),
      Item::Resume => {
        if let Some(printer) = self.open_printer() {
          let queue = printer.name.clone();
          self.start_as_root(Outcome::Resumed, Operation::Resume { queue });
        }
      }
      Item::Job(index) => {
        let id = self.open_printer().and_then(|printer| {
          let queue = self.queue(&printer.name);
          queue.get(index).map(|job| job.id.clone())
        });
        if let Some(id) = id {
          self.confirmation = Some((ConfirmState::new(), Pending::CancelJob(id)));
        }
      }
      Item::Remove => {
        if let Some(printer) = self.open_printer() {
          let pending = Pending::Remove(printer.name.clone());
          self.confirmation = Some((ConfirmState::new(), pending));
        }
      }
    }
  }

  /// Runs an action on the open printer that needs no password.
  fn start_as_user(
    &mut self,
    outcome: Outcome,
    action: fn(&PrintersBackend<SystemProcessRunner>, &str) -> Result<(), String>,
  ) {
    if let Some(printer) = self.open_printer() {
      let name = printer.name.clone();
      self.start(outcome, move || {
        action(&PrintersBackend::new(SystemProcessRunner), &name)
      });
    }
  }

  fn confirmed(&mut self, pending: Pending) {
    match pending {
      Pending::Remove(queue) => {
        self.start_as_root(Outcome::Removed, Operation::Remove { queue });
      }
      Pending::CancelJob(id) => self.start(Outcome::JobCancelled, move || {
        PrintersBackend::new(SystemProcessRunner).cancel_job(&id)
      }),
    }
  }

  fn add(&mut self, printer: FoundPrinter) {
    let queue = queue_name(&printer.label, self.printers());
    let operation = match printer.connection {
      Connection::Network { address } => Operation::AddNetwork { queue, address },
      Connection::Usb { serial } => Operation::AddUsb {
        queue,
        model: printer.label,
        serial,
      },
    };
    self.start_as_root(Outcome::Added, operation);
  }

  fn add_by_address(&mut self, text: &str) {
    match typed_address(text) {
      Some(address) => self.add(FoundPrinter {
        label: host(&address).to_owned(),
        connection: Connection::Network { address },
      }),
      None => self.report(StatusKind::Error, self.text("error_address").into()),
    }
  }

  // Rows and drawing.

  fn rows(&self) -> Vec<Row<Item>> {
    match &self.page {
      Page::Home => self.home_rows(),
      Page::Search => self.search_rows(),
      Page::Printer(_) => self.printer_rows(),
    }
  }

  fn home_rows(&self) -> Vec<Row<Item>> {
    let Some(overview) = &self.overview else {
      return vec![Row::info(tr(self.lang, "control_center.loading"), "")];
    };
    let mut rows = Vec::new();
    match overview.service {
      Service::Missing => {
        return vec![
          Row::info(self.text("cups_missing"), ""),
          Row::info(
            tr(self.lang, "control_center.install"),
            "sudo pacman -S cups cups-filters",
          ),
        ];
      }
      Service::Stopped => rows.extend([
        Row::section(self.text("service_stopped")),
        Row::action(Item::StartService, self.text("service_start")).icon(icons::PLAY),
      ]),
      Service::Running => {
        rows.push(Row::section(self.text("installed")));
        if overview.printers.is_empty() {
          rows.push(Row::info(self.text("none"), ""));
        }
        let printers = overview.printers.iter().enumerate();
        rows.extend(printers.map(|(index, printer)| {
          Row::submenu(Item::Printer(index), printer.name.clone())
            .icon(icons::PRINTER)
            .detail(self.summary(printer))
            .marked(printer.is_default)
        }));
      }
    }
    rows.extend([
      Row::section(self.text("add")),
      Row::submenu(Item::Search, self.text("search")).detail(self.text("search_detail")),
      Row::action(Item::Address, self.text("address")),
    ]);
    rows
  }

  /// The state of a printer and how many jobs wait for it.
  fn summary(&self, printer: &Printer) -> String {
    let state = self.state(printer.state);
    match self.queue(&printer.name).len() {
      0 => state.to_owned(),
      count => {
        let count = count.to_string();
        let queued = self
          .lang
          .tr_args("control_center.printers.queued", [("count", &count)]);
        format!("{state} · {queued}")
      }
    }
  }

  fn state(&self, state: PrinterState) -> &'static str {
    self.text(match state {
      PrinterState::Ready => "ready",
      PrinterState::Printing => "printing",
      PrinterState::Paused => "paused",
    })
  }

  fn search_rows(&self) -> Vec<Row<Item>> {
    if self.searching.is_some() {
      return vec![Row::info(self.text("searching"), "")];
    }
    if self.found.is_empty() {
      return vec![Row::info(self.text("found_none"), "")];
    }
    let found = self.found.iter().enumerate();
    found
      .map(|(index, printer)| {
        let connection = match printer.connection {
          Connection::Network { .. } => self.text("network"),
          Connection::Usb { .. } => "USB",
        };
        Row::action(Item::Found(index), printer.label.clone())
          .icon(icons::PRINTER)
          .detail(connection)
      })
      .collect()
  }

  fn printer_rows(&self) -> Vec<Row<Item>> {
    let Some(printer) = self.open_printer() else {
      return Vec::new();
    };
    let is_paused = printer.state == PrinterState::Paused;
    let mut rows = vec![
      Row::info(
        tr(self.lang, "control_center.state"),
        self.state(printer.state),
      ),
      Row::info(self.text("connection"), printer.address.clone()),
    ];
    // While it works, the message only repeats the state in English.
    if let Some(message) = printer.message.clone().filter(|_| is_paused) {
      rows.push(Row::info(self.text("message"), message));
    }
    rows.extend([
      Row::section(tr(self.lang, "control_center.section_actions")),
      Row::action(Item::TestPage, self.text("test_page")),
      Row::action(Item::Default, self.text("set_default")).enabled(!printer.is_default),
    ]);
    if is_paused {
      rows.push(Row::action(Item::Resume, self.text("resume")));
    }
    rows.push(Row::destructive(Item::Remove, self.text("remove")));
    rows.push(Row::section(self.text("queue")));
    let queue = self.queue(&printer.name);
    if queue.is_empty() {
      rows.push(Row::info(self.text("queue_empty"), ""));
    }
    rows.extend(queue.into_iter().enumerate().map(|(index, job)| {
      let label = format!("#{} · {}", job.number(), job.user);
      Row::action(Item::Job(index), label).detail(format!(
        "{} · {}",
        human_bytes(job.bytes),
        job.time
      ))
    }));
    rows
  }

  pub fn breadcrumb(&self) -> String {
    let card = HomeCardId::Hardware.label(self.lang);
    let title = self.text("title");
    match &self.page {
      Page::Home => join(&[card, title]),
      Page::Search => join(&[card, title, self.text("search")]),
      Page::Printer(name) => join(&[card, title, name]),
    }
  }

  /// The path and the words that the global search finds.
  pub fn search_content(&self) -> (String, Vec<String>) {
    let rows = self.home_rows();
    let words = rows.iter().map(|row| row.label().to_owned()).collect();
    let card = HomeCardId::Hardware.label(self.lang);
    (join(&[card, self.text("title")]), words)
  }

  pub fn draw_in(&mut self, frame: &mut Frame, area: Rect) {
    let rows = self.rows();
    self.menu.normalize(&rows);
    let breadcrumb = self.breadcrumb();
    let hints = hints(
      self.lang,
      &HintContext {
        row: self.menu.selected_kind(&rows),
        can_go_back: true,
        refresh: true,
        ..HintContext::default()
      },
    );
    let body = Screen::new(&self.theme, self.lang, &breadcrumb, &hints)
      .status(self.status.as_ref())
      .draw(frame, area)
      .body;
    let style = MenuStyle {
      icons: AppConfig::icons_enabled(),
    };
    self.area = body;
    draw_menu(frame, body, &self.theme, &rows, &mut self.menu, style);
    if let Some(editor) = &self.editor {
      editor.draw(frame, area, &self.theme, self.text("address_hint"));
    }
    if let Some((state, pending)) = &self.confirmation {
      self.draw_confirmation(frame, area, state, pending);
    }
  }

  fn draw_confirmation(
    &self,
    frame: &mut Frame,
    area: Rect,
    state: &ConfirmState,
    pending: &Pending,
  ) {
    let (title, message, confirm) = match pending {
      Pending::Remove(name) => {
        let message = self.lang.tr_args(
          "control_center.printers.remove_message",
          [("name", name.as_str())],
        );
        let confirm = tr(self.lang, "control_center.remove");
        (self.text("remove"), message, confirm)
      }
      Pending::CancelJob(id) => {
        let title = self.text("cancel_job");
        (title, id.clone(), title)
      }
    };
    draw_confirm(
      frame,
      area,
      &self.theme,
      ConfirmDialog {
        title,
        message: &message,
        confirm,
        cancel: tr(self.lang, "control_center.hint.back"),
        danger: true,
        deadline: None,
      },
      state,
    );
  }
}

/// Takes the result of a job that ended.
fn finished<T>(job: &mut Option<JobHandle<T>>) -> Option<Result<T, String>> {
  let JobState::Finished(result) = job.as_ref()?.try_state() else {
    return None;
  };
  *job = None;
  Some(result)
}

const AUTHORIZATION_CANCELLED: &str = "authorization cancelled";
const AUTHORIZATION_DENIED: &str = "authorization denied";
/// Added by the command that runs the operation as root.
const ERROR_PREFIX: &str = "argvus-control-center: ";

/// Runs an operation through `system-settings`, which asks for the password.
fn run_as_root(operation: &Operation) -> Result<(), String> {
  let executable = std::env::current_exe().map_err(|error| error.to_string())?;
  let (action, arguments) = operation.arguments();
  let request = PrivilegedRequest::new(helper::DOMAIN, action, arguments)?;
  let output = SystemSettingsOperation::new(SystemProcessRunner, executable.to_string_lossy())
    .execute(&request)?;
  match output.status {
    Some(0) => Ok(()),
    Some(126) => Err(AUTHORIZATION_CANCELLED.into()),
    Some(127) => Err(AUTHORIZATION_DENIED.into()),
    _ => {
      let text = terminal_text(String::from_utf8_lossy(&output.stderr).trim());
      Err(text.strip_prefix(ERROR_PREFIX).unwrap_or(&text).to_owned())
    }
  }
}

#[cfg(test)]
mod tests;
