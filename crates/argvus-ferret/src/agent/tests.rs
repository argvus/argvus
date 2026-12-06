//! `run_turn` against a scripted runtime: no model is needed.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::json;

use super::*;
use crate::inference::Model;

/// One scripted runtime reply.
#[derive(Clone)]
enum Reply {
  Text(&'static str),
  Call(&'static str, Value),
  /// Several native calls in one reply.
  Calls(Vec<(&'static str, Value)>),
  /// The runtime rejects native tools.
  Reject,
}

/// What a request carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sent {
  None,
  Native,
  Schema,
}

struct ScriptedBackend {
  native: bool,
  replies: RefCell<VecDeque<Reply>>,
  requests: RefCell<Vec<(Sent, Vec<Message>)>>,
  /// Token counts requested.
  counts: std::cell::Cell<usize>,
  /// Report the whole prompt as llama-server does, at this many tokens
  /// per estimated token.
  prompt_ratio: Option<f64>,
}

impl ScriptedBackend {
  fn new(native: bool, replies: Vec<Reply>) -> Self {
    Self {
      native,
      replies: RefCell::new(replies.into()),
      requests: RefCell::default(),
      counts: std::cell::Cell::new(0),
      prompt_ratio: None,
    }
  }

  fn sent(&self) -> Vec<Sent> {
    self
      .requests
      .borrow()
      .iter()
      .map(|(sent, _)| *sent)
      .collect()
  }

  fn last_request(&self) -> Vec<Message> {
    self.requests.borrow().last().unwrap().1.clone()
  }
}

impl ChatBackend for ScriptedBackend {
  fn supports_tools(&self, _model: &Model) -> Result<bool, Error> {
    Ok(self.native)
  }

  fn count_tokens(
    &self,
    _model: &Model,
    messages: &[Message],
    tools: ToolEncoding<'_>,
  ) -> Result<TokenCount, Error> {
    self.counts.set(self.counts.get() + 1);
    Ok(TokenCount {
      tokens: estimate(messages, tools),
      exact: false,
    })
  }

  fn stream(
    &self,
    request: &ChatRequest<'_>,
    _canceled: &AtomicBool,
    on_event: &mut dyn FnMut(StreamEvent<'_>),
  ) -> Result<(), BackendError> {
    let sent = match request.tools {
      ToolEncoding::None => Sent::None,
      ToolEncoding::Native(_) => Sent::Native,
      ToolEncoding::Schema(_) => Sent::Schema,
    };
    self
      .requests
      .borrow_mut()
      .push((sent, request.messages.to_vec()));
    let reply = self
      .replies
      .borrow_mut()
      .pop_front()
      .expect("unexpected request");
    match reply {
      Reply::Text(text) => {
        // Stream in two pieces, as a runtime would.
        let middle = text.len() / 2;
        let middle = (0..=middle)
          .rev()
          .find(|index| text.is_char_boundary(*index))
          .unwrap_or(0);
        on_event(StreamEvent::Text(&text[..middle]));
        on_event(StreamEvent::Text(&text[middle..]));
      }
      Reply::Call(name, arguments) => on_event(StreamEvent::ToolCall(ToolCall {
        id: String::new(),
        name: name.into(),
        arguments,
      })),
      Reply::Calls(calls) => {
        for (name, arguments) in calls {
          on_event(StreamEvent::ToolCall(ToolCall {
            id: String::new(),
            name: name.into(),
            arguments,
          }));
        }
      }
      Reply::Reject => return Err(BackendError::ToolsUnsupported),
    }
    if let Some(ratio) = self.prompt_ratio {
      let prompt = (estimate(request.messages, request.tools) as f64 * ratio) as u64;
      on_event(StreamEvent::Metrics(crate::inference::Metrics {
        prompt_tokens: Some(prompt - 10),
        cached_tokens: Some(10),
        ..Default::default()
      }));
    }
    Ok(())
  }
}

/// Answers approvals from a script and records why it was asked.
struct ScriptedApprover {
  replies: RefCell<VecDeque<ApprovalReply>>,
  asked: RefCell<Vec<ApprovalReason>>,
  previews: RefCell<Vec<Option<String>>>,
  /// The delegated agent each approval named.
  agents: RefCell<Vec<Option<String>>>,
}

impl ScriptedApprover {
  fn new(replies: Vec<ApprovalReply>) -> Self {
    Self {
      replies: RefCell::new(replies.into()),
      asked: RefCell::default(),
      previews: RefCell::default(),
      agents: RefCell::default(),
    }
  }
}

impl Approver for ScriptedApprover {
  fn ask(&self, prompt: &ApprovalPrompt<'_>, _canceled: &AtomicBool) -> ApprovalReply {
    self.asked.borrow_mut().push(prompt.reason);
    self.previews.borrow_mut().push(prompt.preview.clone());
    self
      .agents
      .borrow_mut()
      .push(prompt.agent.map(str::to_owned));
    self
      .replies
      .borrow_mut()
      .pop_front()
      .expect("unexpected approval")
  }
}

struct Harness {
  project: tempfile::TempDir,
  model: Model,
  options: Options,
  strategies: StrategyCache,
  grants: Grants,
  hooks: Hooks,
  /// Extension tools offered with Ferret's own.
  tools: Vec<&'static dyn Tool>,
  /// Earlier turns, sent between the guidance and the new request.
  history: Vec<Message>,
}

/// What `read` returns for the harness file `a.txt`.
const ALPHA_PAGE: &str = "   1│ alpha\n[lines 1-1 of 1]";

impl Harness {
  fn new() -> Self {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("a.txt"), "alpha\n").unwrap();
    Self {
      project,
      model: Model::Ollama("scripted".into()),
      options: Options::default(),
      strategies: StrategyCache::new(),
      grants: Grants::new(),
      hooks: Hooks::default(),
      tools: Vec::new(),
      history: Vec::new(),
    }
  }

  fn run(
    &mut self,
    backend: &ScriptedBackend,
    approver: &ScriptedApprover,
    build: bool,
    permission: Permission,
    require_action: bool,
    canceled: &AtomicBool,
  ) -> (TurnOutcome, Vec<AgentEvent>) {
    let mut messages = vec![Message::new(
      Role::System,
      "Project guidance: keep it short.",
    )];
    messages.extend(self.history.iter().cloned());
    messages.push(Message::new(Role::User, "do it"));
    let mut events = Vec::new();
    let profile = profile::built_in(profile::default_name(build)).unwrap();
    let config = TurnConfig {
      model: &self.model,
      options: &self.options,
      build,
      permission,
      root: self.project.path(),
      require_action,
      strategies: &mut self.strategies,
      grants: &mut self.grants,
      profile: &profile,
      delegation: None,
      extensions: Extensions {
        tools: &self.tools,
        hooks: Some(&self.hooks),
      },
    };
    let outcome = run_turn(
      backend,
      config,
      messages,
      &mut |event| events.push(event),
      approver,
      canceled,
    );
    (outcome, events)
  }
}

fn not_canceled() -> AtomicBool {
  AtomicBool::new(false)
}

fn calls(outcome: &TurnOutcome) -> Vec<(String, String)> {
  outcome
    .messages
    .iter()
    .flat_map(|message| &message.tool_calls)
    .map(|call| (call.id.clone(), call.name.clone()))
    .collect()
}

/// The stored results as `(call id, content, is_error)`.
fn results(outcome: &TurnOutcome) -> Vec<(String, String, bool)> {
  outcome
    .messages
    .iter()
    .filter(|message| message.role == Role::Tool)
    .map(|message| {
      (
        message.tool_call_id.clone().unwrap(),
        message.content.clone(),
        message.is_error,
      )
    })
    .collect()
}

#[test]
fn plan_reads_twice_and_streams_the_plan() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("list", json!({"path": "."})),
      Reply::Call("read", json!({"path": "a.txt"})),
      Reply::Text("# Plan\n\n1. Edit a.txt"),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, events) = harness.run(
    &backend,
    &approver,
    false,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert_eq!(
    calls(&outcome),
    [
      ("call_0".into(), "list".into()),
      ("call_1".into(), "read".into())
    ]
  );
  let results: Vec<_> = outcome
    .messages
    .iter()
    .filter(|message| message.role == Role::Tool)
    .map(|message| {
      (
        message.tool_call_id.clone().unwrap(),
        message.content.clone(),
      )
    })
    .collect();
  assert_eq!(
    results,
    [
      ("call_0".into(), "a.txt".into()),
      ("call_1".into(), ALPHA_PAGE.into())
    ]
  );
  let last = outcome.messages.last().unwrap();
  assert_eq!(last.role, Role::Plan);
  assert_eq!(last.content, "# Plan\n\n1. Edit a.txt");
  // The plan streamed as it arrived.
  let texts: Vec<_> = events
    .iter()
    .filter_map(|event| match event {
      AgentEvent::Text(text) => Some(text.as_str()),
      _ => None,
    })
    .collect();
  assert_eq!(texts.concat(), "# Plan\n\n1. Edit a.txt");
  assert!(texts.len() > 1);
  assert_eq!(backend.sent(), [Sent::Native; 3]);
  // The native transcript carries the typed exchange.
  let last_request = backend.last_request();
  assert!(
    last_request
      .iter()
      .any(|message| message.role == Role::Tool)
  );
  assert!(
    last_request
      .iter()
      .filter(|message| message.role != Role::System)
      .all(|message| !message.content.contains("FERRET_TOOL"))
  );
  assert!(approver.asked.borrow().is_empty());
}

#[test]
fn text_protocol_strategy_encodes_the_exchange_as_text() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    false,
    vec![
      Reply::Text(r#"FERRET_TOOL {"tool":"read","path":"a.txt"}"#),
      Reply::Text("It says alpha."),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert_eq!(backend.sent(), [Sent::None, Sent::None]);
  let request = backend.last_request();
  assert!(
    request
      .iter()
      .any(|message| message.role == Role::Assistant && message.content.starts_with("FERRET_TOOL"))
  );
  assert!(request.iter().any(|message| message.role == Role::User
    && message.content
      == format!("<tool_result name=\"read\" id=\"call_0\">\n{ALPHA_PAGE}\n</tool_result>")));
  assert!(request[0].content.contains("FERRET_TOOL"));
  // The stored messages are typed; the text forms stay in the request.
  assert!(
    outcome
      .messages
      .iter()
      .all(|message| !message.content.contains("FERRET_TOOL")
        && !message.content.contains("Local tool result"))
  );
  assert_eq!(calls(&outcome), [("call_0".into(), "read".into())]);
  let last = outcome.messages.last().unwrap();
  assert_eq!(last.role, Role::Assistant);
  assert_eq!(last.content, "It says alpha.");
}

#[test]
fn json_schema_strategy_forces_the_first_action() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Text(r#"{"tool":"write","arguments":{"path":"b.txt","content":"beta"}}"#),
      Reply::Text("Created b.txt."),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, events) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Ask,
    true,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert_eq!(backend.sent(), [Sent::Schema, Sent::Native]);
  assert_eq!(
    std::fs::read_to_string(harness.project.path().join("b.txt")).unwrap(),
    "beta"
  );
  // After editing files the final reply is not shown, as before.
  assert!(
    !events
      .iter()
      .any(|event| matches!(event, AgentEvent::Text(_)))
  );
  assert_eq!(outcome.messages.len(), 2);
  assert_eq!(outcome.messages[1].content, "Created b.txt (1 lines)");
}

#[test]
fn runtime_rejecting_tools_falls_back_to_the_text_protocol() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(true, vec![Reply::Reject, Reply::Text("Hello.")]);
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    false,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert_eq!(backend.sent(), [Sent::Native, Sent::None]);
  // The cache keeps the fallback for the next turn.
  let backend = ScriptedBackend::new(true, vec![Reply::Text("Again.")]);
  harness.run(
    &backend,
    &approver,
    false,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(backend.sent(), [Sent::None]);
}

#[test]
fn invalid_calls_are_answered_and_retried_with_a_structured_step() {
  // Calls that name a tool are answered with an error result; the
  // malformed native JSON keeps its parse error for the model.
  for (reply, reason) in [
    (Reply::Call("read", json!({"path": 1})), "invalid type"),
    (Reply::Call("fly", json!({})), "unknown tool `fly`"),
    (
      Reply::Call("read", json!("{\"path\":")),
      "the arguments are not valid JSON",
    ),
  ] {
    let mut harness = Harness::new();
    let name = match &reply {
      Reply::Call(name, _) => *name,
      _ => unreachable!(),
    };
    let backend = ScriptedBackend::new(
      true,
      vec![
        reply,
        Reply::Text(r#"{"tool":"read","arguments":{"path":"a.txt"}}"#),
        Reply::Text("alpha"),
      ],
    );
    let approver = ScriptedApprover::new(vec![]);
    let (outcome, _) = harness.run(
      &backend,
      &approver,
      true,
      Permission::Ask,
      false,
      &not_canceled(),
    );
    assert_eq!(outcome.stop, Stop::Answered);
    assert_eq!(backend.sent(), [Sent::Native, Sent::Schema, Sent::Native]);
    assert_eq!(
      calls(&outcome),
      [
        ("call_0".into(), name.into()),
        ("call_1".into(), "read".into())
      ]
    );
    let stored = results(&outcome);
    assert!(stored[0].2);
    assert!(
      stored[0].1.starts_with("Invalid tool call: ") && stored[0].1.contains(reason),
      "{}",
      stored[0].1
    );
    assert_eq!(stored[1], ("call_1".into(), ALPHA_PAGE.into(), false));
  }
}

#[test]
fn replies_that_name_no_tool_ask_for_a_structured_retry() {
  for reply in [
    Reply::Text("FERRET_TOOL {broken"),
    Reply::Text("FERRET_TOOL {\"path\":\"a.txt\"}"),
  ] {
    let mut harness = Harness::new();
    let backend = ScriptedBackend::new(
      true,
      vec![
        reply,
        Reply::Text(r#"{"tool":"read","arguments":{"path":"a.txt"}}"#),
        Reply::Text("alpha"),
      ],
    );
    let approver = ScriptedApprover::new(vec![]);
    let (outcome, _) = harness.run(
      &backend,
      &approver,
      true,
      Permission::Ask,
      false,
      &not_canceled(),
    );
    assert_eq!(outcome.stop, Stop::Answered);
    assert_eq!(backend.sent(), [Sent::Native, Sent::Schema, Sent::Native]);
    let requests = backend.requests.borrow();
    assert!(requests[1].1.iter().any(|message| {
      message.role == Role::User
        && message.content.starts_with("Invalid tool call: ")
        && message
          .content
          .ends_with(". Retry using the declared fields.")
    }));
    // The invalid call is not stored.
    assert_eq!(calls(&outcome), [("call_0".into(), "read".into())]);
  }
}

#[test]
fn plan_refuses_changes_without_asking() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("delete", json!({"path": "a.txt"})),
      Reply::Text("Plan?"),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    false,
    Permission::Full,
    false,
    &not_canceled(),
  );
  assert!(harness.project.path().join("a.txt").exists());
  assert_eq!(
    results(&outcome),
    [(
      "call_0".into(),
      "Return the proposed plan in Markdown. This operation is unavailable in Plan mode.".into(),
      true
    )]
  );
  assert!(
    backend
      .last_request()
      .iter()
      .any(|message| message.role == Role::Tool && message.is_error)
  );
  // A reply that ends with a question stays an assistant message.
  assert_eq!(outcome.messages.last().unwrap().role, Role::Assistant);
}

#[test]
fn several_calls_in_one_step_run_in_order_with_their_own_approval() {
  let mut harness = Harness::new();
  std::fs::write(harness.project.path().join("b.txt"), "beta\n").unwrap();
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Calls(vec![
        ("read", json!({"path": "a.txt"})),
        ("delete", json!({"path": "b.txt"})),
        ("list", json!({"path": "."})),
      ]),
      Reply::Text("Done."),
    ],
  );
  let approver = ScriptedApprover::new(vec![ApprovalReply::Approved]);
  let (outcome, events) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert_eq!(*approver.asked.borrow(), [ApprovalReason::Confirm]);
  // One assistant message carries the three calls, then their results.
  assert_eq!(outcome.messages[0].tool_calls.len(), 3);
  assert_eq!(
    results(&outcome),
    [
      ("call_0".into(), ALPHA_PAGE.into(), false),
      ("call_1".into(), "Deleted b.txt".into(), false),
      ("call_2".into(), "a.txt".into(), false),
    ]
  );
  let started = events
    .iter()
    .filter(|event| matches!(event, AgentEvent::ToolStarted(_)))
    .count();
  assert_eq!(started, 3);
  let request = backend.last_request();
  let tools: Vec<_> = request
    .iter()
    .filter(|message| message.role == Role::Tool)
    .collect();
  assert_eq!(tools.len(), 3);
}

