//! `argvus ferret -p TASK`: one turn without the terminal interface, for
//! scripts and Makefiles. The answer goes to stdout, progress and errors to
//! stderr, and the exit status says whether the turn finished.

use std::collections::HashSet;
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use argvus_ferret::agent::{ApprovalReply, Stop};
use argvus_ferret::{Mode, Permission};

use super::{Chat, stop_error, tool_title, tr};
use crate::exec::{Failure, Outcome};

pub(super) const USAGE: &str = "argvus ferret -p TASK [--agent NAME] [--mode plan|build|chat] [--permission ask|auto|full|read-only] [--model MODEL] [--workspace DIRECTORY]";

/// What the model reads when a call needs an approval nobody can give.
const DECLINED: &str = "Declined: Ferret runs without a user to approve this call. Continue without it, or say what permission the task needs.";
/// How long the loop waits when the worker sent nothing.
const POLL_INTERVAL: Duration = Duration::from_millis(25);

/// A headless run as the command line describes it.
#[derive(Debug, PartialEq)]
pub(super) struct Request {
  task: String,
  agent: Option<String>,
  mode: Mode,
  permission: Permission,
  model: Option<String>,
  workspace: Option<PathBuf>,
}

/// The headless request in `args`, or `None` when they ask for the
/// terminal interface. `-p -` reads the task from stdin.
pub(super) fn parse(args: &[OsString]) -> Result<Option<Request>, Failure> {
  if !args.iter().any(|arg| arg == "-p" || arg == "--prompt") {
    return Ok(None);
  }
  let usage = || Failure::with_code(USAGE, 2);
  let mut request = Request {
    task: String::new(),
    agent: None,
    mode: Mode::Build,
    permission: Permission::Ask,
    model: None,
    workspace: None,
  };
  let mut task = None;
  let mut words = args.iter();
  while let Some(flag) = words.next() {
    let value = words
      .next()
      .and_then(|value| value.to_str())
      .ok_or_else(usage)?
      .to_owned();
    match flag.to_str().ok_or_else(usage)? {
      "-p" | "--prompt" => task = Some(value),
      "--agent" => request.agent = Some(value),
      "--model" => request.model = Some(value),
      "--workspace" => {
        request.workspace = Some(PathBuf::from(value).canonicalize().map_err(Failure::new)?);
      }
      "--mode" => {
        request.mode = match value.as_str() {
          "chat" => Mode::Chat,
          "plan" => Mode::Plan,
          "build" => Mode::Build,
          _ => return Err(usage()),
        };
      }
      "--permission" => {
        request.permission = match value.as_str() {
          "ask" => Permission::Ask,
          "auto" => Permission::Auto,
          "full" => Permission::Full,
          "read-only" => Permission::ReadOnly,
          _ => return Err(usage()),
        };
      }
      _ => return Err(usage()),
    }
  }
  request.task = match task.ok_or_else(usage)? {
    task if task == "-" => {
      let mut text = String::new();
      std::io::stdin()
        .read_to_string(&mut text)
        .map_err(Failure::new)?;
      text
    }
    task => task,
  };
  if request.task.trim().is_empty() {
    return Err(usage());
  }
  Ok(Some(request))
}

/// Run one turn of `request` and print its answer. The conversation is
/// not stored. Calls that would ask the user are declined.
pub(super) fn run(request: Request, origin: &Path) -> Outcome {
  let mut chat = Chat::open(request.workspace, origin)?;
  chat.persist = false;
  chat.conversation.mode = request.mode;
  chat.conversation.permission = request.permission;
  if let Some(agent) = &request.agent {
    chat.select_agent(agent)?;
  }
  let model = request
    .model
    .or_else(|| chat.default_model.clone())
    .ok_or_else(|| Failure::with_code(tr("choose_model"), 2))?;
  chat.send_message(&model, &request.task, None, false)?;
  let mut progress = Progress::default();
  while chat.generation.is_some() {
    if !chat.poll() {
      std::thread::sleep(POLL_INTERVAL);
    }
    progress.report(&chat);
    if let Some(approval) = &chat.approval {
      eprintln!("{}\n{}", approval.prompt, tr("headless_declined"));
      chat.answer(ApprovalReply::Declined(DECLINED.into()));
    }
  }
  progress.report(&chat);
  let (stop, answer) = chat
    .last_turn
    .take()
    .unwrap_or_else(|| (Stop::Failed(tr("disconnected").into()), String::new()));
  let answer = answer.trim();
  if !answer.is_empty() {
    println!("{answer}");
  }
  match stop {
    Stop::Answered => Ok(ExitCode::SUCCESS),
    Stop::Canceled => Err(Failure::new(tr("canceled"))),
    Stop::Stopped => Err(Failure::new(tr("turn_stopped"))),
    stop => Err(Failure::new(stop_error(&stop).unwrap_or_default())),
  }
}

/// What has already been printed to stderr.
#[derive(Default)]
struct Progress {
  calls: HashSet<String>,
  warnings: usize,
  activity: usize,
  /// The model was thinking at the last report.
  thinking: bool,
}

impl Progress {
  /// Print the tool calls, steps of delegated agents and warnings that
  /// arrived since the last report.
  fn report(&mut self, chat: &Chat) {
    for call in chat
      .conversation
      .messages
      .iter()
      .flat_map(|message| &message.tool_calls)
    {
      if self.calls.insert(call.id.clone()) {
        eprintln!("› {}", tool_title(call));
      }
    }
    if chat.activity.len() < self.activity {
      self.activity = 0;
    }
    for step in &chat.activity[self.activity..] {
      eprintln!("  {step}");
    }
    self.activity = chat.activity.len();
    for warning in chat.warnings.iter().skip(self.warnings) {
      eprintln!("{warning}");
    }
    self.warnings = self.warnings.max(chat.warnings.len());
    // The reasoning itself stays out of the output; a note says why the
    // answer has not started yet.
    let thinking = !chat.reasoning.is_empty();
    if thinking && !self.thinking {
      eprintln!("{}", tr("thinking"));
    }
    self.thinking = thinking;
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn arguments(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
  }

  #[test]
  fn without_a_prompt_the_interface_opens() {
    assert_eq!(parse(&arguments(&["--workspace", "/"])).ok(), Some(None));
  }

  #[test]
  fn flags_set_the_agent_mode_and_permission() {
    let request = parse(&arguments(&[
      "-p",
      "review src",
      "--agent",
      "reviewer",
      "--permission",
      "read-only",
      "--mode",
      "plan",
      "--model",
      "qwen3",
    ]))
    .ok()
    .flatten()
    .unwrap();
    assert_eq!(
      request,
      Request {
        task: "review src".into(),
        agent: Some("reviewer".into()),
        mode: Mode::Plan,
        permission: Permission::ReadOnly,
        model: Some("qwen3".into()),
        workspace: None,
      }
    );
  }

  #[test]
  fn invalid_flags_are_usage_errors() {
    for words in [
      &["-p"][..],
      &["-p", " "],
      &["-p", "task", "--permission", "sometimes"],
      &["-p", "task", "--mode", "chatty"],
      &["-p", "task", "--unknown", "x"],
    ] {
      assert!(parse(&arguments(words)).is_err(), "{words:?}");
    }
  }
}
