//! The Plan and Build agent: one user turn of model steps and tool calls.
//!
//! `run_turn` talks to the runtime through `ChatBackend`, asks the user
//! through `Approver` and reports progress as `AgentEvent`s. It returns the
//! typed messages the frontend stores: each tool request, its result and
//! the final reply.

pub mod policy;
pub mod shell;
mod strategy;
pub mod tools;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use crate::inference::{Metrics, Model, Options, StreamEvent};
use crate::{Message, Permission, Role, ToolCall, context};
use policy::{Access, ApprovalReason, Decision, Situation};
pub use strategy::{Decoded, Strategy, StrategyCache, instructions};
use tools::{Tool, ToolContext};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Model steps allowed in one turn.
pub const MAX_STEPS: usize = 16;

/// Asks a structured step for one tool call.
const CHOOSE_TOOL_PROMPT: &str = "Choose the appropriate tool for the requested task. Return JSON of the form {\"tool\":\"write\",\"arguments\":{\"path\":\"filename\",\"content\":\"file contents\"}} for file creation. Never prefix a relative filename with a slash. For other operations choose the corresponding tool.";
/// Sent when the model answers in text while implementing a plan.
const SELECT_ACTION_PROMPT: &str = "Select the next actual local operation to implement my request. Return only its JSON object with tool and arguments at top level. Use the exact project-relative path I requested.";
/// Sent when Plan asks for a tool that changes the system.
const PLAN_ONLY_PROMPT: &str =
  "Return the proposed plan in Markdown. This operation is unavailable in Plan mode.";

/// How the tools travel in one request.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToolEncoding<'a> {
  /// No tools; a text protocol call may appear in the reply.
  None,
  /// Native function declarations.
  Native(&'a Value),
  /// A JSON Schema the reply must follow.
  Schema(&'a Value),
}

/// One request to the runtime.
pub struct ChatRequest<'a> {
  pub model: &'a Model,
  pub options: &'a Options,
  pub messages: &'a [Message],
  pub tools: ToolEncoding<'a>,
}

#[derive(Debug)]
pub enum BackendError {
  /// The runtime refused the native tools (HTTP 400 or 422, or a model
  /// without the capability).
  ToolsUnsupported,
  Failed(Error),
}

/// Prompt size of a transcript.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenCount {
  pub tokens: usize,
  /// Counted by the runtime's tokenizer rather than estimated.
  pub exact: bool,
}

/// A local runtime that streams chat replies.
pub trait ChatBackend {
  /// The model accepts native function calls.
  ///
  /// # Errors
  ///
  /// Returns an error when the runtime cannot be queried.
  fn supports_tools(&self, model: &Model) -> Result<bool, Error>;
  /// Prompt tokens of `messages`.
  ///
  /// # Errors
  ///
  /// Returns an error when the runtime cannot count them.
  fn count_tokens(&self, model: &Model, messages: &[Message]) -> Result<TokenCount, Error>;
  /// Stream the reply to `request` until it ends or `canceled` is set.
  ///
  /// # Errors
  ///
  /// `ToolsUnsupported` when the runtime rejects native tools, `Failed`
  /// for any other failure.
  fn stream(
    &self,
    request: &ChatRequest<'_>,
    canceled: &AtomicBool,
    on_event: &mut dyn FnMut(StreamEvent<'_>),
  ) -> Result<(), BackendError>;
}

/// A tool call waiting for the user.
pub struct ApprovalPrompt<'a> {
  pub reason: ApprovalReason,
  pub call: &'a ToolCall,
  /// Working directory where commands run.
  pub project: &'a Path,
  /// The file to overwrite, for `ApprovalReason::OverwriteChanged`.
  pub target: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApprovalReply {
  Approved,
  /// Declined, with the text the model receives as the reason.
  Declined(String),
  /// The turn was canceled while waiting.
  Canceled,
}

/// Asks the user to approve a tool call.
pub trait Approver {
  /// Wait for the user's answer. Implementations return `Canceled` as soon
  /// as `canceled` is set.
  fn ask(&self, prompt: &ApprovalPrompt<'_>, canceled: &AtomicBool) -> ApprovalReply;
}

/// Progress of a turn.
#[derive(Clone, Debug, PartialEq)]
pub enum AgentEvent {
  /// Reply text to show now. Plans stream as they are written; other
  /// replies arrive once the model has decided not to call a tool.
  Text(String),
  Reasoning(String),
  Metrics(Metrics),
  ToolStarted(ToolCall),
  ToolFinished {
    id: String,
    output: String,
    is_error: bool,
  },
  /// The request fits the prompt budget after omitting old turns.
  Context {
    used: usize,
    budget: usize,
    omitted: usize,
    exact: bool,
  },
  Step(usize),
}

/// Why a turn ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
  Answered,
  Canceled,
  /// The user declined a tool call.
  Declined,
  StepLimit,
  /// The latest turn and the system prompt exceed the context.
  ContextFull,
  Failed(String),
}

/// What a turn produced.
#[derive(Clone, Debug, PartialEq)]
pub struct TurnOutcome {
  /// Messages to store after the user's message, in order.
  pub messages: Vec<Message>,
  pub stop: Stop,
}

/// Settings of one turn.
pub struct TurnConfig<'a> {
  pub model: &'a Model,
  pub options: &'a Options,
  /// Build may change the project; otherwise the turn is Plan.
  pub build: bool,
  pub permission: Permission,
  /// Working directory the tools resolve against.
  pub root: &'a Path,
  /// The turn implements a plan and must act through a tool.
  pub require_action: bool,
  pub strategies: &'a mut StrategyCache,
}