#[test]
fn cancel_in_the_middle_of_a_step_answers_the_remaining_calls() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![Reply::Calls(vec![
      ("read", json!({"path": "a.txt"})),
      ("delete", json!({"path": "a.txt"})),
      ("list", json!({"path": "."})),
    ])],
  );
  let approver = ScriptedApprover::new(vec![ApprovalReply::Canceled]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Canceled);
  assert!(harness.project.path().join("a.txt").exists());
  let stored = results(&outcome);
  assert_eq!(stored[0], ("call_0".into(), ALPHA_PAGE.into(), false));
  assert_eq!(stored[1].1, NOT_RUN);
  assert_eq!(stored[2].1, NOT_RUN);
}

#[test]
fn an_invalid_structured_reply_is_retried_instead_of_ending_the_turn() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Text("I will write the file now."),
      Reply::Text(r#"{"tool":"write","arguments":{"path":"b.txt","content":"beta"}}"#),
      Reply::Text("Created."),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Ask,
    true,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert_eq!(backend.sent(), [Sent::Schema, Sent::Schema, Sent::Native]);
  assert!(backend.requests.borrow()[1].1.iter().any(|message| {
    message.role == Role::User && message.content.contains("not the requested JSON object")
  }));
  assert!(harness.project.path().join("b.txt").exists());
}

