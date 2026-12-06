//! The Plan and Build agent: one user turn of model steps and tool calls.
//!
//! `run_turn` talks to the runtime through `ChatBackend`, asks the user
//! through `Approver` and reports progress as `AgentEvent`s. It returns the
//! typed messages the frontend stores: each tool request, its result and
//! the final reply.

pub mod hooks;
pub mod policy;
pub mod profile;
pub mod shell;
mod strategy;
pub mod tools;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

use crate::inference::{Metrics, Model, Options, StreamEvent};
use crate::{Message, Permission, Role, ToolCall, context};
use hooks::Hooks;
use policy::{Access, ApprovalReason, Decision, Situation};
use profile::Profile;
use strategy::instructions;
pub use strategy::{Decoded, Strategy, StrategyCache};
use tools::{Tool, ToolContext, Toolset};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Identical calls in one turn after which the turn stops.
const REPEAT_LIMIT: usize = 3;
/// Quarters of the prompt budget below which a calibrated estimate is
/// trusted instead of an exact count.
const CALIBRATED_SHARE: usize = 3;

/// Asks a structured step for one tool call.
const CHOOSE_TOOL_PROMPT: &str = "Choose the appropriate tool for the requested task. Return JSON of the form {\"tool\":\"write\",\"arguments\":{\"path\":\"filename\",\"content\":\"file contents\"}} for file creation. Never prefix a relative filename with a slash. For other operations choose the corresponding tool.";
/// Sent when the model answers in text while implementing a plan.
const SELECT_ACTION_PROMPT: &str = "Select the next actual local operation to implement my request. Return only its JSON object with tool and arguments at top level. Use the exact project-relative path I requested.";
/// The result of a Plan call to a tool that changes the system.
const PLAN_ONLY_PROMPT: &str =
  "Return the proposed plan in Markdown. This operation is unavailable in Plan mode.";
/// The result of a call that came after the turn stopped.
const NOT_RUN: &str = "Not run: the turn stopped before this call.";
/// Bytes of a delegated agent's answer returned to the caller.
const SUMMARY_LIMIT: usize = 2048;
/// The name hooks ask approval under, and the tool their grants use.
pub const HOOK: &str = "hook";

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
  /// Prompt tokens of `messages` sent with `tools`.
  ///
  /// # Errors
  ///
  /// Returns an error when the runtime cannot count them.
  fn count_tokens(
    &self,
    model: &Model,
    messages: &[Message],
    tools: ToolEncoding<'_>,
  ) -> Result<TokenCount, Error>;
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
  /// The file change as a unified diff, for edits and rewrites.
  pub preview: Option<String>,
  /// The delegated agent that made the call; `None` for the agent the user
  /// talks to.
  pub agent: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApprovalReply {
  Approved,
  /// Approve this call and every later call of the same tool for the same
  /// reason in this session.
  AlwaysAllow,
  /// Declined with an optional reason; the model reads it and the turn
  /// goes on.
  Declined(String),
  /// Decline and end the turn.
  Stop,
  /// The turn was canceled while waiting.
  Canceled,
}

/// A tool the user allowed for one approval reason during the session.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Grant {
  pub tool: String,
  pub reason: ApprovalReason,
}

/// Approvals the user granted with `ApprovalReply::AlwaysAllow`.
pub type Grants = std::collections::HashSet<Grant>;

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
  /// Progress of the agent a `delegate` call runs.
  Subagent {
    agent: String,
    event: Box<AgentEvent>,
  },
}

/// Why a turn ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
  Answered,
  Canceled,
  /// The user stopped the turn at an approval.
  Stopped,
  /// The model used every step the settings allow.
  StepLimit(u32),
  /// The model requested the same call, with the same arguments, a third
  /// time; the value is the tool name.
  Repeated(String),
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
  /// The model's last answer, also when it was not shown because the turn
  /// edited files.
  pub answer: String,
}