/// Run one Plan or Build turn. `messages` is the request transcript: the
/// system instructions, the conversation and the new user message last.
pub fn run_turn(
  backend: &dyn ChatBackend,
  config: TurnConfig<'_>,
  messages: Vec<Message>,
  events: &mut dyn FnMut(AgentEvent),
  approver: &dyn Approver,
  canceled: &AtomicBool,
) -> TurnOutcome {
  let mut turn = Turn::new(config, messages);
  let stop = turn.run(backend, events, approver, canceled);
  turn.finish(stop)
}

/// The reply of one model step.
struct Reply {
  strategy: Strategy,
  answer: String,
  native: Option<ToolCall>,
  /// The reply was shown while it streamed.
  streamed: bool,
}

/// How a tool call leaves the turn.
enum CallEnd {
  Continue,
  Stop(Stop),
}

struct Turn<'a> {
  config: TurnConfig<'a>,
  /// What the model receives, including prompts Ferret adds within the turn.
  transcript: Vec<Message>,
  /// Index of the user message that started the turn.
  current: usize,
  /// Messages to store.
  produced: Vec<Message>,
  /// Reply text already shown.
  visible: String,
  edited_files: bool,
  project_reads: HashMap<PathBuf, String>,
  external_reads: HashMap<PathBuf, String>,
  /// Number used for the next generated call id.
  next_call: usize,
  /// The next step uses the JSON schema to obtain a tool call.
  force_call: bool,
  /// The turn implements a plan and no tool has succeeded yet.
  awaiting_action: bool,
  declarations: Value,
  schema: Value,
}

impl<'a> Turn<'a> {
  fn new(config: TurnConfig<'a>, transcript: Vec<Message>) -> Self {
    let declarations = tools::declarations(config.build);
    let schema = tools::action_schema(&declarations);
    let next_call = transcript
      .iter()
      .map(|message| message.tool_calls.len())
      .sum();
    Self {
      current: transcript.len().saturating_sub(1),
      transcript,
      produced: Vec::new(),
      visible: String::new(),
      edited_files: false,
      project_reads: HashMap::new(),
      external_reads: HashMap::new(),
      next_call,
      force_call: config.require_action,
      awaiting_action: config.require_action,
      declarations,
      schema,
      config,
    }
  }

  fn run(
    &mut self,
    backend: &dyn ChatBackend,
    events: &mut dyn FnMut(AgentEvent),
    approver: &dyn Approver,
    canceled: &AtomicBool,
  ) -> Stop {
    for step in 1..=MAX_STEPS {
      events(AgentEvent::Step(step));
      if self.force_call {
        self
          .transcript
          .push(Message::new(Role::User, CHOOSE_TOOL_PROMPT));
      }
      if canceled.load(Ordering::Relaxed) {
        return Stop::Canceled;
      }
      let reply = match self.request(backend, events, canceled) {
        Ok(reply) => reply,
        Err(stop) => return stop,
      };
      if canceled.load(Ordering::Relaxed) {
        return Stop::Canceled;
      }
      let answer = strip_thinking(reply.answer);
      let decoded = match reply.strategy.decode(&answer, reply.native) {
        Ok(decoded) => decoded,
        Err(error) => return Stop::Failed(error.to_string()),
      };
      if reply.strategy == Strategy::JsonSchema {
        self.force_call = false;
      }
      let call = match decoded {
        Decoded::Answer if self.awaiting_action => {
          self.force_call = true;
          self
            .transcript
            .push(Message::new(Role::User, SELECT_ACTION_PROMPT));
          continue;
        }
        Decoded::Answer => {
          // After editing files the reply is not shown: the tool log already
          // says what changed.
          if !self.edited_files && !reply.streamed && !answer.is_empty() {
            self.visible.push_str(&answer);
            events(AgentEvent::Text(answer));
          }
          return Stop::Answered;
        }
        Decoded::Invalid(reason) => {
          self.retry_invalid(&reason);
          continue;
        }
        Decoded::Call(call) => call,
      };
      let Some(tool) = tools::find(&call.name) else {
        self.retry_invalid(&format!("unknown tool `{}`", call.name));
        continue;
      };
      if let Err(reason) = tool.validate(&call.arguments) {
        self.retry_invalid(&reason);
        continue;
      }
      if let CallEnd::Stop(stop) = self.call_tool(tool, call, events, approver, canceled) {
        return stop;
      }
    }
    Stop::StepLimit
  }