#[test]
fn declined_approval_tells_the_model_and_the_turn_goes_on() {
  for (reason, expected) in [
    ("keep it", "User declined: keep it"),
    ("  ", "User declined this call."),
  ] {
    let mut harness = Harness::new();
    let backend = ScriptedBackend::new(
      true,
      vec![
        Reply::Call("delete", json!({"path": "a.txt"})),
        Reply::Text("Kept a.txt."),
      ],
    );
    let approver = ScriptedApprover::new(vec![ApprovalReply::Declined(reason.into())]);
    let (outcome, events) = harness.run(
      &backend,
      &approver,
      true,
      Permission::Ask,
      false,
      &not_canceled(),
    );
    assert_eq!(outcome.stop, Stop::Answered);
    assert_eq!(*approver.asked.borrow(), [ApprovalReason::Confirm]);
    assert!(harness.project.path().join("a.txt").exists());
    assert_eq!(
      results(&outcome),
      [("call_0".into(), expected.into(), true)]
    );
    assert_eq!(outcome.messages.last().unwrap().content, "Kept a.txt.");
    assert!(
      events
        .iter()
        .any(|event| matches!(event, AgentEvent::ToolFinished { is_error: true, .. }))
    );
  }
}

#[test]
fn always_allow_skips_later_approvals_of_the_same_tool_and_reason() {
  let mut harness = Harness::new();
  for name in ["b.txt", "c.txt"] {
    std::fs::write(harness.project.path().join(name), name).unwrap();
  }
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("delete", json!({"path": "a.txt"})),
      Reply::Call("delete", json!({"path": "b.txt"})),
      Reply::Text("Removed."),
    ],
  );
  let approver = ScriptedApprover::new(vec![ApprovalReply::AlwaysAllow]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert_eq!(approver.asked.borrow().len(), 1);
  assert!(!harness.project.path().join("b.txt").exists());
  // The grant lasts for the session: the next turn does not ask either,
  // while a command still needs its own approval.
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Calls(vec![
        ("delete", json!({"path": "c.txt"})),
        ("shell", json!({"command": "true", "network": true})),
      ]),
      Reply::Text("Done."),
    ],
  );
  let approver = ScriptedApprover::new(vec![ApprovalReply::Declined(String::new())]);
  harness.run(
    &backend,
    &approver,
    true,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert!(!harness.project.path().join("c.txt").exists());
  assert_eq!(
    *approver.asked.borrow(),
    [ApprovalReason::Command(policy::Access::Network)]
  );
}