/// What a turn needs to hand tasks to other agents.
#[derive(Clone, Copy)]
pub struct Delegation<'a> {
  /// The agents the model may name.
  pub profiles: &'a [Profile],
  /// The model and settings an agent runs with, before its own step limit
  /// and temperature apply.
  pub settings: &'a AgentSettings<'a>,
}

/// The model and settings of an agent, or why it cannot run.
pub type AgentSettings<'a> = dyn Fn(&Profile) -> Result<(Model, Options), String> + 'a;

/// What the frontend adds to Ferret's own tools.
#[derive(Clone, Copy, Default)]
pub struct Extensions<'a> {
  /// Tools offered after Ferret's own, such as MCP tools. Their names
  /// contain [`tools::EXTENSION_SEPARATOR`].
  pub tools: &'a [&'a dyn Tool],
  /// Commands the project runs around tool calls.
  pub hooks: Option<&'a Hooks>,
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
  /// Approvals granted for the session; `AlwaysAllow` adds to them.
  pub grants: &'a mut Grants,
  /// The agent: its prompt and the tools it may use. The caller applies
  /// its mode, permission and limits to the fields above.
  pub profile: &'a Profile,
  /// `None` keeps the turn from delegating, as in a delegated agent.
  pub delegation: Option<Delegation<'a>>,
  /// Extension tools and project hooks; delegated agents receive them too.
  pub extensions: Extensions<'a>,
}

/// Run one Plan or Build turn. `messages` is the request transcript: the
/// conversation with the new user message last. Its system messages, such as
/// project guidance, `/system` text and file references, are joined in
/// order after Ferret's instructions into the single system message every
/// request starts with.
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
  native: Vec<ToolCall>,
  /// The reply was shown while it streamed.
  streamed: bool,
}

/// What became of one tool call.
enum Called {
  /// The model receives `output`; the turn goes on.
  Result { output: String, is_error: bool },
  /// The model receives `output` and the turn ends with `stop`.
  Last { output: String, stop: Stop },
  /// The call did not run and the turn ends.
  Interrupted(Stop),
}

struct Turn<'a> {
  config: TurnConfig<'a>,
  /// System texts of the transcript, joined after Ferret's instructions.
  system: Vec<String>,
  /// What the model receives after the system message, including prompts
  /// Ferret adds within the turn.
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
  /// `ToolStarted` was sent for the call being handled.
  announced: bool,
  /// How often each call, by tool and canonical arguments, was requested.
  calls_seen: HashMap<String, usize>,
  /// Prompt tokens the runtime reported per estimated token in the last
  /// request, when it reports the whole prompt.
  calibration: Option<f64>,
  toolset: Toolset<'a>,
  declarations: Value,
  schema: Value,
  /// The model's last answer.
  answer: String,
}