  /// Ask the model for one step, falling back to the text protocol when the
  /// runtime rejects native tools.
  fn request(
    &mut self,
    backend: &dyn ChatBackend,
    events: &mut dyn FnMut(AgentEvent),
    canceled: &AtomicBool,
  ) -> Result<Reply, Stop> {
    let model = self.config.model;
    loop {
      let strategy = if self.force_call {
        Strategy::JsonSchema
      } else {
        self
          .config
          .strategies
          .resolve(backend, model)
          .map_err(|error| Stop::Failed(error.to_string()))?
      };
      self.fit(backend, strategy, events)?;
      let messages = strategy.encode_messages(&self.transcript);
      let request = ChatRequest {
        model,
        options: self.config.options,
        messages: &messages,
        tools: strategy.encoding(&self.declarations, &self.schema),
      };
      let mut reply = Reply {
        strategy,
        answer: String::new(),
        native: None,
        streamed: false,
      };
      // A plan streams as soon as it starts with a heading, unless the model
      // is still thinking.
      let streams_plan = !self.config.build && strategy != Strategy::JsonSchema;
      let visible = &mut self.visible;
      let result = backend.stream(&request, canceled, &mut |event| match event {
        StreamEvent::Text(text) => {
          reply.answer.push_str(text);
          if streams_plan
            && (reply.streamed || reply.answer.trim_start().starts_with("# "))
            && !reply.answer.contains("<think>")
          {
            let chunk = if reply.streamed {
              text.to_owned()
            } else {
              reply.answer.clone()
            };
            visible.push_str(&chunk);
            events(AgentEvent::Text(chunk));
            reply.streamed = true;
          }
        }
        StreamEvent::ToolCall(call) => reply.native = Some(call),
        StreamEvent::Reasoning(text) => events(AgentEvent::Reasoning(text.to_owned())),
        StreamEvent::Metrics(metrics) => events(AgentEvent::Metrics(metrics)),
      });
      match result {
        Ok(()) => return Ok(reply),
        Err(BackendError::ToolsUnsupported) if strategy == Strategy::Native => {
          self.config.strategies.fall_back(model);
        }
        Err(BackendError::ToolsUnsupported) => {
          return Err(Stop::Failed("The runtime rejected the request".into()));
        }
        Err(BackendError::Failed(error)) => return Err(Stop::Failed(error.to_string())),
      }
    }
  }

  /// Drop old turns until the request fits the prompt budget.
  fn fit(
    &mut self,
    backend: &dyn ChatBackend,
    strategy: Strategy,
    events: &mut dyn FnMut(AgentEvent),
  ) -> Result<(), Stop> {
    let model = self.config.model;
    let budget = context::reply_budget(self.config.options, model.backend());
    let mut exact = false;
    let fit = context::fit(
      &mut self.transcript,
      &mut self.current,
      budget,
      |messages| {
        let count = backend.count_tokens(model, &strategy.encode_messages(messages))?;
        exact = count.exact;
        Ok::<_, Error>(count.tokens)
      },
    )
    .map_err(|error| Stop::Failed(error.to_string()))?
    .ok_or(Stop::ContextFull)?;
    events(AgentEvent::Context {
      used: fit.tokens,
      budget,
      omitted: fit.omitted,
      exact,
    });
    Ok(())
  }

  /// Tell the model what was wrong with its call and require a structured
  /// step.
  fn retry_invalid(&mut self, reason: &str) {
    self.transcript.push(Message::new(
      Role::User,
      format!("Invalid tool call: {reason}. Retry using the declared fields."),
    ));
    self.force_call = true;
  }