#[test]
fn stop_at_an_approval_ends_the_turn_and_answers_the_remaining_calls() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![Reply::Calls(vec![
      ("read", json!({"path": "a.txt"})),
      ("delete", json!({"path": "a.txt"})),
      ("list", json!({"path": "."})),
    ])],
  );
  let approver = ScriptedApprover::new(vec![ApprovalReply::Stop]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Stopped);
  assert!(harness.project.path().join("a.txt").exists());
  let stored = results(&outcome);
  assert_eq!(stored.len(), 3);
  assert_eq!(stored[1].1, "User stopped the turn before this call.");
  assert_eq!(stored[2].1, NOT_RUN);
  assert_eq!(backend.sent().len(), 1);
}

#[test]
fn approved_deletion_runs() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("delete", json!({"path": "a.txt"})),
      Reply::Text("Removed."),
    ],
  );
  let approver = ScriptedApprover::new(vec![ApprovalReply::Approved]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert!(!harness.project.path().join("a.txt").exists());
}

#[test]
fn cancel_during_approval_stops_without_running() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(true, vec![Reply::Call("delete", json!({"path": "a.txt"}))]);
  let approver = ScriptedApprover::new(vec![ApprovalReply::Canceled]);
  let (outcome, events) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Canceled);
  assert!(outcome.messages.is_empty());
  assert!(harness.project.path().join("a.txt").exists());
  assert!(
    !events
      .iter()
      .any(|event| matches!(event, AgentEvent::ToolStarted(_)))
  );
}

#[test]
fn cancel_during_a_command_kills_it_and_ends_the_turn() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![Reply::Call("shell", json!({"command": "sleep 60"}))],
  );
  let approver = ScriptedApprover::new(vec![]);
  let canceled = AtomicBool::new(false);
  let started = std::time::Instant::now();
  let (outcome, _) = std::thread::scope(|scope| {
    scope.spawn(|| {
      std::thread::sleep(Duration::from_millis(200));
      canceled.store(true, Ordering::Relaxed);
    });
    harness.run(
      &backend,
      &approver,
      true,
      Permission::Full,
      false,
      &canceled,
    )
  });
  assert!(started.elapsed() < Duration::from_secs(30));
  assert_eq!(outcome.stop, Stop::Canceled);
  assert_eq!(backend.sent().len(), 1);
  let result = outcome.messages.last().unwrap();
  assert_eq!(result.role, Role::Tool);
  assert!(result.content.contains("signal"));
}

#[test]
fn step_limit_follows_the_settings() {
  let mut harness = Harness::new();
  harness.options.agent.max_steps = Some(3);
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("list", json!({"path": "."})),
      Reply::Call("read", json!({"path": "a.txt"})),
      Reply::Call("search", json!({"path": "a.txt", "query": "alpha"})),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, events) = harness.run(
    &backend,
    &approver,
    false,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::StepLimit(3));
  assert_eq!(backend.sent().len(), 3);
  assert_eq!(calls(&outcome).len(), 3);
  let steps = events
    .iter()
    .filter(|event| matches!(event, AgentEvent::Step(_)))
    .count();
  assert_eq!(steps, 3);
}

