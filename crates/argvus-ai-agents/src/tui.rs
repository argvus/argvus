//! Themed terminal selector for the AI agents.
mod view;

use super::{Agent, matching};
use argvus_i18n::I18n;
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{
  self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
  MouseEventKind,
};
use ratatui::layout::Position;
use std::{
  io::{self, IsTerminal},
  os::unix::process::CommandExt,
  process::{Command, Stdio},
  thread::{self, JoinHandle},
  time::Duration,
};
use view::{Labels, Regions, Target};

/// Agents the selection moves per step of the mouse wheel.
const WHEEL_STEP: isize = 3;
/// How often the theme and the background job are checked without input.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// What the selector does with the chosen agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
  Launch,
  Uninstall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
  Idle,
  /// The user has to confirm the removal of the selected agent.
  Confirming,
  /// The launch or the removal is in progress; input is ignored.
  Running,
  Failed,
}

/// What an input event leaves for the event loop to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Request {
  None,
  Close,
  /// Launch or uninstall the agent with this identifier.
  Run(&'static str),
}

struct State<'a> {
  agents: &'a [Agent],
  mode: Mode,
  query: String,
  /// Positions in `agents` that match the query.
  results: Vec<usize>,
  /// Position of the selection in `results`.
  index: usize,
  /// First result shown by the list.
  scroll: usize,
  status: Status,
}

impl<'a> State<'a> {
  fn new(agents: &'a [Agent], mode: Mode) -> Self {
    Self {
      agents,
      mode,
      query: String::new(),
      results: matching(agents, ""),
      index: 0,
      scroll: 0,
      status: Status::Idle,
    }
  }

  fn selected(&self) -> Option<&'a Agent> {
    self.agents.get(*self.results.get(self.index)?)
  }

  fn select(&mut self, index: usize) {
    self.index = index.min(self.results.len().saturating_sub(1));
  }

  fn move_selection(&mut self, step: isize) {
    self.select(self.index.saturating_add_signed(step));
  }

  /// Edits the query and searches again, keeping the selected agent when it
  /// still matches.
  fn edit_query(&mut self, edit: impl FnOnce(&mut String)) {
    let selected = self.results.get(self.index).copied();
    edit(&mut self.query);
    self.results = matching(self.agents, &self.query);
    self.index = self
      .results
      .iter()
      .position(|agent| Some(*agent) == selected)
      .unwrap_or(0);
  }

  fn paste(&mut self, text: &str) {
    if matches!(self.status, Status::Confirming | Status::Running) {
      return;
    }
    self.status = Status::Idle;
    self.edit_query(|query| {
      query.extend(text.chars().filter(|character| !character.is_control()));
    });
  }

  /// Runs the selected agent. A removal has to be confirmed first.
  fn activate(&mut self) -> Request {
    let Some(agent) = self.selected() else {
      return Request::None;
    };
    if self.mode == Mode::Uninstall && self.status != Status::Confirming {
      self.status = Status::Confirming;
      return Request::None;
    }
    self.status = Status::Running;
    Request::Run(agent.id)
  }

  fn press(&mut self, key: KeyEvent) -> Request {
    match self.status {
      Status::Running => return Request::None,
      Status::Confirming => {
        match key.code {
          KeyCode::Esc => self.status = Status::Idle,
          KeyCode::Enter => return self.activate(),
          _ => {}
        }
        return Request::None;
      }
      Status::Idle | Status::Failed => self.status = Status::Idle,
    }
    match (key.code, key.modifiers) {
      (KeyCode::Esc, _) => return Request::Close,
      (KeyCode::Enter, _) => return self.activate(),
      (KeyCode::Up, _) => self.move_selection(-1),
      (KeyCode::Down, _) => self.move_selection(1),
      (KeyCode::Backspace, _) => self.edit_query(|query| {
        query.pop();
      }),
      (KeyCode::Char(character), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
        self.edit_query(|query| query.push(character));
      }
      _ => {}
    }
    Request::None
  }

  /// Handles the pointer. A click selects a row or runs a button. The list
  /// does not react while a removal waits for its confirmation.
  fn point(&mut self, mouse: MouseEvent, regions: &Regions) -> Request {
    if self.status == Status::Running {
      return Request::None;
    }
    let position = Position::new(mouse.column, mouse.row);
    let is_confirming = self.status == Status::Confirming;
    let is_over_list = !is_confirming && regions.list.contains(position);
    match mouse.kind {
      MouseEventKind::ScrollUp if is_over_list => self.move_selection(-WHEEL_STEP),
      MouseEventKind::ScrollDown if is_over_list => self.move_selection(WHEEL_STEP),
      MouseEventKind::Down(MouseButton::Left) => match regions.target(position) {
        Some(Target::Row(index)) if !is_confirming => {
          self.status = Status::Idle;
          self.select(index);
        }
        Some(Target::Run) => return self.activate(),
        Some(Target::Cancel) => self.status = Status::Idle,
        Some(Target::Row(_)) | None => {}
      },
      _ => {}
    }
    Request::None
  }
}