impl<'a> Turn<'a> {
  fn new(config: TurnConfig<'a>, messages: Vec<Message>) -> Self {
    let agents = config
      .delegation
      .map(|delegation| {
        delegation
          .profiles
          .iter()
          .map(|profile| (profile.name.clone(), profile.description.clone()))
          .collect()
      })
      .unwrap_or_default();
    let toolset = Toolset::new(
      config.build,
      |tool| config.profile.allows(tool),
      agents,
      config.extensions.tools,
    );
    let declarations = toolset.declarations();
    let schema = tools::action_schema(&declarations);
    let next_call = messages
      .iter()
      .map(|message| message.tool_calls.len())
      .sum();
    // Files earlier turns wrote stay known while they are unchanged.
    let project_reads = tools::known_files(&messages, config.root);
    let (system, transcript): (Vec<_>, Vec<_>) = messages
      .into_iter()
      .partition(|message| message.role == Role::System);
    Self {
      system: system
        .into_iter()
        .map(|message| message.content)
        .filter(|content| !content.trim().is_empty())
        .collect(),
      current: transcript.len().saturating_sub(1),
      transcript,
      produced: Vec::new(),
      visible: String::new(),
      edited_files: false,
      project_reads,
      external_reads: HashMap::new(),
      next_call,
      force_call: config.require_action,
      awaiting_action: config.require_action,
      announced: false,
      calls_seen: HashMap::new(),
      calibration: None,
      toolset,
      declarations,
      schema,
      answer: String::new(),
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
    let limit = self.config.options.max_steps();
    for step in 1..=limit as usize {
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
      let decoded = reply.strategy.decode(&answer, reply.native);
      if reply.strategy == Strategy::JsonSchema {
        self.force_call = false;
      }
      let calls = match decoded {
        Decoded::Answer if self.awaiting_action => {
          self.force_call = true;
          self
            .transcript
            .push(Message::new(Role::User, SELECT_ACTION_PROMPT));
          continue;
        }
        Decoded::Answer => {
          self.answer.clone_from(&answer);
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
        Decoded::Calls(calls) => calls,
      };
      if let Some(stop) = self.run_calls(calls, backend, events, approver, canceled) {
        return stop;
      }
    }
    Stop::StepLimit(limit)
  }

  /// Run the calls of one step in order, each with its own approval, and
  /// record every call with its result. A call that cannot run is answered
  /// with an error the model can act on. Calls after a stop are answered as
  /// not run, unless none of the step's calls ran, in which case the step
  /// leaves no trace.
  fn run_calls(
    &mut self,
    calls: Vec<ToolCall>,
    backend: &dyn ChatBackend,
    events: &mut dyn FnMut(AgentEvent),
    approver: &dyn Approver,
    canceled: &AtomicBool,
  ) -> Option<Stop> {
    let mut requested = Vec::with_capacity(calls.len());
    let mut results = Vec::with_capacity(calls.len());
    let mut stop = None;
    let mut any_valid = false;
    for mut call in calls {
      if call.id.is_empty() {
        call.id = format!("call_{}", self.next_call);
      }
      self.next_call += 1;
      self.announced = false;
      let (output, is_error) = if stop.is_some() {
        (NOT_RUN.to_owned(), true)
      } else if self.repeats(&call) {
        stop = Some(Stop::Repeated(call.name.clone()));
        (
          "Not run: this exact call was already made twice in this turn.".to_owned(),
          true,
        )
      } else {
        any_valid |= self.is_valid(&call);
        match self.call_tool(&call, backend, events, approver, canceled) {
          Called::Result { output, is_error } => (output, is_error),
          Called::Last { output, stop: end } => {
            stop = Some(end);
            (output, true)
          }
          Called::Interrupted(end) if results.is_empty() => return Some(end),
          Called::Interrupted(end) => {
            stop = Some(end);
            (NOT_RUN.to_owned(), true)
          }
        }
      };
      if stop.is_none() && canceled.load(Ordering::Relaxed) {
        stop = Some(Stop::Canceled);
      }
      let result = Message::tool_result(call.id.clone(), output.clone(), is_error);
      if !self.announced {
        events(AgentEvent::ToolStarted(call.clone()));
      }
      events(AgentEvent::ToolFinished {
        id: call.id.clone(),
        output,
        is_error,
      });
      requested.push(call);
      results.push(result);
    }
    if !any_valid {
      self.force_call = true;
    }
    let request = Message {
      tool_calls: requested,
      ..Message::new(Role::Assistant, "")
    };
    self.transcript.push(request.clone());
    self.transcript.extend(results.iter().cloned());
    self.produced.push(request);
    self.produced.extend(results);
    stop
  }

  /// Count the call and report whether it reached the repeat limit. Calls
  /// are equal when the tool and the arguments match, whatever the key
  /// order.
  fn repeats(&mut self, call: &ToolCall) -> bool {
    let signature = format!("{}\n{}", call.name, canonical(&call.arguments));
    let count = self.calls_seen.entry(signature).or_default();
    *count += 1;
    *count >= REPEAT_LIMIT
  }

  /// The call names a known tool with arguments that match its fields. A
  /// tool the turn does not offer still counts: the model reads why it
  /// cannot use it and needs no structured retry.
  fn is_valid(&self, call: &ToolCall) -> bool {
    self
      .toolset
      .known(&call.name)
      .is_some_and(|tool| check_arguments(tool, &call.arguments).is_ok())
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
      let messages = encode(&self.system_message(strategy), strategy, &self.transcript);
      let request = ChatRequest {
        model,
        options: self.config.options,
        messages: &messages,
        tools: strategy.encoding(&self.declarations, &self.schema),
      };
      let mut reply = Reply {
        strategy,
        answer: String::new(),
        native: Vec::new(),
        streamed: false,
      };
      // A plan streams as soon as it starts with a heading, unless the model
      // is still thinking.
      let streams_plan = !self.config.build && strategy != Strategy::JsonSchema;
      let estimated = estimate(&messages, request.tools);
      let mut measured = None;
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
        StreamEvent::ToolCall(call) => reply.native.push(call),
        StreamEvent::Reasoning(text) => events(AgentEvent::Reasoning(text.to_owned())),
        StreamEvent::Metrics(metrics) => {
          // Only llama-server reports the cached part, and so the whole
          // prompt.
          if let (Some(prompt), Some(cached)) = (metrics.prompt_tokens, metrics.cached_tokens) {
            measured = Some(prompt + cached);
          }
          events(AgentEvent::Metrics(metrics));
        }
      });
      match result {
        Ok(()) => {
          if let Some(measured) = measured {
            let ratio = measured as f64 / estimated.max(1) as f64;
            self.calibration = Some(ratio.clamp(0.05, 4.0));
          }
          return Ok(reply);
        }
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

  /// Elide old tool results, then drop old turns, until the request and
  /// its tools fit the prompt budget. Once the runtime has reported a
  /// prompt size, the estimate scaled by it stands in for an exact count
  /// while it stays well below the budget.
  fn fit(
    &mut self,
    backend: &dyn ChatBackend,
    strategy: Strategy,
    events: &mut dyn FnMut(AgentEvent),
  ) -> Result<(), Stop> {
    let model = self.config.model;
    let budget = context::reply_budget(self.config.options, model.backend());
    let system = self.system_message(strategy);
    let tools = strategy.encoding(&self.declarations, &self.schema);
    let calibration = self.calibration;
    let mut exact = false;
    let fit = context::fit(
      &mut self.transcript,
      &mut self.current,
      budget,
      |messages| {
        let messages = encode(&system, strategy, messages);
        if let Some(ratio) = calibration {
          let projected = (estimate(&messages, tools) as f64 * ratio).ceil() as usize;
          if projected < budget * CALIBRATED_SHARE / 4 {
            exact = false;
            return Ok(projected);
          }
        }
        let count = backend.count_tokens(model, &messages, tools)?;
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

  /// The one system message of a request: Ferret's instructions for the
  /// strategy, then the system texts of the transcript in order.
  fn system_message(&self, strategy: Strategy) -> Message {
    let mut sections = vec![instructions(
      &self.config.profile.prompt,
      &self.toolset,
      strategy,
    )];
    sections.extend(self.system.iter().cloned());
    Message::new(Role::System, sections.join("\n\n"))
  }

  /// Tell the model what was wrong with a reply that names no tool and
  /// require a structured step.
  fn retry_invalid(&mut self, reason: &str) {
    self
      .transcript
      .push(Message::new(Role::User, invalid_call(reason)));
    self.force_call = true;
  }

  /// Check, approve and run one tool call.
  fn call_tool(
    &mut self,
    call: &ToolCall,
    backend: &dyn ChatBackend,
    events: &mut dyn FnMut(AgentEvent),
    approver: &dyn Approver,
    canceled: &AtomicBool,
  ) -> Called {
    let failure = |output: String| Called::Result {
      output,
      is_error: true,
    };
    let Some(tool) = self.toolset.find(&call.name) else {
      return failure(match self.toolset.known(&call.name) {
        // Plan answers changes with its own rule, whatever the agent.
        Some(tool) if !self.config.build && tool.build_only() => PLAN_ONLY_PROMPT.into(),
        Some(_) => invalid_call(&format!(
          "the tool `{}` is not available here; use one of: {}",
          call.name,
          self.toolset.names().join(", ")
        )),
        None => invalid_call(&format!("unknown tool `{}`", call.name)),
      });
    };
    if let Err(reason) = check_arguments(tool, &call.arguments) {
      return failure(invalid_call(&reason));
    }
    if call.name == profile::DELEGATE {
      return self.delegate(call, backend, events, approver, canceled);
    }
    let TurnConfig {
      build,
      permission,
      root,
      ..
    } = self.config;
    let access = tool.access(&call.arguments);
    if !build && access != Access::Read {
      return failure(PLAN_ONLY_PROMPT.into());
    }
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
    let options: &'a Options = self.config.options;
    let shell = &options.shell;
    let mut context = ToolContext {
      root: &tool_root,
      project: root,
      build,
      permission,
      reads,
      ro_binds: shell.ro_binds.as_deref().unwrap_or_default(),
      canceled,
    };
    let tools::Prepared { changed, preview } = if build {
      match tool.prepare(&arguments, &mut context) {
        Ok(prepared) => prepared,
        Err(error) => return failure(format!("Tool failed: {error}")),
      }
    } else {
      tools::Prepared::default()
    };
    let allow = shell.shell_allow.as_deref().unwrap_or_default();
    let allowed = arguments
      .get("command")
      .and_then(Value::as_str)
      .is_some_and(|command| policy::is_allowed(command, allow));
    let decision = policy::decide(&Situation {
      permission,
      build,
      access,
      external,
      changed,
      allowed,
    });
    match decision {
      Decision::Allow => {}
      Decision::Deny(_) => return failure(PLAN_ONLY_PROMPT.into()),
      Decision::Ask(reason) => {
        let grant = Grant {
          tool: call.name.clone(),
          reason,
        };
        if !self.config.grants.contains(&grant) {
          let target = (reason == ApprovalReason::OverwriteChanged)
            .then(|| arguments.get("path").and_then(Value::as_str))
            .flatten()
            .map(|path| tool_root.join(path));
          let prompt = ApprovalPrompt {
            reason,
            call,
            project: root,
            target,
            preview,
            agent: None,
          };
          match approver.ask(&prompt, canceled) {
            ApprovalReply::Approved => {}
            ApprovalReply::AlwaysAllow => {
              self.config.grants.insert(grant);
            }
            ApprovalReply::Declined(reason) => {
              if self.awaiting_action {
                self.force_call = true;
              }
              let reason = reason.trim();
              return failure(if reason.is_empty() {
                "User declined this call.".into()
              } else {
                format!("User declined: {reason}")
              });
            }
            ApprovalReply::Stop => {
              return Called::Last {
                output: "User stopped the turn before this call.".into(),
                stop: Stop::Stopped,
              };
            }
            ApprovalReply::Canceled => return Called::Interrupted(Stop::Canceled),
          }
        }
      }
    }
    let hooks = self.config.extensions.hooks.filter(|_| build);
    let mut hook_run = HookRun {
      permission,
      root,
      options,
      grants: &mut *self.config.grants,
      approver,
      canceled,
    };
    if let (Some(hooks), Some(command)) = (hooks, arguments.get("command").and_then(Value::as_str))
      && tool.name() == "shell"
    {
      for hook in &hooks.pre_shell {
        let hook = hooks::expand(hook, "{command}", command);
        if let Err(output) = hook_run.run(&hook) {
          return failure(tools::bounded(format!(
            "Blocked by the project hook `{hook}`:\n{output}"
          )));
        }
      }
    }
    events(AgentEvent::ToolStarted(call.clone()));
    self.announced = true;
    let result = tool.run(&arguments, &mut context);
    match result {
      Ok(mut output) => {
        self.awaiting_action = false;
        self.edited_files |= access.edits_files();
        if let (Some(hooks), Some(path)) = (hooks, arguments.get("path").and_then(Value::as_str))
          && access.edits_files()
          && !external
        {
          for hook in &hooks.post_edit {
            let hook = hooks::expand(hook, "{path}", path);
            match hook_run.run(&hook) {
              Ok(_) => output.push_str(&format!("\n\nHook `{hook}` passed.")),
              Err(failed) => output.push_str(&format!("\n\nHook `{hook}` failed:\n{failed}")),
            }
          }
          // A hook may have rewritten the file, as a formatter does: what
          // the model saw is what the file holds now.
          let key = tools::clean(Path::new(path));
          if let std::collections::hash_map::Entry::Occupied(mut seen) =
            self.project_reads.entry(key)
          {
            match std::fs::read_to_string(root.join(path)) {
              Ok(text) => {
                seen.insert(text);
              }
              Err(_) => {
                seen.remove();
              }
            }
          }
        }
        Called::Result {
          output: tools::bounded(output),
          is_error: false,
        }
      }
      Err(error) => {
        if self.awaiting_action {
          self.force_call = true;
        }
        failure(tools::bounded(format!("Tool failed: {error}")))
      }
    }
  }

  /// Run a `delegate` call: the named agent works on the task in a fresh
  /// context, with only its profile and the task, never beyond this turn's
  /// mode and permission and without `delegate`. Its progress arrives as
  /// `AgentEvent::Subagent` and its calls ask under its name; the caller
  /// receives its answer, cut to [`SUMMARY_LIMIT`], and the files it
  /// changed.
  fn delegate(
    &mut self,
    call: &ToolCall,
    backend: &dyn ChatBackend,
    events: &mut dyn FnMut(AgentEvent),
    approver: &dyn Approver,
    canceled: &AtomicBool,
  ) -> Called {
    let failure = |output: String| Called::Result {
      output,
      is_error: true,
    };
    let Some(delegation) = self.config.delegation else {
      return failure(invalid_call("delegation is not available here"));
    };
    let field = |name: &str| {
      call
        .arguments
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
    };
    let (name, task) = (field("agent"), field("task"));
    let Some(profile) = delegation
      .profiles
      .iter()
      .find(|profile| profile.name == name)
    else {
      return failure(invalid_call(&format!(
        "unknown agent `{name}`; use one of: {}",
        self.toolset.agents().join(", ")
      )));
    };
    let (model, mut options) = match (delegation.settings)(profile) {
      Ok(settings) => settings,
      Err(error) => return failure(format!("Tool failed: {error}")),
    };
    profile.apply(&mut options);
    events(AgentEvent::ToolStarted(call.clone()));
    self.announced = true;
    let config = TurnConfig {
      model: &model,
      options: &options,
      build: profile.builds(self.config.build),
      permission: profile.permission_within(self.config.permission),
      root: self.config.root,
      require_action: false,
      strategies: &mut *self.config.strategies,
      grants: &mut *self.config.grants,
      profile,
      delegation: None,
      extensions: self.config.extensions,
    };
    let mut forward = |event| {
      events(AgentEvent::Subagent {
        agent: profile.name.clone(),
        event: Box::new(event),
      });
    };
    let approver = Named {
      inner: approver,
      agent: &profile.name,
    };
    let outcome = run_turn(
      backend,
      config,
      vec![Message::new(Role::User, task)],
      &mut forward,
      &approver,
      canceled,
    );
    let output = delegation_report(&outcome);
    match outcome.stop {
      Stop::Answered => Called::Result {
        output,
        is_error: false,
      },
      Stop::Stopped => Called::Last {
        output,
        stop: Stop::Stopped,
      },
      _ => failure(output),
    }
  }

  /// The messages to store: the tool exchange and the reply that was
  /// shown. A completed planner reply that does not end in a question is a
  /// plan; other read-only agents answer.
  fn finish(mut self, stop: Stop) -> TurnOutcome {
    if !self.visible.is_empty() {
      let completed = matches!(stop, Stop::Answered | Stop::Stopped);
      let planner = !self.config.build && self.config.profile.name == profile::PLANNER;
      let role = if completed && planner && !self.visible.trim_end().ends_with('?') {
        Role::Plan
      } else {
        Role::Assistant
      };
      self.produced.push(Message::new(role, self.visible));
    }
    TurnOutcome {
      messages: self.produced,
      stop,
      answer: self.answer,
    }
  }
}

/// What a project hook needs from the turn.
struct HookRun<'b> {
  permission: Permission,
  root: &'b Path,
  options: &'b Options,
  grants: &'b mut Grants,
  approver: &'b dyn Approver,
  canceled: &'b AtomicBool,
}

impl HookRun<'_> {
  /// Run `command` as the model's `shell` call would run: decided by the
  /// policy, asking under the name [`HOOK`] when it says so, in the
  /// sandbox. Returns the output, as an error when the command failed or
  /// did not run.
  fn run(&mut self, command: &str) -> Result<String, String> {
    let shell = tools::find("shell").ok_or("The shell tool is missing")?;
    let call = ToolCall {
      id: HOOK.into(),
      name: shell.name().into(),
      arguments: json!({ "command": command }),
    };
    let shell_options = &self.options.shell;
    let allow = shell_options.shell_allow.as_deref().unwrap_or_default();
    let decision = policy::decide(&Situation {
      permission: self.permission,
      build: true,
      access: Access::Execute,
      external: false,
      changed: false,
      allowed: policy::is_allowed(command, allow),
    });
    match decision {
      Decision::Allow => {}
      Decision::Deny(_) => return Err("Hooks do not run in Plan.".into()),
      Decision::Ask(reason) => {
        let grant = Grant {
          tool: HOOK.into(),
          reason,
        };
        if !self.grants.contains(&grant) {
          let prompt = ApprovalPrompt {
            reason,
            call: &call,
            project: self.root,
            target: None,
            preview: None,
            agent: Some(HOOK),
          };
          match self.approver.ask(&prompt, self.canceled) {
            ApprovalReply::Approved => {}
            ApprovalReply::AlwaysAllow => {
              self.grants.insert(grant);
            }
            _ => return Err("The user declined the hook.".into()),
          }
        }
      }
    }
    let mut reads = HashMap::new();
    let mut context = ToolContext {
      root: self.root,
      project: self.root,
      build: true,
      permission: self.permission,
      reads: &mut reads,
      ro_binds: shell_options.ro_binds.as_deref().unwrap_or_default(),
      canceled: self.canceled,
    };
    match shell.run(&call.arguments, &mut context) {
      Ok(output) if shell::succeeded(&output) => Ok(output),
      Ok(output) => Err(output),
      Err(error) => Err(error.to_string()),
    }
  }
}

/// Asks for the calls of a delegated agent under its name.
struct Named<'b> {
  inner: &'b dyn Approver,
  agent: &'b str,
}

impl Approver for Named<'_> {
  fn ask(&self, prompt: &ApprovalPrompt<'_>, canceled: &AtomicBool) -> ApprovalReply {
    let named = ApprovalPrompt {
      target: prompt.target.clone(),
      preview: prompt.preview.clone(),
      agent: Some(self.agent),
      ..*prompt
    };
    self.inner.ask(&named, canceled)
  }
}

/// What the caller of `delegate` reads: why the agent stopped early, if it
/// did, its answer cut to [`SUMMARY_LIMIT`] and the files it changed.
fn delegation_report(outcome: &TurnOutcome) -> String {
  let mut report = String::new();
  let reason = match &outcome.stop {
    Stop::Answered => None,
    Stop::Canceled => Some("it was canceled".to_owned()),
    Stop::Stopped => Some("the user stopped it".to_owned()),
    Stop::StepLimit(steps) => Some(format!("it used all {steps} steps")),
    Stop::Repeated(tool) => Some(format!("it repeated the same {tool} call")),
    Stop::ContextFull => Some("its context is full".to_owned()),
    Stop::Failed(error) => Some(error.clone()),
  };
  if let Some(reason) = reason {
    report.push_str(&format!("The agent stopped before finishing: {reason}.\n"));
  }
  let answer = outcome.answer.trim();
  report.push_str(&if answer.is_empty() {
    "The agent gave no answer.".to_owned()
  } else {
    tools::bounded_to(answer.to_owned(), SUMMARY_LIMIT)
  });
  let files = changed_files(&outcome.messages);
  report.push_str("\n\nChanged files: ");
  report.push_str(&if files.is_empty() {
    "none".to_owned()
  } else {
    files.join(", ")
  });
  report
}

/// Paths that `edit`, `write` and `delete` calls changed successfully, in
/// call order. Commands may change files too; they are not listed.
fn changed_files(messages: &[Message]) -> Vec<String> {
  let succeeded: Vec<&str> = messages
    .iter()
    .filter(|message| message.role == Role::Tool && !message.is_error)
    .filter_map(|message| message.tool_call_id.as_deref())
    .collect();
  let mut files: Vec<String> = Vec::new();
  for call in messages.iter().flat_map(|message| &message.tool_calls) {
    if matches!(call.name.as_str(), "edit" | "write" | "delete")
      && succeeded.contains(&call.id.as_str())
      && let Some(path) = call.arguments.get("path").and_then(Value::as_str)
      && !files.iter().any(|file| file == path)
    {
      files.push(path.to_owned());
    }
  }
  files
}

/// Byte-based estimate of a request: its messages and, for native tools,
/// the declarations the chat template renders.
fn estimate(messages: &[Message], tools: ToolEncoding<'_>) -> usize {
  let declarations = match tools {
    ToolEncoding::Native(declarations) => context::estimate_tools(declarations),
    ToolEncoding::None | ToolEncoding::Schema(_) => 0,
  };
  context::estimate_tokens(messages) + declarations
}

/// A request transcript: the system message, then `messages` as `strategy`
/// sends them.
fn encode(system: &Message, strategy: Strategy, messages: &[Message]) -> Vec<Message> {
  let mut encoded = Vec::with_capacity(messages.len() + 1);
  encoded.push(system.clone());
  encoded.extend(strategy.encode_messages(messages));
  encoded
}

/// JSON text with object keys in sorted order, so equal values compare
/// equal however the model ordered them.
fn canonical(value: &Value) -> String {
  match value {
    Value::Object(object) => {
      let mut fields: Vec<_> = object.iter().collect();
      fields.sort_by(|left, right| left.0.cmp(right.0));
      let fields: Vec<String> = fields
        .into_iter()
        .map(|(key, value)| format!("{}:{}", Value::from(key.as_str()), canonical(value)))
        .collect();
      format!("{{{}}}", fields.join(","))
    }
    Value::Array(items) => {
      let items: Vec<String> = items.iter().map(canonical).collect();
      format!("[{}]", items.join(","))
    }
    other => other.to_string(),
  }
}

/// What the model reads about a call it must correct.
fn invalid_call(reason: &str) -> String {
  format!("Invalid tool call: {reason}. Retry using the declared fields.")
}

/// Check the arguments of a call. Native arguments that were not valid JSON
/// arrive as the raw text, so the model learns what was wrong with them.
fn check_arguments(tool: &dyn Tool, arguments: &Value) -> Result<(), String> {
  match arguments {
    Value::Object(_) => tool.validate(arguments),
    Value::String(raw) => Err(match serde_json::from_str::<Value>(raw) {
      Err(error) => format!("the arguments are not valid JSON ({error})"),
      Ok(_) => "the arguments must be one JSON object".into(),
    }),
    _ => Err("the arguments must be one JSON object".into()),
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
pub fn strip_thinking(mut answer: String) -> String {
  while let Some(start) = answer.find("<think>") {
    let end = answer[start..]
      .find("</think>")
      .map_or(answer.len(), |offset| start + offset + "</think>".len());
    answer.replace_range(start..end, "");
  }
  answer
}