#[test]
fn a_third_identical_call_stops_the_turn() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("read", json!({"path": "a.txt"})),
      Reply::Call("list", json!({"path": "."})),
      Reply::Text(r#"FERRET_TOOL {"path":"a.txt","tool":"read"}"#),
      // The same arguments in another key order are the same call.
      Reply::Calls(vec![("grep", json!({"pattern": "x", "path": "a.txt"}))]),
      Reply::Calls(vec![
        ("grep", json!({"path": "a.txt", "pattern": "x"})),
        ("read", json!({"path": "a.txt"})),
      ]),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    false,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Repeated("read".into()));
  assert_eq!(backend.sent().len(), 5);
  let stored = results(&outcome);
  assert_eq!(stored.len(), 6);
  assert_eq!(
    stored[5].1,
    "Not run: this exact call was already made twice in this turn."
  );
  assert_eq!(
    canonical(&json!({"b": [1, {"d": 2, "c": 3}], "a": null})),
    r#"{"a":null,"b":[1,{"c":3,"d":2}]}"#
  );
}

#[test]
fn call_ids_continue_after_earlier_turns() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("read", json!({"path": "a.txt"})),
      Reply::Text("ok"),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let messages = vec![
    Message::new(Role::User, "first"),
    Message::tool_request(ToolCall {
      id: "call_0".into(),
      name: "list".into(),
      arguments: json!({"path": "."}),
    }),
    Message::tool_result("call_0", "a.txt", false),
    Message::new(Role::User, "second"),
  ];
  let planner = profile::built_in(profile::PLANNER).unwrap();
  let config = TurnConfig {
    model: &harness.model,
    options: &harness.options,
    build: false,
    permission: Permission::Ask,
    root: harness.project.path(),
    require_action: false,
    strategies: &mut harness.strategies,
    grants: &mut harness.grants,
    profile: &planner,
    delegation: None,
    extensions: Extensions::default(),
  };
  let outcome = run_turn(
    &backend,
    config,
    messages,
    &mut |_| {},
    &approver,
    &not_canceled(),
  );
  assert_eq!(calls(&outcome), [("call_1".into(), "read".into())]);
}

#[test]
fn absolute_paths_resolve_inside_and_outside_the_project() {
  let root = PathBuf::from("/home/user/project");
  let mut inside = json!({"path": "/home/user/project/src/main.rs"});
  assert_eq!(locate(&mut inside, &root), (root.clone(), false));
  assert_eq!(inside["path"], "src/main.rs");
  let mut outside = json!({"path": "/etc/hosts"});
  assert_eq!(locate(&mut outside, &root), (PathBuf::from("/"), true));
  assert_eq!(outside["path"], "etc/hosts");
  let mut relative = json!({"path": "a.txt"});
  assert_eq!(locate(&mut relative, &root), (root, false));
  assert_eq!(relative["path"], "a.txt");
}

#[test]
fn many_reads_fit_a_small_context_by_eliding_old_results() {
  let mut harness = Harness::new();
  let body = "some project text\n".repeat(90);
  let mut replies = Vec::new();
  for (index, name) in ["f0", "f1", "f2", "f3", "f4", "f5"].into_iter().enumerate() {
    std::fs::write(harness.project.path().join(name), format!("{index}{body}")).unwrap();
    replies.push(Reply::Call("read", json!({"path": name})));
  }
  replies.push(Reply::Text("Done."));
  let backend = ScriptedBackend::new(true, replies);
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, events) = harness.run(
    &backend,
    &approver,
    false,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  let request = backend.last_request();
  let elided = request
    .iter()
    .filter(|message| message.content.starts_with("[tool output elided:"))
    .count();
  assert!(elided > 0);
  assert!(request[request.len() - 1].content.starts_with("   1│ 5"));
  assert!(
    request[1..]
      .iter()
      .all(|message| message.role != Role::System)
  );
  // The stored conversation keeps every result whole.
  assert!(
    results(&outcome)
      .iter()
      .all(|(_, content, _)| content.len() > body.len())
  );
  let budget = context::reply_budget(&harness.options, harness.model.backend());
  assert!(events.iter().all(|event| match event {
    AgentEvent::Context { used, omitted, .. } => *used <= budget && *omitted == 0,
    _ => true,
  }));
}

#[test]
fn reported_prompt_sizes_spare_exact_counts_until_the_context_fills() {
  let reads = |harness: &mut Harness, ratio| {
    let mut replies = Vec::new();
    for name in ["f0", "f1", "f2", "f3"] {
      std::fs::write(harness.project.path().join(name), "text\n".repeat(60)).unwrap();
      replies.push(Reply::Call("read", json!({"path": name})));
    }
    replies.push(Reply::Text("Done."));
    let mut backend = ScriptedBackend::new(true, replies);
    backend.prompt_ratio = ratio;
    let approver = ScriptedApprover::new(vec![]);
    let (outcome, events) = harness.run(
      &backend,
      &approver,
      false,
      Permission::Ask,
      false,
      &not_canceled(),
    );
    assert_eq!(outcome.stop, Stop::Answered, "{events:?}");
    let used: Vec<usize> = events
      .iter()
      .filter_map(|event| match event {
        AgentEvent::Context { used, .. } => Some(*used),
        _ => None,
      })
      .collect();
    (backend.counts.get(), used)
  };
  // Without reported sizes every step is counted.
  let mut harness = Harness::new();
  assert_eq!(reads(&mut harness, None).0, 5);
  // With them, only the first step is; later sizes follow the reports.
  let (counts, used) = reads(&mut harness, Some(0.5));
  assert_eq!(counts, 1);
  assert!(used[1] < used[0], "{used:?}");
  assert!(
    used[1..].windows(2).all(|pair| pair[0] < pair[1]),
    "{used:?}"
  );
  // Near the budget, steps are counted again.
  harness.options.ollama.num_ctx = Some(2600);
  let (counts, _) = reads(&mut harness, Some(1.0));
  assert!(counts > 1, "{counts}");
}