/// Shows the selector on the current terminal until an agent starts, a removal
/// finishes or the user closes it.
pub(super) fn run(agents: &[Agent], ai: &I18n, uninstall: bool) -> io::Result<()> {
  if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
    return Err(io::Error::other(ai.tr("terminal_error")));
  }
  let mode = if uninstall {
    Mode::Uninstall
  } else {
    Mode::Launch
  };
  let labels = Labels::new(ai, mode);
  let mut state = State::new(agents, mode);
  let mut job = None::<JoinHandle<io::Result<bool>>>;
  let mut theme = argvus_theme::LiveTheme::default();
  let mut regions = Regions::default();
  let mut is_dirty = true;
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    is_dirty |= theme.refresh();
    if let Some(finished) = job.take_if(|job| job.is_finished()) {
      if matches!(finished.join(), Ok(Ok(true))) {
        return Ok(());
      }
      state.status = Status::Failed;
      is_dirty = true;
    }
    if is_dirty {
      terminal
        .terminal_mut()
        .draw(|frame| regions = view::draw(frame, &theme, &state, &labels))?;
      state.scroll = regions.scroll;
      is_dirty = false;
    }
    if !event::poll(POLL_INTERVAL)? {
      continue;
    }
    let request = match event::read()? {
      Event::Key(key) if key.kind == KeyEventKind::Press => state.press(key),
      Event::Mouse(mouse) if mouse.kind != MouseEventKind::Moved => state.point(mouse, &regions),
      Event::Paste(text) => {
        state.paste(&text);
        Request::None
      }
      Event::Resize(_, _) => Request::None,
      _ => continue,
    };
    match request {
      Request::None => {}
      Request::Close => return Ok(()),
      Request::Run(id) => job = Some(thread::spawn(move || run_agent(id, mode))),
    }
    is_dirty = true;
  }
}

/// Starts the agent, or uninstalls it and waits for the result. Returns whether
/// the operation succeeded.
fn run_agent(id: &str, mode: Mode) -> io::Result<bool> {
  let action = match mode {
    Mode::Launch => "launch",
    Mode::Uninstall => "uninstall",
  };
  let mut command = Command::new("argvus-ai");
  command
    .args([action, id])
    .env("ARGVUS_AI_GRAPHICAL", "0")
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
  if mode == Mode::Uninstall {
    return command.status().map(|status| status.success());
  }
  command.env_remove("ARGVUS_APP_WINDOW");
  // SAFETY: setsid is async-signal-safe. The child needs its own
  // session so closing the picker terminal cannot hang it up.
  unsafe {
    command.pre_exec(|| {
      if libc::setsid() == -1 {
        return Err(io::Error::last_os_error());
      }
      Ok(())
    });
  }
  command.spawn().map(|_| true)
}

#[cfg(test)]
mod tests;