  /// Approve, run and record one valid tool call.
  fn call_tool(
    &mut self,
    tool: &'static dyn Tool,
    mut call: ToolCall,
    events: &mut dyn FnMut(AgentEvent),
    approver: &dyn Approver,
    canceled: &AtomicBool,
  ) -> CallEnd {
    let TurnConfig {
      build,
      permission,
      root,
      ..
    } = self.config;
    let access = tool.access(&call.arguments);
    if !build && access != Access::Read {
      self
        .transcript
        .push(Message::new(Role::User, PLAN_ONLY_PROMPT));
      return CallEnd::Continue;
    }
    if call.id.is_empty() {
      call.id = format!("call_{}", self.next_call);
    }
    self.next_call += 1;
    // The stored call keeps the model's arguments; execution uses paths
    // relative to the directory they resolve against.
    let mut arguments = call.arguments.clone();
    let (tool_root, external) = if build {
      locate(&mut arguments, root)
    } else {
      (root.to_path_buf(), false)
    };
    let reads = if external {
      &mut self.external_reads
    } else {
      &mut self.project_reads
    };
    let mut context = ToolContext {
      root: &tool_root,
      project: root,
      build,
      permission,
      reads,
      canceled,
    };
    let changed = if build {
      match tool.prepare(&arguments, &mut context) {
        Ok(changed) => changed,
        Err(error) => return CallEnd::Stop(Stop::Failed(error.to_string())),
      }
    } else {
      false
    };
    let command = arguments.get("command").and_then(Value::as_str);
    let decision = policy::decide(&Situation {
      permission,
      build,
      access,
      external,
      changed,
      automatic_network: policy::is_automatic_network(permission, command),
    });
    let approval = match decision {
      Decision::Allow => Ok(()),
      Decision::Deny(_) => {
        self
          .transcript
          .push(Message::new(Role::User, PLAN_ONLY_PROMPT));
        return CallEnd::Continue;
      }
      Decision::Ask(reason) => {
        let target = (reason == ApprovalReason::OverwriteChanged)
          .then(|| arguments.get("path").and_then(Value::as_str))
          .flatten()
          .map(|path| tool_root.join(path));
        let prompt = ApprovalPrompt {
          reason,
          call: &call,
          project: root,
          target,
        };
        match approver.ask(&prompt, canceled) {
          ApprovalReply::Approved => Ok(()),
          ApprovalReply::Declined(reason) => Err(reason),
          ApprovalReply::Canceled => return CallEnd::Stop(Stop::Canceled),
        }
      }
    };
    let declined = approval.is_err();
    events(AgentEvent::ToolStarted(call.clone()));
    let outcome = approval.and_then(|()| {
      tool
        .run(&arguments, &mut context)
        .map_err(|error| error.to_string())
    });
    if outcome.is_ok() {
      self.awaiting_action = false;
      self.edited_files |= access.edits_files();
    } else if self.awaiting_action {
      self.force_call = true;
    }
    let (output, is_error) = match outcome {
      Ok(output) => (output, false),
      Err(reason) => (format!("Tool failed: {reason}"), true),
    };
    let id = call.id.clone();
    let request = Message::tool_request(call);
    let result = Message::tool_result(id.clone(), output.clone(), is_error);
    self.transcript.extend([request.clone(), result.clone()]);
    self.produced.extend([request, result]);
    events(AgentEvent::ToolFinished {
      id,
      output,
      is_error,
    });
    if declined {
      CallEnd::Stop(Stop::Declined)
    } else {
      CallEnd::Continue
    }
  }

  /// The messages to store: the tool exchange and the reply that was
  /// shown. A completed Plan reply that does not end in a question is a plan.
  fn finish(mut self, stop: Stop) -> TurnOutcome {
    if !self.visible.is_empty() {
      let completed = matches!(stop, Stop::Answered | Stop::Declined);
      let role = if completed && !self.config.build && !self.visible.trim_end().ends_with('?') {
        Role::Plan
      } else {
        Role::Assistant
      };
      self.produced.push(Message::new(role, self.visible));
    }
    TurnOutcome {
      messages: self.produced,
      stop,
    }
  }
}

/// Resolve an absolute `path` argument: inside `root` it becomes relative;
/// outside it resolves against `/` and the call is external.
fn locate(arguments: &mut Value, root: &Path) -> (PathBuf, bool) {
  let Some(path) = arguments
    .get("path")
    .and_then(Value::as_str)
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
  else {
    return (root.to_path_buf(), false);
  };
  if let Ok(relative) = path.strip_prefix(root) {
    arguments["path"] = Value::String(relative.to_string_lossy().into_owned());
    return (root.to_path_buf(), false);
  }
  let relative = path.strip_prefix("/").unwrap_or(&path);
  arguments["path"] = Value::String(relative.to_string_lossy().into_owned());
  (PathBuf::from("/"), true)
}

/// Remove `<think>` blocks, including an unterminated one at the end.
fn strip_thinking(mut answer: String) -> String {
  while let Some(start) = answer.find("<think>") {
    let end = answer[start..]
      .find("</think>")
      .map_or(answer.len(), |offset| start + offset + "</think>".len());
    answer.replace_range(start..end, "");
  }
  answer
}