#[test]
fn edits_ask_with_a_diff_in_read_only_and_bad_edits_never_ask() {
  let mut harness = Harness::new();
  let edit = |old: &str| json!({"path": "a.txt", "old_string": old, "new_string": "omega"});
  let backend = ScriptedBackend::new(
    true,
    vec![
      // A text that is not in the file fails before anyone is asked.
      Reply::Call("edit", edit("missing")),
      Reply::Call("edit", edit("alpha")),
      Reply::Text("Done."),
    ],
  );
  let approver = ScriptedApprover::new(vec![ApprovalReply::Approved]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::ReadOnly,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert_eq!(*approver.asked.borrow(), [ApprovalReason::Confirm]);
  let diff = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-alpha\n+omega\n";
  assert_eq!(*approver.previews.borrow(), [Some(diff.to_owned())]);
  let stored = results(&outcome);
  assert!(
    stored[0].1.contains("Current content:\nalpha"),
    "{:?}",
    stored[0]
  );
  assert!(stored[0].2 && !stored[1].2);
  assert_eq!(stored[1].1, format!("Edited a.txt\n{diff}"));
  assert_eq!(
    std::fs::read_to_string(harness.project.path().join("a.txt")).unwrap(),
    "omega\n"
  );
}

#[test]
fn allowlisted_commands_run_without_asking_and_others_still_ask() {
  let mut harness = Harness::new();
  harness.options.shell.shell_allow = Some(vec!["echo".into()]);
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("shell", json!({"command": "echo allowed"})),
      Reply::Call("shell", json!({"command": "echo no; echo chained"})),
      Reply::Text("Done."),
    ],
  );
  let approver = ScriptedApprover::new(vec![ApprovalReply::Declined(String::new())]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::ReadOnly,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert_eq!(
    *approver.asked.borrow(),
    [ApprovalReason::Command(Access::Execute)]
  );
  let stored = results(&outcome);
  assert!(stored[0].1.starts_with("allowed"), "{}", stored[0].1);
  assert_eq!(stored[1].1, "User declined this call.");
}

#[test]
fn every_request_starts_with_one_system_message_in_order() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(true, vec![Reply::Text("Done.")]);
  let approver = ScriptedApprover::new(vec![]);
  let messages = vec![
    Message::new(Role::System, "Project guidance from AGENTS.md:\nUse tabs."),
    Message::new(Role::System, "Answer in French."),
    Message::new(Role::System, "File a.txt\nalpha"),
    Message::new(Role::User, "first"),
    Message::new(Role::Assistant, "ok"),
    Message::new(Role::User, "second"),
  ];
  let coder = profile::built_in(profile::CODER).unwrap();
  let config = TurnConfig {
    model: &harness.model,
    options: &harness.options,
    build: true,
    permission: Permission::Ask,
    root: harness.project.path(),
    require_action: false,
    strategies: &mut harness.strategies,
    grants: &mut harness.grants,
    profile: &coder,
    delegation: None,
    extensions: Extensions::default(),
  };
  run_turn(
    &backend,
    config,
    messages,
    &mut |_| {},
    &approver,
    &not_canceled(),
  );
  let request = backend.last_request();
  assert_eq!(
    request
      .iter()
      .filter(|message| message.role == Role::System)
      .count(),
    1
  );
  assert_eq!(request[0].role, Role::System);
  let system = &request[0].content;
  let position = |text: &str| system.find(text).unwrap();
  assert!(position("coding agent") < position("Use tabs."));
  assert!(position("Use tabs.") < position("Answer in French."));
  assert!(position("Answer in French.") < position("File a.txt"));
  // Native requests leave the tool syntax to the declarations.
  assert!(!system.contains("FERRET_TOOL"));
  assert_eq!(request[1].content, "first");
}

#[test]
fn thinking_blocks_are_removed() {
  assert_eq!(strip_thinking("<think>x</think>Answer".into()), "Answer");
  assert_eq!(strip_thinking("Answer<think>unfinished".into()), "Answer");
}

/// The agents a delegation test offers: `helper` may read, edit and, were
/// it allowed, delegate; `scout` is a Plan agent limited to Read-only.
fn delegation_profiles() -> Vec<Profile> {
  let parse =
    |name: &str, text: &str| profile::parse(name, text, profile::Origin::Project).unwrap();
  vec![
    parse(
      "helper",
      "---\ndescription: Edits files\ntools: [read, edit, delegate]\n---\nYou are the helper.",
    ),
    parse(
      "scout",
      "---\ndescription: Looks around\nmode: plan\npermission: read_only\n---\nYou are the scout.",
    ),
  ]
}

impl Harness {
  /// Run a Build turn of `agent` that may delegate to
  /// [`delegation_profiles`].
  fn run_delegating(
    &mut self,
    backend: &ScriptedBackend,
    approver: &ScriptedApprover,
    permission: Permission,
    agent: &Profile,
  ) -> (TurnOutcome, Vec<AgentEvent>) {
    let profiles = delegation_profiles();
    let settings = |_: &Profile| Ok((Model::Ollama("scripted".into()), Options::default()));
    let messages = vec![
      Message::new(Role::System, "Project guidance: keep it short."),
      Message::new(Role::User, "do it"),
    ];
    let mut events = Vec::new();
    let config = TurnConfig {
      model: &self.model,
      options: &self.options,
      build: true,
      permission,
      root: self.project.path(),
      require_action: false,
      strategies: &mut self.strategies,
      grants: &mut self.grants,
      profile: agent,
      delegation: Some(Delegation {
        profiles: &profiles,
        settings: &settings,
      }),
      extensions: Extensions::default(),
    };
    let outcome = run_turn(
      backend,
      config,
      messages,
      &mut |event| events.push(event),
      approver,
      &not_canceled(),
    );
    (outcome, events)
  }
}

#[test]
fn only_the_planner_proposes_plans() {
  let mut harness = Harness::new();
  let explorer = profile::built_in("explorer").unwrap();
  let backend = ScriptedBackend::new(true, vec![Reply::Text("The parser is in a.txt.")]);
  let approver = ScriptedApprover::new(vec![]);
  let config = TurnConfig {
    model: &harness.model,
    options: &harness.options,
    build: false,
    permission: Permission::Ask,
    root: harness.project.path(),
    require_action: false,
    strategies: &mut harness.strategies,
    grants: &mut harness.grants,
    profile: &explorer,
    delegation: None,
    extensions: Extensions::default(),
  };
  let outcome = run_turn(
    &backend,
    config,
    vec![Message::new(Role::User, "Where is the parser?")],
    &mut |_| {},
    &approver,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  let last = outcome.messages.last().unwrap();
  assert_eq!(last.role, Role::Assistant);
  assert_eq!(last.content, "The parser is in a.txt.");
}

#[test]
fn delegated_agents_start_fresh_and_return_their_answer_and_changed_files() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call(
        "delegate",
        json!({"agent": "helper", "task": "Change alpha to omega in a.txt"}),
      ),
      Reply::Call("read", json!({"path": "a.txt"})),
      Reply::Call(
        "edit",
        json!({"path": "a.txt", "old_string": "alpha", "new_string": "omega"}),
      ),
      Reply::Call("delegate", json!({"agent": "scout", "task": "Look"})),
      Reply::Text("Changed a.txt to omega."),
      Reply::Text("Done."),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let coder = profile::built_in(profile::CODER).unwrap();
  let (outcome, events) = harness.run_delegating(&backend, &approver, Permission::Ask, &coder);
  assert_eq!(outcome.stop, Stop::Answered);
  let requests = backend.requests.borrow();
  // The agent sees its own instructions and the task, nothing of the
  // conversation or the project guidance.
  let first = &requests[1].1;
  assert_eq!(first.len(), 2);
  assert!(first[0].content.contains("You are the helper."));
  assert!(!first[0].content.contains("keep it short"));
  assert_eq!(
    (first[1].role.clone(), first[1].content.as_str()),
    (Role::User, "Change alpha to omega in a.txt")
  );
  // Delegated agents cannot delegate, even when their profile lists it.
  let refusal = &requests[4].1.last().unwrap().content;
  assert!(refusal.contains("`delegate` is not available"), "{refusal}");
  assert_eq!(
    std::fs::read_to_string(harness.project.path().join("a.txt")).unwrap(),
    "omega\n"
  );
  // The caller stores only its own call and the report.
  assert_eq!(calls(&outcome), [("call_0".into(), "delegate".into())]);
  assert_eq!(
    results(&outcome),
    [(
      "call_0".into(),
      "Changed a.txt to omega.\n\nChanged files: a.txt".into(),
      false
    )]
  );
  assert!(events.iter().any(|event| matches!(
    event,
    AgentEvent::Subagent { agent, event }
      if agent == "helper" && matches!(&**event, AgentEvent::ToolStarted(call) if call.name == "edit")
  )));
}

#[test]
fn delegated_agents_never_exceed_the_turn_or_their_profile() {
  let mut harness = Harness::new();
  let long_answer: &'static str = Box::leak("x".repeat(3000).into_boxed_str());
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("delegate", json!({"agent": "scout", "task": "Look"})),
      Reply::Call(
        "edit",
        json!({"path": "a.txt", "old_string": "alpha", "new_string": "omega"}),
      ),
      Reply::Text(long_answer),
      Reply::Call("delegate", json!({"agent": "ghost", "task": "Haunt"})),
      Reply::Call("delegate", json!({"agent": "helper", "task": "Edit a.txt"})),
      Reply::Call("read", json!({"path": "a.txt"})),
      Reply::Call(
        "edit",
        json!({"path": "a.txt", "old_string": "alpha", "new_string": "omega"}),
      ),
      Reply::Text("Edited."),
      Reply::Text("ok"),
    ],
  );
  let approver = ScriptedApprover::new(vec![ApprovalReply::Approved]);
  let coder = profile::built_in(profile::CODER).unwrap();
  let (outcome, _) = harness.run_delegating(&backend, &approver, Permission::ReadOnly, &coder);
  let stored = results(&outcome);
  // The Plan agent cannot change the project although the turn builds; its
  // long answer arrives cut.
  let scout_edit = &backend.requests.borrow()[2].1;
  assert!(
    scout_edit
      .last()
      .unwrap()
      .content
      .contains("unavailable in Plan mode")
  );
  assert!(stored[0].1.starts_with(&"x".repeat(2048)));
  assert!(
    stored[0]
      .1
      .ends_with("[truncated: 952 bytes]\n\nChanged files: none")
  );
  assert!(
    stored[1].1.contains("unknown agent `ghost`"),
    "{}",
    stored[1].1
  );
  assert!(stored[1].2);
  // The session's Read-only permission still asks, under the agent's name.
  assert_eq!(*approver.asked.borrow(), [ApprovalReason::Confirm]);
  assert_eq!(*approver.agents.borrow(), [Some("helper".to_owned())]);
  assert_eq!(stored[2].1, "Edited.\n\nChanged files: a.txt");
}

#[test]
fn agents_use_only_the_tools_of_their_profile() {
  let mut harness = Harness::new();
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("shell", json!({"command": "ls"})),
      Reply::Text("ok"),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let helper = delegation_profiles().remove(0);
  let (outcome, _) = harness.run_delegating(&backend, &approver, Permission::Full, &helper);
  let stored = results(&outcome);
  assert_eq!(
    stored[0].1,
    "Invalid tool call: the tool `shell` is not available here; use one of: read, edit, delegate. Retry using the declared fields."
  );
  assert!(stored[0].2);
  let system = &backend.requests.borrow()[0].1[0].content;
  assert!(system.contains("You are the helper.") && !system.contains("coding agent"));
}

/// An extension tool, as an MCP server provides one, that echoes its text.
struct Echo;

impl Tool for Echo {
  fn name(&self) -> &str {
    "mcp__demo__echo"
  }
  fn description(&self) -> &str {
    "Echo the text."
  }
  fn parameters(&self) -> Value {
    json!({"type":"object","properties":{"text":{"type":"string"}},"required":["text"]})
  }
  fn build_only(&self) -> bool {
    false
  }
  fn access(&self, _arguments: &Value) -> Access {
    Access::Read
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    arguments
      .get("text")
      .and_then(Value::as_str)
      .map(drop)
      .ok_or_else(|| "text is required".into())
  }
  fn run(&self, arguments: &Value, _context: &mut ToolContext<'_>) -> std::io::Result<String> {
    Ok(format!(
      "echo {}",
      arguments["text"].as_str().unwrap_or_default()
    ))
  }
}

static ECHO: Echo = Echo;

#[test]
fn extension_tools_are_offered_and_run_like_ferret_tools() {
  let mut harness = Harness::new();
  harness.tools.push(&ECHO);
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("mcp__demo__echo", json!({"text": "hi"})),
      Reply::Text("Done."),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    false,
    Permission::Ask,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  assert_eq!(results(&outcome)[0].1, "echo hi");
  // Plan offers the extension tool because it only reads.
  let toolset = Toolset::new(false, |_| true, Vec::new(), &harness.tools);
  assert!(toolset.names().contains(&"mcp__demo__echo"));
  assert_eq!(
    check_arguments(&ECHO, &json!({})),
    Err("text is required".to_owned())
  );
}

#[test]
fn profiles_allow_extension_tools_by_prefix() {
  let profile = |tools: &[&str]| Profile {
    tools: Some(tools.iter().map(|tool| tool.to_string()).collect()),
    ..profile::built_in(profile::CODER).unwrap()
  };
  assert!(profile(&["mcp__"]).allows("mcp__demo__echo"));
  assert!(profile(&["mcp__demo__"]).allows("mcp__demo__echo"));
  assert!(!profile(&["mcp__other__"]).allows("mcp__demo__echo"));
  assert!(!profile(&["mcp"]).allows("mcp__demo__echo"));
  assert!(profile(&["mcp__demo__echo"]).allows("mcp__demo__echo"));
}

#[test]
fn post_edit_hooks_run_after_a_change_and_their_result_reaches_the_model() {
  let mut harness = Harness::new();
  harness.hooks.post_edit = vec!["printf hooked > {path}".into()];
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("write", json!({"path": "b.txt", "content": "raw"})),
      Reply::Text("Done."),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Full,
    false,
    &not_canceled(),
  );
  assert_eq!(outcome.stop, Stop::Answered);
  let written = std::fs::read_to_string(harness.project.path().join("b.txt")).unwrap();
  assert_eq!(written, "hooked");
  let output = &results(&outcome)[0].1;
  assert!(
    output.contains("Hook `printf hooked > 'b.txt'` passed."),
    "{output}"
  );
}

#[test]
fn hooks_ask_like_commands_and_a_declined_hook_is_reported() {
  let mut harness = Harness::new();
  harness.hooks.post_edit = vec!["true".into()];
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("write", json!({"path": "b.txt", "content": "raw"})),
      Reply::Text("Done."),
    ],
  );
  let approver = ScriptedApprover::new(vec![
    ApprovalReply::Approved,
    ApprovalReply::Declined(String::new()),
  ]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::ReadOnly,
    false,
    &not_canceled(),
  );
  assert_eq!(
    *approver.asked.borrow(),
    [
      ApprovalReason::Confirm,
      ApprovalReason::Command(Access::Execute)
    ]
  );
  assert_eq!(*approver.agents.borrow(), [None, Some(HOOK.to_owned())]);
  let output = &results(&outcome)[0].1;
  assert!(
    output.ends_with("Hook `true` failed:\nThe user declined the hook."),
    "{output}"
  );
}

#[test]
fn a_failing_pre_shell_hook_blocks_the_command() {
  let mut harness = Harness::new();
  harness.hooks.pre_shell = vec!["case {command} in *touch*) exit 1 ;; esac".into()];
  let backend = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("shell", json!({"command": "touch c.txt"})),
      Reply::Text("Done."),
    ],
  );
  let approver = ScriptedApprover::new(vec![]);
  let (outcome, _) = harness.run(
    &backend,
    &approver,
    true,
    Permission::Full,
    false,
    &not_canceled(),
  );
  let stored = results(&outcome);
  assert!(stored[0].2);
  assert!(
    stored[0].1.starts_with("Blocked by the project hook"),
    "{}",
    stored[0].1
  );
  assert!(!harness.project.path().join("c.txt").exists());
}

#[test]
fn a_file_written_in_an_earlier_turn_is_filled_without_a_read() {
  let mut harness = Harness::new();
  let create = ScriptedBackend::new(
    true,
    vec![
      Reply::Call("write", json!({"path": "canin.txt", "content": ""})),
      Reply::Text("Created."),
    ],
  );
  let approver = ScriptedApprover::new(Vec::new());
  let (first, _) = harness.run(
    &create,
    &approver,
    true,
    Permission::Auto,
    false,
    &not_canceled(),
  );
  assert_eq!(first.stop, Stop::Answered);
  harness
    .history
    .push(Message::new(Role::User, "create canin.txt"));
  harness.history.extend(first.messages);
  // The second turn fills the empty file it wrote, as a small model tries.
  let fill = ScriptedBackend::new(
    true,
    vec![
      Reply::Call(
        "edit",
        json!({"path": "canin.txt", "old_string": "", "new_string": "william"}),
      ),
      Reply::Text("Done."),
    ],
  );
  let (second, _) = harness.run(
    &fill,
    &approver,
    true,
    Permission::Auto,
    false,
    &not_canceled(),
  );
  assert_eq!(second.stop, Stop::Answered);
  assert!(!results(&second)[0].2, "{:?}", results(&second));
  assert_eq!(
    std::fs::read_to_string(harness.project.path().join("canin.txt")).unwrap(),
    "william"
  );
}
