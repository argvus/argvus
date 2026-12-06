//! Entry point and conversation controller for ARGVUS Ferret.

use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use argvus_ferret::agent::hooks::Hooks;
use argvus_ferret::agent::policy::{Access, ApprovalReason};
use argvus_ferret::agent::profile::{self, Origin, Profile, ProfileError};
use argvus_ferret::agent::tools::EXTENSION_SEPARATOR;
use argvus_ferret::agent::tools::Tool;
use argvus_ferret::agent::{
  AgentEvent, ApprovalPrompt, ApprovalReply, Approver, BackendError, ChatBackend, ChatRequest,
  Delegation, Extensions, Grants, Stop, StrategyCache, TokenCount, ToolEncoding, TurnConfig,
  TurnOutcome, run_turn, shell,
};
use argvus_ferret::checkpoint::Checkpoints;
use argvus_ferret::inference::{Model, Options, Runtime, StreamEvent};
use argvus_ferret::mcp;
use argvus_ferret::{Conversation, History, Message, Mode, Role, ToolCall};

use crate::exec::{Failure, Outcome, is_executable};

use argvus_ferret::Permission;
use argvus_ferret::model_size::{self, SMALL_MODEL_PARAMETERS};
use argvus_ferret::settings::{AGENT_CONTEXT, LaunchOptions, SetCommand};
mod config;
mod effort_picker;
mod headless;
mod native_tools;
mod settings_view;
mod tasks;
mod threads_view;
mod tui_frontend;

const USAGE: &str = "argvus ferret [--workspace DIRECTORY]";

fn tr(key: &str) -> &'static str {
  static LANGUAGE: std::sync::OnceLock<argvus_i18n::Lang> = std::sync::OnceLock::new();
  let language =
    LANGUAGE.get_or_init(|| argvus_i18n::Lang::for_domain(&argvus_i18n::user_locale(), "ferret"));
  argvus_i18n::tr(*language, key)
}

pub fn run(args: &[OsString]) -> Outcome {
  if matches!(args, [arg] if arg == "--help" || arg == "-h") {
    println!("{USAGE}\n{}", headless::USAGE);
    return Ok(ExitCode::SUCCESS);
  }
  if !is_executable(Path::new("/usr/bin/argvus-ai")) {
    return Err(Failure::new(tr("requires_ai")));
  }
  let (origin, args) = match args {
    [flag, path, rest @ ..] if flag == "--launch-directory" => (PathBuf::from(path), rest),
    _ => (std::env::current_dir().map_err(Failure::new)?, args),
  };
  if let Some(request) = headless::parse(args)? {
    return headless::run(request, &origin);
  }
  let workspace = match args {
    [] => None,
    [arg] if arg == "--tui" => None,
    [arg] if arg == "--gtk" || arg == "--gui" => {
      return Err(Failure::with_code(tr("terminal_only"), 2));
    }
    [arg, path] if arg == "--workspace" => {
      Some(PathBuf::from(path).canonicalize().map_err(Failure::new)?)
    }
    _ => return Err(Failure::with_code(USAGE, 2)),
  };
  if io::stdin().is_terminal() && io::stdout().is_terminal() {
    tui_frontend::run(workspace, origin)
  } else {
    let mut arguments = vec!["--launch-directory".into(), origin.into_os_string()];
    arguments.extend(
      workspace
        .map(|path| vec!["--workspace".into(), path.into_os_string()])
        .unwrap_or_default(),
    );
    crate::dispatch::picker_terminal("ferret", &arguments)
  }
}

type ModelDescriptions = std::collections::HashMap<String, String>;
/// What each listed model accepts as reasoning effort.
type ModelReasoning = std::collections::HashMap<String, argvus_ferret::reasoning::Control>;

enum Update {
  ToolStarted(ToolCall),
  ToolFinished {
    id: String,
    output: String,
    is_error: bool,
  },
  /// The turn ended; the grants include those given during it.
  TurnFinished(TurnOutcome, Grants),
  Approval(String, mpsc::Sender<ApprovalReply>),
  Shell(String, io::Result<String>),
  Token(String),
  /// Reasoning text the model streams before its answer or its next call.
  Reasoning(String),
  Progress(String),
  /// A step of a delegated agent.
  Activity(String),
  Warning(String),
  ModelResult(
    Result<String, String>,
    bool,
    ModelDescriptions,
    ModelReasoning,
  ),
  Finished(Result<(), String>),
  /// `/compact` produced a summary.
  Compacted(argvus_ferret::Summary),
  /// `/bench` measured the model named first.
  Benchmark(String, argvus_ferret::Benchmark),
}

struct Generation {
  shell_worker: Option<thread::JoinHandle<()>>,
  started: std::time::Instant,
  events: Receiver<Update>,
  canceled: Arc<AtomicBool>,
}

impl Drop for Generation {
  fn drop(&mut self) {
    self.canceled.store(true, Ordering::Relaxed);
    if let Some(worker) = self.shell_worker.take() {
      let _ = worker.join();
    }
  }
}

/// The running runtime and what it was started with. Only GGUF runtimes
/// depend on launch settings; sampling values travel with each request.
type CachedRuntime = (Model, Option<LaunchOptions>, Runtime);
type InferenceJob = Box<dyn FnOnce(&mut WorkerState) + Send>;

/// What the inference worker keeps between turns: the running runtime and
/// the tool strategy chosen for each model.
#[derive(Default)]
struct WorkerState {
  runtime: Option<CachedRuntime>,
  strategies: StrategyCache,
  /// The running MCP servers' tools and the configuration they started
  /// from; a changed configuration restarts them.
  mcp: Option<(mcp::Servers, Vec<mcp::McpTool>)>,
}

impl WorkerState {
  /// The tools of the MCP servers in `servers`, starting them when the
  /// configuration changed. Servers that fail are reported and left out.
  fn mcp_tools(&mut self, servers: &mcp::Servers, sender: &mpsc::Sender<Update>) {
    if self
      .mcp
      .as_ref()
      .is_some_and(|(running, _)| running == servers)
    {
      return;
    }
    // The old servers exit before the new ones start.
    self.mcp = None;
    let (tools, failures) = mcp::start_all(servers);
    for (name, error) in failures {
      let warning = tr("mcp_failed")
        .replace("{name}", &name)
        .replace("{error}", &error);
      let _ = sender.send(Update::Warning(warning));
    }
    self.mcp = Some((servers.clone(), tools));
  }
}

/// The MCP servers of the user's configuration, `ferret.mcp` in
/// `extensions.json`. Projects cannot add servers.
fn mcp_servers() -> Result<mcp::Servers, String> {
  let store =
    argvus_config_core::ConfigStore::from_environment().map_err(|error| error.to_string())?;
  let configuration = store.load_effective().map_err(|error| error.to_string())?;
  match configuration.get("/extensions/ferret/mcp") {
    Some(value) => mcp::parse_servers(value),
    None => Ok(mcp::Servers::new()),
  }
}

/// Asks the user through the frontend and waits for the answer.
struct ChannelApprover<'a> {
  sender: &'a mpsc::Sender<Update>,
}

impl Approver for ChannelApprover<'_> {
  fn ask(&self, prompt: &ApprovalPrompt<'_>, canceled: &AtomicBool) -> ApprovalReply {
    let (reply, wait) = mpsc::channel();
    let question = approval_text(prompt);
    let question = match prompt.agent {
      Some(agent) => format!("{agent} · {question}"),
      None => question,
    };
    let mut text = format!("{question}  {}", tr("approval_keys"));
    if let Some(preview) = &prompt.preview {
      text.push('\n');
      text.push_str(&approval_preview(preview));
    }
    if self.sender.send(Update::Approval(text, reply)).is_err() {
      return ApprovalReply::Canceled;
    }
    loop {
      if canceled.load(Ordering::Relaxed) {
        return ApprovalReply::Canceled;
      }
      match wait.recv_timeout(std::time::Duration::from_millis(100)) {
        Ok(reply) => return reply,
        Err(mpsc::RecvTimeoutError::Timeout) => continue,
        Err(mpsc::RecvTimeoutError::Disconnected) => return ApprovalReply::Canceled,
      }
    }
  }
}

/// A tool call waiting for the user's answer.
struct PendingApproval {
  prompt: String,
  reply: mpsc::Sender<ApprovalReply>,
  /// The reason being typed after choosing to decline.
  reason: Option<String>,
}

/// The localized question for a tool call waiting for approval.
fn approval_text(prompt: &ApprovalPrompt<'_>) -> String {
  match prompt.reason {
    ApprovalReason::Confirm => tool_title(prompt.call),
    ApprovalReason::OverwriteChanged => format!(
      "{} {}",
      tr("overwrite_changed"),
      prompt.target.as_deref().unwrap_or(Path::new("")).display()
    ),
    ApprovalReason::Command(access) => {
      let label = match access {
        Access::Unrestricted => tr("perm_full"),
        Access::Network => tr("network_access"),
        _ => tr("help_shell"),
      };
      let command = argument(prompt.call, "command");
      format!(
        "{label} · {} $ {}",
        prompt.project.display(),
        command.escape_default()
      )
    }
  }
}

/// Diff lines an approval shows before the rest is summarized.
const PREVIEW_LINES: usize = 40;

/// The diff of an approval, cut to [`PREVIEW_LINES`] lines.
fn approval_preview(diff: &str) -> String {
  let lines: Vec<&str> = diff.lines().collect();
  if lines.len() <= PREVIEW_LINES {
    return lines.join("\n");
  }
  let more = lines.len() - PREVIEW_LINES;
  format!(
    "{}\n{}",
    lines[..PREVIEW_LINES].join("\n"),
    tr("diff_more_lines").replace("{lines}", &more.to_string())
  )
}

fn argument<'a>(call: &'a ToolCall, field: &str) -> &'a str {
  call
    .arguments
    .get(field)
    .and_then(serde_json::Value::as_str)
    .unwrap_or_default()
}

/// One line naming a tool call, as the transcript and approvals show it.
fn tool_title(call: &ToolCall) -> String {
  let path = argument(call, "path");
  let pattern = argument(call, "pattern").escape_default();
  match call.name.as_str() {
    "delete" => format!("{} {path}", tr("delete_file")),
    "read" => match call.arguments.get("offset") {
      Some(offset) => format!("Read {path} @{}", offset.to_string().trim_matches('"')),
      None => format!("Read {path}"),
    },
    "grep" if path.is_empty() => format!("Grep {pattern}"),
    "grep" => format!("Grep {pattern} in {path}"),
    "glob" => format!("Glob {pattern}"),
    "list" => format!("List {path}"),
    "edit" => format!("Edit {path}"),
    "write" => format!("Write {path}"),
    "shell" => format!("Shell {}", argument(call, "command").escape_default()),
    "delegate" => {
      let task = argument(call, "task");
      let task: String = task
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(80)
        .collect();
      format!("Delegate {} · {task}", argument(call, "agent"))
    }
    // Calls stored by earlier versions.
    "search" => format!("Search {path}"),
    // Extension tools, such as MCP tools: the approval shows what they
    // receive.
    name if name.contains(EXTENSION_SEPARATOR) => {
      let arguments: String = call.arguments.to_string().chars().take(160).collect();
      format!("{name} {arguments}")
    }
    name => name.to_owned(),
  }
}

/// The transcript log of a finished tool call: its title, followed by the
/// result unless the call changed a file successfully.
fn tool_log(call: &ToolCall, result: &Message) -> String {
  let title = tool_title(call);
  if matches!(call.name.as_str(), "edit" | "write" | "delete") && !result.is_error {
    title
  } else {
    format!("{title}\n{}", result.content)
  }
}

/// Frontend updates for one agent event.
fn agent_updates(event: AgentEvent, context: u32) -> Vec<Update> {
  match event {
    AgentEvent::Text(text) => vec![Update::Token(text)],
    AgentEvent::Metrics(metrics) => metrics_progress(&metrics, context)
      .map(Update::Progress)
      .into_iter()
      .collect(),
    AgentEvent::ToolStarted(call) => vec![Update::ToolStarted(call)],
    AgentEvent::ToolFinished {
      id,
      output,
      is_error,
    } => vec![Update::ToolFinished {
      id,
      output,
      is_error,
    }],
    AgentEvent::Context {
      used,
      budget,
      omitted,
      exact,
    } => {
      let mut updates = Vec::new();
      if omitted > 0 {
        updates.push(Update::Warning(format!("{}: {omitted}", tr("omitted"))));
      }
      let key = if exact {
        "context"
      } else {
        "estimated_context"
      };
      updates.push(Update::Progress(format!(
        "{}: {used}/{budget} · {}: {omitted}",
        tr(key),
        tr("omitted"),
      )));
      updates
    }
    // A delegated agent's calls show as steps under the running call; only
    // its report stays in the conversation.
    AgentEvent::Subagent { agent, event } => match *event {
      AgentEvent::ToolStarted(call) => {
        vec![Update::Activity(format!("{agent} · {}", tool_title(&call)))]
      }
      AgentEvent::Metrics(metrics) => metrics_progress(&metrics, context)
        .map(|progress| Update::Progress(format!("{agent} · {progress}")))
        .into_iter()
        .collect(),
      _ => Vec::new(),
    },
    AgentEvent::Reasoning(text) => vec![Update::Reasoning(text)],
    AgentEvent::Step(_) => Vec::new(),
  }
}

/// The warning a Plan or Build turn shows before it starts with a context
/// smaller than `AGENT_CONTEXT`. Plan and Build use `AGENT_CONTEXT` unless
/// the user chose a context, so only a smaller chosen value warns.
fn small_context_warning(mode: Mode, context: u32) -> Option<String> {
  (mode != Mode::Chat && context < AGENT_CONTEXT)
    .then(|| tr("context_small").replace("{context}", &context.to_string()))
}

/// The notice a Plan or Build turn shows once per model when the model has
/// fewer than [`SMALL_MODEL_PARAMETERS`] parameters: such models often
/// fail at tool calls but chat well, so Chat mode is suggested.
fn small_model_warning(model: &str, parameters: Option<u64>) -> Option<String> {
  let parameters = parameters.filter(|count| *count < SMALL_MODEL_PARAMETERS)?;
  // A GGUF model is named by its file, an Ollama model as written.
  let name = Path::new(model)
    .file_name()
    .filter(|_| model.starts_with('/'))
    .map_or(model.into(), |name| name.to_string_lossy());
  Some(
    tr("small_model")
      .replace("{model}", &name)
      .replace("{size}", &model_size::label(parameters)),
  )
}

/// The error a stopped turn reports, if any.
fn stop_error(stop: &Stop) -> Option<String> {
  match stop {
    Stop::Answered | Stop::Canceled | Stop::Stopped => None,
    Stop::StepLimit(steps) => Some(tr("step_limit").replace("{steps}", &steps.to_string())),
    Stop::Repeated(tool) => Some(tr("repeated_call").replace("{tool}", tool)),
    Stop::ContextFull => Some(tr("context_full").into()),
    Stop::Failed(error) => Some(error.clone()),
  }
}

struct Chat {
  inference_worker: mpsc::Sender<InferenceJob>,
  approval: Option<PendingApproval>,
  /// Tools the user allowed for the rest of this conversation.
  grants: Grants,
  /// Index of the first message the running agent turn produces.
  turn_start: usize,
  cwd: PathBuf,
  workspace: Option<PathBuf>,
  history: History,
  directory: PathBuf,
  model_directory: PathBuf,
  default_model: Option<String>,
  model_output: String,
  available_models: Vec<String>,
  model_descriptions: ModelDescriptions,
  model_reasoning: ModelReasoning,
  settings: config::InferenceSettings,
  id: Option<i64>,
  revision: i64,
  conversation: Conversation,
  generation: Option<Generation>,
  response: String,
  /// Reasoning of the running step, shown while the model thinks as
  /// `ollama run` and `llama-cli` do. It is never stored nor sent back.
  reasoning: String,
  status: String,
  warnings: Vec<String>,
  /// Steps of delegated agents in the running turn.
  activity: Vec<String>,
  /// The conversation is stored in the history. Headless runs keep it in
  /// memory only.
  persist: bool,
  /// How the latest turn ended and its answer, for headless runs.
  last_turn: Option<(Stop, String)>,
  /// Models whose size an agent turn already checked in this session, so
  /// the small-model notice appears once per model.
  sized_models: std::collections::HashSet<String>,
}

/// The agent that answers one message.
struct TurnAgent {
  profile: Profile,
  /// The turn may change the project.
  build: bool,
  /// What the model receives instead of `#agent task`.
  task: Option<String>,
}

/// `#agent task` split into the agent name and the task.
fn agent_prefix(input: &str) -> Option<(&str, &str)> {
  let (name, task) = input.strip_prefix('#')?.split_once(char::is_whitespace)?;
  let task = task.trim();
  (profile::valid_name(name) && !task.is_empty()).then_some((name, task))
}

/// Why the agent `name` cannot be used.
fn agent_error(name: &str, error: &ProfileError) -> String {
  match error {
    ProfileError::Unknown(_) => tr("agent_unknown").replace("{name}", name),
    error => tr("agent_invalid")
      .replace("{name}", name)
      .replace("{error}", &error.to_string()),
  }
}

/// The warning shown when the agent `name` runs another model.
fn model_switch_warning(name: &str, model: &str) -> String {
  tr("agent_model_switch")
    .replace("{name}", name)
    .replace("{model}", model)
}

/// The model a composer name selects: an absolute GGUF path or an Ollama
/// model name.
fn model_from(name: &str) -> Option<Model> {
  let name = name.trim();
  if let Some(path) = name.strip_prefix('/') {
    Some(Model::Gguf(Path::new("/").join(path)))
  } else {
    (!name.is_empty()).then(|| Model::Ollama(name.into()))
  }
}

/// Serves each request with the runtime of its model. A delegated agent
/// with another model replaces the running runtime, and the next request of
/// the caller starts its own again; the inference lock keeps one at a time.
struct SwitchingBackend<'a> {
  cache: std::cell::RefCell<&'a mut Option<CachedRuntime>>,
  /// The settings each model starts with.
  options: std::cell::RefCell<std::collections::HashMap<Model, Options>>,
  canceled: &'a AtomicBool,
}

impl<'a> SwitchingBackend<'a> {
  fn new(cache: &'a mut Option<CachedRuntime>, canceled: &'a AtomicBool) -> Self {
    Self {
      cache: std::cell::RefCell::new(cache),
      options: std::cell::RefCell::default(),
      canceled,
    }
  }

  fn know(&self, model: &Model, options: &Options) {
    self
      .options
      .borrow_mut()
      .insert(model.clone(), options.clone());
  }

  /// The runtime of `model`, started when another one runs.
  fn ready(
    &self,
    model: &Model,
  ) -> Result<std::cell::RefMut<'_, &'a mut Option<CachedRuntime>>, WorkerError> {
    let mut cache = self.cache.borrow_mut();
    let options = self
      .options
      .borrow()
      .get(model)
      .cloned()
      .unwrap_or_default();
    ensure_runtime(&mut cache, model, &options, self.canceled)?;
    Ok(cache)
  }
}

fn running(cache: &Option<CachedRuntime>) -> Result<&Runtime, WorkerError> {
  cache
    .as_ref()
    .map(|(_, _, runtime)| runtime)
    .ok_or_else(|| "Runtime unavailable".into())
}

impl ChatBackend for SwitchingBackend<'_> {
  fn supports_tools(&self, model: &Model) -> Result<bool, WorkerError> {
    let cache = self.ready(model)?;
    running(&cache)?.supports_tools(model)
  }

  fn count_tokens(
    &self,
    model: &Model,
    messages: &[Message],
    tools: ToolEncoding<'_>,
  ) -> Result<TokenCount, WorkerError> {
    let cache = self.ready(model)?;
    running(&cache)?.count_tokens(model, messages, tools)
  }

  fn stream(
    &self,
    request: &ChatRequest<'_>,
    canceled: &AtomicBool,
    on_event: &mut dyn FnMut(StreamEvent<'_>),
  ) -> Result<(), BackendError> {
    let cache = self.ready(request.model).map_err(BackendError::Failed)?;
    running(&cache)
      .map_err(BackendError::Failed)?
      .stream(request, canceled, on_event)
  }
}

fn skill_file(root: &Path, name: &str) -> io::Result<String> {
  let relative = Path::new("skills").join(name).join("SKILL.md");
  argvus_ferret::workspace::agents_file(root, &relative, 32768)
}

fn blank() -> Conversation {
  Conversation {
    mode: Mode::Chat,
    permission: Permission::Ask,
    agent: None,
    directory: None,
    title: String::new(),
    model: None,
    reasoning: None,
    messages: Vec::new(),
    summary: None,
  }
}

impl Chat {
  fn open(workspace: Option<PathBuf>, origin: &Path) -> Result<Self, Failure> {
    let root = std::env::var_os("XDG_DATA_HOME")
      .map(PathBuf::from)
      .filter(|path| path.is_absolute())
      .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
      .ok_or_else(|| Failure::new(tr("missing_home")))?;
    let parent = root.join("argvus");
    std::fs::create_dir_all(&parent).map_err(Failure::new)?;
    let _migration = inference_lock(&parent.join("ferret-migration.lock")).map_err(Failure::new)?;
    let legacy = parent.join("prompt");
    let directory = parent.join("ferret");
    if legacy.exists() {
      if directory.exists() {
        return Err(Failure::new(format!(
          "Conflicting data directories: {} and {}",
          legacy.display(),
          directory.display()
        )));
      }
      let _old_lock = inference_lock(&legacy.join("inference.lock")).map_err(Failure::new)?;
      std::fs::rename(&legacy, &directory).map_err(Failure::new)?;
    }
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
      .recursive(true)
      .mode(0o700)
      .create(&directory)
      .map_err(Failure::new)?;
    let mut history = History::open(&directory.join("history.sqlite3")).map_err(Failure::new)?;
    history
      .relocate_models(&legacy, &directory)
      .map_err(Failure::new)?;
    let store = argvus_config_core::ConfigStore::from_environment().map_err(Failure::new)?;
    let mut configuration = store.load_effective().map_err(Failure::new)?;
    for key in ["model_directory", "default_model", "inference"] {
      let new = format!("/extensions/ferret/{key}");
      if configuration.get(&new).is_none()
        && let Some(mut value) = configuration
          .get(&format!("/extensions/prompt/{key}"))
          .cloned()
      {
        if let Some(path) = value.as_str()
          && let Ok(relative) = Path::new(path).strip_prefix(&legacy)
        {
          value = directory
            .join(relative)
            .to_string_lossy()
            .into_owned()
            .into();
        }
        store.update(&new, value).map_err(Failure::new)?;
        configuration = store.load_effective().map_err(Failure::new)?;
      }
    }
    let (settings, warnings) = config::InferenceSettings::load(&configuration, &store);
    let model_directory = configuration
      .get("/extensions/ferret/model_directory")
      .and_then(serde_json::Value::as_str)
      .map(PathBuf::from)
      .filter(|path| path.is_absolute())
      .unwrap_or_else(|| directory.join("models"));
    let default_model = configuration
      .get("/extensions/ferret/default_model")
      .and_then(serde_json::Value::as_str)
      .filter(|name| !name.is_empty())
      .map(str::to_owned);
    let cwd = workspace.clone().unwrap_or_else(|| origin.to_owned());
    let workspace = workspace.or_else(|| {
      let current = origin.to_path_buf();
      if current.parent().is_none()
        || std::env::var_os("HOME").as_deref() == Some(current.as_os_str())
      {
        return None;
      }
      Some(
        current
          .ancestors()
          .find(|path| path.join(".git").exists())
          .unwrap_or(&current)
          .to_owned(),
      )
    });
    if workspace
      .as_ref()
      .is_some_and(|path| !path.is_dir() || path.parent().is_none())
    {
      return Err(Failure::new(tr("invalid_workspace")));
    }
    let (inference_worker, jobs) = mpsc::channel::<InferenceJob>();
    thread::spawn(move || {
      let mut state = WorkerState::default();
      for job in jobs {
        job(&mut state);
      }
    });
    Ok(Self {
      inference_worker,
      approval: None,
      grants: Grants::new(),
      turn_start: 0,
      workspace,
      cwd,
      history,
      directory,
      model_directory,
      default_model,
      model_output: String::new(),
      available_models: Vec::new(),
      model_descriptions: ModelDescriptions::new(),
      model_reasoning: ModelReasoning::new(),
      settings,
      id: None,
      revision: 0,
      conversation: blank(),
      generation: None,
      response: String::new(),
      reasoning: String::new(),
      status: warnings.last().cloned().unwrap_or_default(),
      warnings,
      activity: Vec::new(),
      persist: true,
      last_turn: None,
      sized_models: std::collections::HashSet::new(),
    })
  }

  fn save(&mut self) -> Result<(), Failure> {
    self.conversation.directory = Some(self.cwd.clone());
    if !self.persist {
      return Ok(());
    }
    if let Some(id) = self.id {
      if !self
        .history
        .save(id, self.revision, &self.conversation)
        .map_err(Failure::new)?
      {
        return Err(Failure::new(tr("changed")));
      }
      self.revision += 1;
    } else {
      self.id = Some(
        self
          .history
          .create(&self.conversation)
          .map_err(Failure::new)?,
      );
    }
    Ok(())
  }

  fn clear(&mut self) {
    if self.generation.is_none() {
      self.id = None;
      self.revision = 0;
      self.conversation = blank();
      self.grants.clear();
      self.model_output.clear();
      self.status.clear();
      self.warnings.clear();
    }
  }

  /// Answer the pending approval.
  fn answer(&mut self, reply: ApprovalReply) {
    if let Some(approval) = self.approval.take() {
      let _ = approval.reply.send(reply);
    }
  }

  /// Switch modes and keep the choice with a saved conversation.
  fn set_mode(&mut self, mode: Mode) {
    if self.generation.is_some() || self.conversation.mode == mode {
      return;
    }
    self.conversation.mode = mode;
    self.status.clear();
    if self.id.is_some()
      && let Err(error) = self.save()
    {
      self.warn(error.message().into());
    }
  }

  fn warn(&mut self, error: String) {
    self.status.clone_from(&error);
    self.warnings.push(error);
  }

  /// Warn unless the same warning is already listed.
  fn warn_once(&mut self, warning: String) {
    if !self.warnings.contains(&warning) {
      self.warn(warning);
    }
  }

  fn copy_response(&mut self) {
    let Some(message) = self.conversation.messages.iter().rev().find(|message| {
      matches!(message.role, Role::Assistant | Role::Plan) && message.tool_calls.is_empty()
    }) else {
      return;
    };
    self.copy_text(message.content.clone());
  }
  fn copy_text(&mut self, text: String) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let result = (|| -> io::Result<()> {
      let mut process = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
      if let Some(mut input) = process.stdin.take() {
        input.write_all(text.as_bytes())?;
      }
      if process.wait()?.success() {
        Ok(())
      } else {
        Err(io::Error::other(tr("clipboard_failed")))
      }
    })();
    self.status = match result {
      Ok(()) => tr("copied").into(),
      Err(error) => error.to_string(),
    };
  }

  fn submit(&mut self, model_name: &str, input: &str) -> Result<(), Failure> {
    if self.generation.is_some() || input.trim().is_empty() {
      return Ok(());
    }
    if let Some(command) = input.strip_prefix('!') {
      if self.conversation.mode == Mode::Plan {
        return Err(Failure::new(tr("plan_read_only")));
      }
      if command.trim().is_empty() {
        return Ok(());
      }
      let cwd = self.cwd.clone();
      let command = command.to_owned();
      let canceled = Arc::new(AtomicBool::new(false));
      let worker = Arc::clone(&canceled);
      let (sender, events) = mpsc::channel();
      let worker = thread::spawn(move || {
        let result = shell::run(&cwd, &command, &worker);
        let _ = sender.send(Update::Shell(command, result));
      });
      self.generation = Some(Generation {
        shell_worker: Some(worker),
        started: std::time::Instant::now(),
        events,
        canceled,
      });
      return Ok(());
    }
    let command = input.split_whitespace().next().unwrap_or_default();
    if command == "/agents" {
      self.model_output = self.agent_list();
      return Ok(());
    }
    if command == "/agent" {
      return self.select_agent(input.trim()["/agent".len()..].trim());
    }
    let edit = input.strip_prefix("/edit ");
    if matches!(command, "/retry" | "/regen") || edit.is_some() {
      let index = self
        .conversation
        .messages
        .iter()
        .rposition(|message| message.role == Role::User)
        .ok_or_else(|| Failure::new(tr("no_user_turn")))?;
      if self.conversation.messages[index + 1..]
        .iter()
        .any(Message::is_tool_exchange)
      {
        return Err(Failure::new(
          "This turn executed tools. Send a new request to continue.",
        ));
      }
      let input = edit
        .unwrap_or(&self.conversation.messages[index].content)
        .to_owned();
      return self.send_message(model_name, &input, Some(index), false);
    }
    if input.starts_with('/') {
      return self.action(model_name, input.trim());
    }
    self.send_message(model_name, input, None, false)
  }

  fn implement_plan(&mut self, model: &str) -> Result<(), Failure> {
    let request = self
      .conversation
      .messages
      .iter()
      .rev()
      .find(|m| m.role == Role::User)
      .map(|m| m.content.as_str())
      .unwrap_or_default();
    let input = format!(
      "Implement the proposed plan inside {}. Resolve relative filenames against that directory. Follow the filenames and requirements in the original request:\n{request}",
      self.cwd.display()
    );
    self.conversation.mode = Mode::Build;
    self.send_message(model, &input, None, true)
  }

  fn send_message(
    &mut self,
    model_name: &str,
    input: &str,
    replace: Option<usize>,
    implementing: bool,
  ) -> Result<(), Failure> {
    self.model_output.clear();
    let model_name = model_name.trim();
    let model = model_from(model_name).ok_or_else(|| Failure::new(tr("choose_model")))?;
    let mut references = Vec::new();
    for word in input.split_whitespace() {
      if let Some(path) = word.strip_prefix('@').filter(|path| !path.is_empty()) {
        let body = argvus_ferret::workspace::read_text(&self.cwd, Path::new(path), 32 * 1024)
          .map_err(Failure::new)?;
        references.push(format!("File {path}\n{body}"));
      }
      if let Some(name) = word.strip_prefix('$')
        && !name.is_empty()
        && name
          .chars()
          .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
      {
        let body = skill_file(&self.cwd, name).map_err(Failure::new)?;
        references.push(format!("Skill {name}\n{body}"));
      }
    }
    let turn = self.turn_agent(input, implementing)?;
    let original = self.conversation.clone();
    if let Some(index) = replace {
      self.conversation.truncate(index);
    }
    if self.conversation.title.is_empty() {
      self.conversation.title = input
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(72)
        .collect();
    }
    self.conversation.model = Some(model_name.into());
    self
      .conversation
      .messages
      .push(Message::new(Role::User, input));
    if let Err(error) = self.save() {
      self.conversation = original;
      return Err(error);
    }
    let Some(TurnAgent {
      profile: agent,
      build,
      task,
    }) = turn
    else {
      let messages = argvus_ferret::context::chat_messages(&self.request_messages(), &references);
      return self.start_chat(model, model_name, messages);
    };
    // The agent joins these system texts, in this order, after its own
    // instructions: project guidance, the `/system` text, then references.
    let mut messages = Vec::with_capacity(self.conversation.messages.len() + 2);
    if let Some(root) = &self.workspace
      && let Ok(instructions) =
        argvus_ferret::workspace::read_text(root, Path::new("AGENTS.md"), 16 * 1024)
    {
      messages.push(Message::new(
        Role::System,
        format!("Project guidance from AGENTS.md:\n{instructions}"),
      ));
    }
    let (system, dialogue): (Vec<_>, Vec<_>) = self
      .request_messages()
      .into_iter()
      .partition(|message| message.role == Role::System);
    messages.extend(system);
    if !references.is_empty() {
      messages.push(Message::new(Role::System, references.join("\n\n")));
    }
    messages.extend(dialogue.iter().map(argvus_ferret::context::project));
    // A message addressed with `#agent` reaches the model without the name.
    if let (Some(task), Some(last)) = (task, messages.last_mut()) {
      last.content = task;
    }
    let permission = agent.permission_within(self.conversation.permission);
    // The agent may run another model than the session's.
    let turn_model_name = agent.model.clone().unwrap_or_else(|| model_name.to_owned());
    let model = if turn_model_name == model_name {
      model
    } else {
      self.warn_once(model_switch_warning(&agent.name, &turn_model_name));
      model_from(&turn_model_name).ok_or_else(|| Failure::new(tr("choose_model")))?
    };
    let mut options = self.effective_options(&turn_model_name).for_agent();
    agent.apply(&mut options);
    let context = options.context_for(model.backend());
    let root = self.cwd.clone();
    let profiles = profile::available(&self.cwd).0;
    let hooks = Hooks::load(&self.cwd).unwrap_or_else(|error| {
      self.warn_once(tr("hooks_invalid").replace("{error}", &error));
      Hooks::default()
    });
    let servers = mcp_servers().unwrap_or_else(|error| {
      self.warn_once(tr("mcp_invalid").replace("{error}", &error));
      mcp::Servers::new()
    });
    let settings = self.settings.clone();
    let check_size = self.sized_models.insert(turn_model_name.clone());
    let model_lock = self.directory.join("inference.lock");
    let (sender, events) = mpsc::channel();
    let canceled = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&canceled);
    self.turn_start = self.conversation.messages.len();
    self.activity.clear();
    let mut grants = self.grants.clone();
    // A Build turn of a stored conversation records the project for /undo,
    // under the index of its user message.
    let checkpoint = self
      .id
      .filter(|_| build)
      .zip(Checkpoints::from_environment())
      .map(|(session, checkpoints)| (checkpoints, session, self.turn_start - 1));
    self
      .inference_worker
      .send(Box::new(move |state| {
        let result = inference_lock(&model_lock).and_then(|_lease| {
          state.mcp_tools(&servers, &sender);
          let WorkerState {
            runtime,
            strategies,
            mcp,
          } = state;
          let mut extension_tools: Vec<&dyn Tool> = native_tools::available().collect();
          extension_tools.extend(
            mcp
              .iter()
              .flat_map(|(_, tools)| tools)
              .map(|tool| tool as &dyn Tool),
          );
          ensure_runtime(runtime, &model, &options, &worker_cancel)?;
          if check_size
            && let Some((_, _, started)) = runtime.as_ref()
            && let Some(warning) =
              small_model_warning(&turn_model_name, started.parameter_count(&model))
          {
            let _ = sender.send(Update::Warning(warning));
          }
          let backend = SwitchingBackend::new(runtime, &worker_cancel);
          backend.know(&model, &options);
          // Delegated agents start with the settings of their own model.
          let agent_settings = |delegated: &Profile| {
            let name = delegated.model.as_deref().unwrap_or(&turn_model_name);
            let delegated_model = model_from(name).ok_or_else(|| tr("choose_model").to_owned())?;
            let options = settings.layers(name).effective().for_agent();
            if delegated_model != model {
              let _ = sender.send(Update::Warning(model_switch_warning(&delegated.name, name)));
            }
            backend.know(&delegated_model, &options);
            Ok((delegated_model, options))
          };
          let config = TurnConfig {
            model: &model,
            options: &options,
            build,
            permission,
            root: &root,
            require_action: implementing,
            strategies,
            grants: &mut grants,
            profile: &agent,
            delegation: Some(Delegation {
              profiles: &profiles,
              settings: &agent_settings,
            }),
            extensions: Extensions {
              tools: &extension_tools,
              hooks: Some(&hooks),
            },
          };
          let approver = ChannelApprover { sender: &sender };
          let mut forward = |event| {
            for update in agent_updates(event, context) {
              if sender.send(update).is_err() {
                worker_cancel.store(true, Ordering::Relaxed);
              }
            }
          };
          let checkpoint = checkpoint.filter(|(checkpoints, session, turn)| {
            let begun = checkpoints.begin(&root, *session, *turn);
            if let Err(error) = &begun {
              let warning = tr("checkpoint_failed").replace("{error}", &error.to_string());
              let _ = sender.send(Update::Warning(warning));
            }
            begun.is_ok()
          });
          let outcome = run_turn(
            &backend,
            config,
            messages,
            &mut forward,
            &approver,
            &worker_cancel,
          );
          if let Some((checkpoints, session, turn)) = checkpoint
            && let Err(error) = checkpoints.finish(session, turn)
          {
            let warning = tr("checkpoint_failed").replace("{error}", &error.to_string());
            let _ = sender.send(Update::Warning(warning));
          }
          Ok(outcome)
        });
        let _ = sender.send(match result {
          Ok(outcome) => Update::TurnFinished(outcome, grants),
          Err(error) => Update::Finished(Err(error.to_string())),
        });
      }))
      .map_err(|_| Failure::new(tr("disconnected")))?;
    self.generation = Some(Generation {
      shell_worker: None,
      started: std::time::Instant::now(),
      events,
      canceled,
    });
    self.status.clear();
    // The turn goes on; the warning stays in the list until dismissed.
    let mode = if build { Mode::Build } else { Mode::Plan };
    if let Some(warning) = small_context_warning(mode, context) {
      self.warn_once(warning);
    }
    Ok(())
  }

  /// The agent that answers `input` and the mode of its turn, or `None` for
  /// a Chat turn. `#agent task` addresses one message to an agent: its turn
  /// takes the agent's mode, or the conversation's (Plan in Chat), and the
  /// model receives only the task. A name that is no agent leaves the text
  /// as written. Otherwise the conversation's agent answers, or planner and
  /// coder by mode; implementing a plan always uses coder.
  fn turn_agent(&self, input: &str, implementing: bool) -> Result<Option<TurnAgent>, Failure> {
    let failure = |name: &str, error: &ProfileError| Failure::new(agent_error(name, error));
    if let Some((name, task)) = agent_prefix(input) {
      match profile::load(&self.cwd, name) {
        Ok(agent) => {
          let mode = agent.mode.unwrap_or(match self.conversation.mode {
            Mode::Chat => Mode::Plan,
            mode => mode,
          });
          return Ok(Some(TurnAgent {
            build: agent.builds(mode == Mode::Build),
            profile: agent,
            task: Some(task.to_owned()),
          }));
        }
        Err(ProfileError::Unknown(_)) => {}
        Err(error) => return Err(failure(name, &error)),
      }
    }
    let mode = self.conversation.mode;
    if mode == Mode::Chat {
      return Ok(None);
    }
    let name = if implementing {
      profile::CODER
    } else {
      self
        .conversation
        .agent
        .as_deref()
        .unwrap_or(profile::default_name(mode == Mode::Build))
    };
    let agent = profile::load(&self.cwd, name).map_err(|error| failure(name, &error))?;
    Ok(Some(TurnAgent {
      build: agent.builds(mode == Mode::Build),
      profile: agent,
      task: None,
    }))
  }

  /// Choose the conversation's agent; an empty name returns to planner and
  /// coder. An agent with a mode switches the conversation to it.
  fn select_agent(&mut self, name: &str) -> Result<(), Failure> {
    if self.generation.is_some() {
      return Ok(());
    }
    let previous = (self.conversation.agent.clone(), self.conversation.mode);
    let status = if name.is_empty() {
      self.conversation.agent = None;
      tr("agent_default").to_owned()
    } else {
      let agent =
        profile::load(&self.cwd, name).map_err(|error| Failure::new(agent_error(name, &error)))?;
      if let Some(mode) = agent.mode {
        self.conversation.mode = mode;
      }
      self.conversation.agent = Some(agent.name.clone());
      tr("agent_selected").replace("{name}", &agent.name)
    };
    if self.id.is_some()
      && let Err(error) = self.save()
    {
      (self.conversation.agent, self.conversation.mode) = previous;
      return Err(error);
    }
    self.status = status;
    Ok(())
  }

  /// The agents `/agents` lists: name, origin and description, the
  /// conversation's agent marked, then the project files that cannot be
  /// used.
  fn agent_list(&self) -> String {
    let (profiles, invalid) = profile::available(&self.cwd);
    let current = self.conversation.agent.as_deref();
    let mut lines: Vec<String> = profiles
      .iter()
      .map(|agent| {
        let mark = if current == Some(agent.name.as_str()) {
          " ✓"
        } else {
          ""
        };
        let origin = match agent.origin {
          Origin::BuiltIn => tr("agent_builtin"),
          Origin::Project => tr("agent_project"),
        };
        format!("- {}{mark} ({origin}): {}", agent.name, agent.description)
      })
      .collect();
    lines.extend(
      invalid
        .iter()
        .map(|(name, error)| format!("- ⚠ {}", agent_error(name, error))),
    );
    lines.join("\n")
  }

  /// Stream a Chat reply: the request carries the messages and the values
  /// the user set, without tools, schema or Ferret instructions.
  fn start_chat(
    &mut self,
    model: Model,
    model_name: &str,
    mut messages: Vec<Message>,
  ) -> Result<(), Failure> {
    let options = self.effective_options(model_name);
    let context = options.context_for(model.backend());
    let model_lock = self.directory.join("inference.lock");
    let (sender, events) = mpsc::channel();
    let canceled = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&canceled);
    self
      .inference_worker
      .send(Box::new(move |state| {
        let result = inference_lock(&model_lock).and_then(|_lease| {
          ensure_runtime(&mut state.runtime, &model, &options, &worker_cancel)?;
          let (_, _, runtime) = state.runtime.as_ref().ok_or("Runtime unavailable")?;
          let mut current = messages.len() - 1;
          fit_context(
            runtime,
            &model,
            &options,
            &mut messages,
            &mut current,
            &sender,
          )?;
          runtime.chat_events(&model, &options, &messages, &worker_cancel, |event| {
            let update = match event {
              StreamEvent::Text(text) => Update::Token(text.to_owned()),
              StreamEvent::Metrics(metrics) => match metrics_progress(&metrics, context) {
                Some(progress) => Update::Progress(progress),
                None => return,
              },
              StreamEvent::Reasoning(text) => Update::Reasoning(text.to_owned()),
              StreamEvent::ToolCall(_) => return,
            };
            if sender.send(update).is_err() {
              worker_cancel.store(true, Ordering::Relaxed);
            }
          })
        });
        let _ = sender.send(Update::Finished(result.map_err(|error| error.to_string())));
      }))
      .map_err(|_| Failure::new(tr("disconnected")))?;
    self.generation = Some(Generation {
      shell_worker: None,
      started: std::time::Instant::now(),
      events,
      canceled,
    });
    self.status.clear();
    Ok(())
  }

  /// Apply `/set` to the global settings. Without arguments it shows the
  /// effective settings as the equivalent command.
  fn set(&mut self, model_name: &str, arguments: &str) -> Result<(), Failure> {
    let failure =
      |error: argvus_ferret::settings::SettingsError| Failure::new(config::error_text(&error));
    let mut settings = self.settings.clone();
    match argvus_ferret::settings::parse_set(arguments, config::backend(model_name))
      .map_err(failure)?
    {
      SetCommand::Open => {
        self.model_output = config::equivalent_command(&self.settings, model_name);
        return Ok(());
      }
      SetCommand::Assign(assignments) => {
        for assignment in &assignments {
          assignment.apply(&mut settings.global);
        }
      }
      SetCommand::ResetAll => settings.global = Options::default(),
      SetCommand::Legacy(options) => {
        settings.global = *options;
        self.warn(tr("settings_deprecated").into());
      }
    }
    self.apply_settings(model_name, settings)?;
    self.model_output = config::equivalent_command(&self.settings, model_name);
    Ok(())
  }

  /// Store new settings and say whether the running `llama-server` of
  /// `model_name` restarts on the next message.
  /// The settings of `model_name` with the reasoning effort chosen for
  /// this conversation, which overrides the model and global layers.
  fn effective_options(&self, model_name: &str) -> Options {
    let mut options = self.settings.layers(model_name).effective();
    if let Some(effort) = &self.conversation.reasoning {
      options.reasoning.effort = Some(effort.clone());
    }
    options
  }

  /// Store `effort` in the settings of `model_name`, for every
  /// conversation. A choice made for this conversation only gives way.
  fn save_default_effort(
    &mut self,
    model_name: &str,
    effort: argvus_ferret::reasoning::Effort,
  ) -> Result<(), Failure> {
    let mut settings = self.settings.clone();
    settings
      .models
      .entry(model_name.trim().to_owned())
      .or_default()
      .reasoning
      .effort = Some(effort.as_str().to_owned());
    self.apply_settings(model_name, settings)?;
    if self.conversation.reasoning.take().is_some() && self.id.is_some() {
      self.save()?;
    }
    Ok(())
  }

  /// Use `effort` in this conversation only. A conversation that is not
  /// stored yet keeps it until its first message is saved.
  fn use_session_effort(
    &mut self,
    effort: argvus_ferret::reasoning::Effort,
  ) -> Result<(), Failure> {
    self.conversation.reasoning = Some(effort.as_str().to_owned());
    if self.id.is_some() {
      self.save()?;
    }
    self.status = tr("settings_applied").into();
    Ok(())
  }

  fn apply_settings(
    &mut self,
    model_name: &str,
    settings: config::InferenceSettings,
  ) -> Result<(), Failure> {
    let before = self.settings.layers(model_name).effective();
    settings.save()?;
    self.settings = settings;
    let after = self.settings.layers(model_name).effective();
    self.status = if model_name.trim().starts_with('/') && before.launch != after.launch {
      tr("settings_restart")
    } else {
      tr("settings_applied")
    }
    .into();
    Ok(())
  }

  fn action(&mut self, model_name: &str, input: &str) -> Result<(), Failure> {
    match input {
      "/chat" | "/plan" | "/build" => {
        self.set_mode(match input {
          "/chat" => Mode::Chat,
          "/plan" => Mode::Plan,
          _ => Mode::Build,
        });
        return Ok(());
      }
      "/new" | "/clear" => {
        self.clear();
        return Ok(());
      }
      "/compact" => return self.compact(model_name),
      "/bench" => return self.bench(model_name),
      "/undo" => return self.undo(),
      _ => {}
    }
    if input == "/cd" {
      self.model_output = self.cwd.display().to_string();
      return Ok(());
    }
    if let Some(argument) = input.strip_prefix("/cd ") {
      let argument = Path::new(argument.trim());
      let path = if let Ok(tail) = argument.strip_prefix("~") {
        PathBuf::from(std::env::var_os("HOME").ok_or_else(|| Failure::new(tr("missing_home")))?)
          .join(tail)
      } else {
        self.cwd.join(argument)
      }
      .canonicalize()
      .map_err(Failure::new)?;
      if !path.is_dir() {
        return Err(Failure::new(tr("invalid_workspace")));
      }
      let previous_permission = self.conversation.permission;
      if path != self.cwd {
        self.conversation.permission = Permission::Ask;
        self.grants.clear();
      }
      let previous = std::mem::replace(&mut self.cwd, path.clone());
      if self.id.is_some()
        && let Err(error) = self.save()
      {
        self.conversation.permission = previous_permission;
        self.cwd = previous;
        self.conversation.directory = Some(self.cwd.clone());
        return Err(error);
      }
      self.workspace = Some(path);
      return Ok(());
    }
    if let Some(path) = input.strip_prefix("/workspace ") {
      let path = self
        .cwd
        .join(path.trim())
        .canonicalize()
        .map_err(Failure::new)?;
      if !path.is_dir() || path.parent().is_none() {
        return Err(Failure::new(tr("invalid_workspace")));
      }
      self.cwd = path.clone();
      self.workspace = Some(path);
      self.clear();
      return Ok(());
    }
    if let Some(path) = input.strip_prefix("/read ") {
      let workspace = self
        .workspace
        .as_deref()
        .ok_or_else(|| Failure::new(tr("invalid_workspace")))?;
      self.model_output =
        argvus_ferret::workspace::read_text(workspace, Path::new(path.trim()), 32 * 1024)
          .map_err(Failure::new)?;
      return Ok(());
    }

    if let Some(title) = input.strip_prefix("/rename ") {
      self.conversation.title = title.trim().into();
      self.save()?;
      return Ok(());
    }
    if let Some(system) = input.strip_prefix("/system ") {
      self
        .conversation
        .messages
        .retain(|message| message.role != Role::System);
      if !system.trim().is_empty() {
        self
          .conversation
          .messages
          .insert(0, Message::new(Role::System, system));
      }
      self.save()?;
      return Ok(());
    }
    if input == "/delete confirm" {
      if let Some(id) = self.id
        && !self
          .history
          .delete(id, self.revision)
          .map_err(Failure::new)?
      {
        return Err(Failure::new(tr("changed")));
      }
      self.clear();
      return Ok(());
    }
    if let Some(path) = input.strip_prefix("/export ") {
      use std::io::Write;
      use std::os::unix::fs::OpenOptionsExt;
      let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(self.cwd.join(path.trim()))
        .map_err(Failure::new)?;
      writeln!(file, "# {}\n", self.conversation.title).map_err(Failure::new)?;
      for message in &self.conversation.messages {
        writeln!(file, "## {:?}\n\n{}\n", message.role, message.content).map_err(Failure::new)?;
      }
      return Ok(());
    }
    if let Some(path) = input.strip_prefix("/import ") {
      let file = Path::new(path.trim());
      if !file.is_absolute() {
        return Err(Failure::new(tr("model_hint")));
      }
      let file = file.canonicalize().map_err(Failure::new)?;
      argvus_ferret::gguf::inspect(&file).map_err(Failure::new)?;
      let path = file
        .to_str()
        .ok_or_else(|| Failure::new(tr("model_hint")))?;
      self.history.import_model(path).map_err(Failure::new)?;
      self.available_models = self.history.imported_models().map_err(Failure::new)?;
      self.model_output = path.into();
      return Ok(());
    }
    if let Some(path) = input.strip_prefix("/forget ") {
      let path = path.trim();
      self.history.forget_model(path).map_err(Failure::new)?;
      self.available_models.retain(|item| item != path);
      self.model_output.clear();
      return Ok(());
    }
    if let Some(name) = input.strip_prefix("/default ") {
      let name = name.trim();
      argvus_config_core::ConfigStore::from_environment()
        .and_then(|store| store.update("/extensions/ferret/default_model", name.into()))
        .map_err(Failure::new)?;
      self.default_model = (!name.is_empty()).then(|| name.to_owned());
      self.status = tr("settings_applied").into();
      return Ok(());
    }
    if let Some(path) = input.strip_prefix("/storage ") {
      let path = Path::new(path.trim());
      if !path.is_absolute() {
        return Err(Failure::new(tr("absolute_storage")));
      }
      let directory = path.to_string_lossy();
      argvus_config_core::ConfigStore::from_environment()
        .and_then(|store| {
          store.update(
            "/extensions/ferret/model_directory",
            directory.as_ref().into(),
          )
        })
        .map_err(Failure::new)?;
      self.model_directory = path.to_owned();
      self.status = tr("settings_applied").into();
      return Ok(());
    }
    if let Some(arguments) = input
      .strip_prefix("/set")
      .filter(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
    {
      return self.set(model_name, arguments);
    }
    let directory = self.model_directory.clone();
    let selectable = matches!(input.split_whitespace().next(), Some("/gguf" | "/model"));
    let imported = if matches!(input.trim(), "/gguf" | "/model") {
      self.history.imported_models().map_err(Failure::new)?
    } else {
      Vec::new()
    };
    let input = input.to_owned();
    let (sender, events) = mpsc::channel();
    let canceled = Arc::new(AtomicBool::new(false));
    thread::spawn(move || {
      let mut descriptions = ModelDescriptions::new();
      let mut reasoning = ModelReasoning::new();
      let result = crate::ferret_actions::run(&directory, &input, &mut descriptions);
      let result = result.map(|output| {
        if imported.is_empty() {
          output
        } else {
          let mut entries: Vec<_> = output.lines().map(str::to_owned).collect();
          entries.extend(
            imported
              .into_iter()
              .filter(|path| Path::new(path).is_file()),
          );
          entries.sort_unstable();
          entries.dedup();
          entries.join("\n")
        }
      });
      if selectable && let Ok(output) = &result {
        let ollama: Vec<String> = output
          .lines()
          .filter(|name| !Path::new(name).is_absolute())
          .map(str::to_owned)
          .collect();
        reasoning.extend(Runtime::running_ollama_reasoning(&ollama));
        for path in output.lines().filter(|path| Path::new(path).is_absolute()) {
          reasoning.insert(
            path.to_owned(),
            argvus_ferret::reasoning::Control::of_gguf(Path::new(path)),
          );
          if let Ok(metadata) = argvus_ferret::gguf::inspect(Path::new(path)) {
            let description = [
              "general.description",
              "general.name",
              "general.architecture",
            ]
            .iter()
            .filter_map(|key| metadata[key].as_str())
            .find(|value| !value.trim().is_empty());
            if let Some(value) = description {
              descriptions.insert(
                path.to_owned(),
                value.split_whitespace().collect::<Vec<_>>().join(" "),
              );
            }
          }
        }
      }
      let _ = sender.send(Update::ModelResult(
        result.map_err(|error| error.to_string()),
        selectable,
        descriptions,
        reasoning,
      ));
    });
    self.generation = Some(Generation {
      shell_worker: None,
      started: std::time::Instant::now(),
      events,
      canceled,
    });
    self.status.clear();
    Ok(())
  }

  fn cancel(&mut self) {
    if let Some(generation) = &self.generation {
      generation.canceled.store(true, Ordering::Relaxed);
      self.status = tr("canceling").into();
    }
  }

  fn poll(&mut self) -> bool {
    let mut changed = false;
    while let Some(generation) = &self.generation {
      match generation.events.try_recv() {
        Ok(Update::Shell(command, result)) => {
          self.generation = None;
          match result {
            Ok(output) => {
              if self.conversation.title.is_empty() {
                self.conversation.title = command.chars().take(72).collect();
              }
              self
                .conversation
                .messages
                .push(Message::new(Role::User, format!("!{command}")));
              self.conversation.messages.push(Message::new(
                Role::Assistant,
                format!("```text\n{output}\n```"),
              ));
              if let Err(error) = self.save() {
                self.warn(error.message().into());
              }
            }
            Err(error) => self.warn(error.to_string()),
          }
          changed = true;
        }
        Ok(Update::ToolStarted(call)) => {
          // The step acted on its reasoning; the next step thinks anew.
          self.reasoning.clear();
          self.conversation.messages.push(Message::tool_request(call));
          changed = true;
        }
        Ok(Update::ToolFinished {
          id,
          output,
          is_error,
        }) => {
          self
            .conversation
            .messages
            .push(Message::tool_result(id, output, is_error));
          if let Err(e) = self.save() {
            self.warn(e.message().into());
          }
          changed = true;
        }
        Ok(Update::TurnFinished(outcome, grants)) => {
          self.approval = None;
          self.activity.clear();
          self.grants = grants;
          let canceled = generation.canceled.load(Ordering::Relaxed);
          self.generation = None;
          if canceled {
            self.status = tr("canceled").into();
          } else if outcome.stop == Stop::Stopped {
            self.status = tr("turn_stopped").into();
          } else if let Some(error) = stop_error(&outcome.stop) {
            self.warnings.push(error.clone());
            self.status = error;
          }
          let stop = if canceled {
            Stop::Canceled
          } else {
            outcome.stop.clone()
          };
          self.last_turn = Some((stop, outcome.answer.clone()));
          // The outcome is authoritative: it replaces what was shown live.
          self.response.clear();
          self.reasoning.clear();
          let start = self.turn_start.min(self.conversation.messages.len());
          self.conversation.messages.truncate(start);
          self.conversation.messages.extend(outcome.messages);
          if let Err(error) = self.save() {
            self.warn(error.message().into());
          }
          changed = true;
        }
        Ok(Update::Approval(prompt, reply)) => {
          self.approval = Some(PendingApproval {
            prompt,
            reply,
            reason: None,
          });
          changed = true;
        }
        Ok(Update::Token(text)) => {
          changed = true;
          self.response.push_str(&text);
        }
        Ok(Update::Reasoning(text)) => {
          changed = true;
          self.reasoning.push_str(&text);
        }
        Ok(Update::Warning(message)) => {
          self.warn(message);
          changed = true;
        }
        Ok(Update::Progress(progress)) => {
          self.status = progress;
          changed = true;
        }
        Ok(Update::Activity(step)) => {
          self.activity.push(step);
          changed = true;
        }
        Ok(Update::Compacted(summary)) => {
          self.generation = None;
          self.status = tr("compacted").replace("{count}", &summary.first.to_string());
          self.conversation.summary = Some(summary);
          if let Err(error) = self.save() {
            self.warn(error.message().into());
          }
          changed = true;
        }
        Ok(Update::Benchmark(model, run)) => {
          self.generation = None;
          self.status.clear();
          self.show_benchmark(&model, &run);
          changed = true;
        }
        Ok(Update::ModelResult(result, selectable, descriptions, reasoning)) => {
          let canceled = generation.canceled.load(Ordering::Relaxed);
          self.generation = None;
          self.status.clear();
          if canceled {
            self.status = tr("canceled").into();
          } else {
            match result {
              Ok(output) => {
                if selectable {
                  self.model_descriptions = descriptions;
                  self.model_reasoning = reasoning;
                  self.available_models = output.lines().map(str::to_owned).collect();
                } else {
                  self.model_output = output;
                }
              }
              Err(error) => self.warn(error),
            }
          }
          changed = true;
        }
        Ok(Update::Finished(result)) => {
          let completed = result.is_ok();
          self.approval = None;
          self.reasoning.clear();
          self.activity.clear();
          let canceled = generation.canceled.load(Ordering::Relaxed);
          self.generation = None;
          let stop = match &result {
            _ if canceled => Stop::Canceled,
            Ok(()) => Stop::Answered,
            Err(error) => Stop::Failed(error.clone()),
          };
          self.last_turn = Some((stop, self.response.clone()));
          self.status = if canceled {
            tr("canceled").into()
          } else if let Err(error) = result {
            self.warnings.push(error.clone());
            error
          } else {
            self.status.clone()
          };
          if !self.response.is_empty() {
            let role = if completed
              && self.conversation.mode == Mode::Plan
              && !canceled
              && !self.response.trim_end().ends_with('?')
            {
              Role::Plan
            } else {
              Role::Assistant
            };
            self
              .conversation
              .messages
              .push(Message::new(role, std::mem::take(&mut self.response)));
            if let Err(error) = self.save() {
              self.warn(error.message().into());
            }
          }
          changed = true;
        }
        Err(mpsc::TryRecvError::Empty) => break,
        Err(mpsc::TryRecvError::Disconnected) => {
          self.generation = None;
          self.response.clear();
          self.reasoning.clear();
          self.warn(tr("disconnected").into());
          changed = true;
        }
      }
    }
    changed
  }

  fn pending_transcript(&self) -> String {
    let mut output = String::new();

    if !self.model_output.is_empty() {
      output.push_str(&self.model_output);
    }
    output
  }
}

type WorkerError = Box<dyn std::error::Error + Send + Sync>;

/// Reuse the cached runtime unless the model or, for GGUF models, the launch
/// settings changed. Sampling changes never restart `llama-server`.
fn ensure_runtime(
  cache: &mut Option<CachedRuntime>,
  model: &Model,
  options: &Options,
  canceled: &AtomicBool,
) -> Result<(), WorkerError> {
  let launch = matches!(model, Model::Gguf(_)).then(|| options.launch.clone());
  if cache
    .as_ref()
    .is_some_and(|(cached, started, _)| cached == model && started == &launch)
  {
    return Ok(());
  }
  cache.take();
  let runtime = Runtime::start(model, options, canceled).map_err(|error| -> WorkerError {
    // Without --device, llama.cpp picks the GPU; a weak one can fail here.
    if launch
      .as_ref()
      .is_some_and(|launch| launch.device.is_none())
    {
      format!("{error}\n{}", tr("gpu_start_hint")).into()
    } else {
      error
    }
  })?;
  *cache = Some((model.clone(), launch, runtime));
  Ok(())
}

/// Drop old turns until the request fits the prompt budget and report the
/// context use. GGUF models are counted exactly; Ollama reports usage only
/// after evaluation, so its prompt is estimated.
fn fit_context(
  runtime: &Runtime,
  model: &Model,
  options: &Options,
  messages: &mut Vec<Message>,
  current: &mut usize,
  sender: &mpsc::Sender<Update>,
) -> Result<(), WorkerError> {
  let exact = matches!(model, Model::Gguf(_));
  let budget = argvus_ferret::context::reply_budget(options, model.backend());
  let fit = argvus_ferret::context::fit(messages, current, budget, |messages| {
    if exact {
      runtime.llama_chat_tokens(messages, None)
    } else {
      Ok(argvus_ferret::context::estimate_tokens(messages))
    }
  })?
  .ok_or_else(|| WorkerError::from(tr("context_full")))?;
  if fit.omitted > 0 {
    let _ = sender.send(Update::Warning(format!(
      "{}: {}",
      tr("omitted"),
      fit.omitted
    )));
  }
  let key = if exact {
    "context"
  } else {
    "estimated_context"
  };
  let _ = sender.send(Update::Progress(format!(
    "{}: {}/{budget} · {}: {}",
    tr(key),
    fit.tokens,
    tr("omitted"),
    fit.omitted,
  )));
  Ok(())
}

/// Speed line shown after a response, in the form printed by `llama-cli`,
/// followed by the context the conversation now occupies.
fn metrics_progress(metrics: &argvus_ferret::inference::Metrics, context: u32) -> Option<String> {
  metrics_line(metrics, context, tr("turn_metrics"), tr("context_usage"))
}

/// Fill the `{prompt}`/`{generation}` speed and `{used}`/`{total}` context
/// templates. Missing rates show as a dash.
fn metrics_line(
  metrics: &argvus_ferret::inference::Metrics,
  context: u32,
  speed: &str,
  usage: &str,
) -> Option<String> {
  let used = metrics.context_tokens();
  if metrics.prompt_tokens_per_second.is_none()
    && metrics.output_tokens_per_second.is_none()
    && used.is_none()
  {
    return None;
  }
  let rate = |value: Option<f64>| value.map_or_else(|| "—".to_owned(), |rate| format!("{rate:.1}"));
  let mut line = speed
    .replace("{prompt}", &rate(metrics.prompt_tokens_per_second))
    .replace("{generation}", &rate(metrics.output_tokens_per_second));
  if let Some(used) = used {
    line.push_str(" · ");
    line.push_str(
      &usage
        .replace("{used}", &used.to_string())
        .replace("{total}", &context.to_string()),
    );
  }
  Some(line)
}

fn inference_lock(path: &Path) -> Result<std::fs::File, WorkerError> {
  use std::os::fd::AsRawFd;
  use std::os::unix::fs::OpenOptionsExt;

  let file = std::fs::OpenOptions::new()
    .write(true)
    .create(true)
    .truncate(false)
    .mode(0o600)
    .custom_flags(libc::O_NOFOLLOW)
    .open(path)?;
  // SAFETY: flock receives a live file descriptor and stores no references.
  if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
    return Err(tr("inference_busy").into());
  }
  Ok(file)
}

#[cfg(test)]
mod tests {
  use super::*;
  use argvus_ferret::inference::Metrics;

  #[test]
  fn small_contexts_warn_only_in_plan_and_build() {
    assert_eq!(small_context_warning(Mode::Chat, 2048), None);
    assert_eq!(small_context_warning(Mode::Build, 8192), None);
    assert!(small_context_warning(Mode::Plan, 4096).is_some());
    assert!(small_context_warning(Mode::Build, 8191).is_some());
  }

  #[test]
  fn small_models_are_pointed_to_chat_mode_once_their_size_is_known() {
    assert_eq!(small_model_warning("qwen2.5:7b", Some(7_000_000_000)), None);
    assert_eq!(small_model_warning("custom", None), None);
    let warning = small_model_warning(
      "/models/Qwen2.5-3B-Instruct-Q4_K_M.gguf",
      Some(3_085_938_688),
    )
    .unwrap();
    assert!(
      warning.contains("Qwen2.5-3B-Instruct-Q4_K_M.gguf"),
      "{warning}"
    );
    assert!(!warning.contains("/models"), "{warning}");
    assert!(warning.contains("3.1B"), "{warning}");
  }

  #[test]
  fn every_catalog_keeps_the_stop_and_warning_placeholders() {
    let locales = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/locales");
    let mut checked = 0;
    for entry in std::fs::read_dir(locales).unwrap() {
      let path = entry.unwrap().path().join("ferret.json");
      let catalog: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
      for (key, placeholder) in [
        ("context_small", "{context}"),
        ("step_limit", "{steps}"),
        ("repeated_call", "{tool}"),
        ("diff_more_lines", "{lines}"),
        ("agent_unknown", "{name}"),
        ("agent_invalid", "{name}"),
        ("agent_invalid", "{error}"),
        ("agent_selected", "{name}"),
        ("agent_model_switch", "{name}"),
        ("agent_model_switch", "{model}"),
        ("compacted", "{count}"),
        ("bench_tokens", "{prompt}"),
        ("bench_tokens", "{generation}"),
        ("undone", "{count}"),
        ("checkpoint_failed", "{error}"),
        ("hooks_invalid", "{error}"),
        ("mcp_invalid", "{error}"),
        ("mcp_failed", "{name}"),
        ("mcp_failed", "{error}"),
        ("small_model", "{model}"),
        ("small_model", "{size}"),
        ("thought", "{lines}"),
      ] {
        let text = catalog[key].as_str().unwrap_or_default();
        assert!(text.contains(placeholder), "{} {key}", path.display());
      }
      checked += 1;
    }
    assert_eq!(checked, 18);
    // Every catalog has every key of the English one, as `argvus i18n
    // validate` checks.
    assert_eq!(
      argvus_i18n::validate_catalogs(Path::new(locales), None),
      Ok(())
    );
  }

  #[test]
  fn metrics_show_speed_like_llama_cli_and_the_context_use() {
    let metrics = Metrics {
      prompt_tokens: Some(12),
      cached_tokens: Some(30),
      output_tokens: Some(5),
      prompt_tokens_per_second: Some(42.71),
      output_tokens_per_second: Some(14.84),
    };
    let speed = "[ Prompt: {prompt} t/s | Generation: {generation} t/s ]";
    let usage = "Context: {used}/{total}";
    assert_eq!(
      metrics_line(&metrics, 4096, speed, usage).as_deref(),
      Some("[ Prompt: 42.7 t/s | Generation: 14.8 t/s ] · Context: 47/4096")
    );
    let speed_only = Metrics {
      output_tokens_per_second: Some(9.0),
      ..Metrics::default()
    };
    assert_eq!(
      metrics_line(&speed_only, 4096, speed, usage).as_deref(),
      Some("[ Prompt: — t/s | Generation: 9.0 t/s ]")
    );
    assert_eq!(metrics_line(&Metrics::default(), 4096, speed, usage), None);
  }

  #[test]
  fn tool_logs_show_the_title_and_hide_successful_edit_output() {
    let call = |name: &str, arguments: serde_json::Value| ToolCall {
      id: "call_0".into(),
      name: name.into(),
      arguments,
    };
    let read = call("read", serde_json::json!({"path": "a.txt"}));
    assert_eq!(
      tool_log(&read, &Message::tool_result("call_0", "alpha", false)),
      "Read a.txt\nalpha"
    );
    let write = call("write", serde_json::json!({"path": "b", "content": "x"}));
    assert_eq!(
      tool_log(
        &write,
        &Message::tool_result("call_0", "Wrote b\n+x", false)
      ),
      "Write b"
    );
    assert_eq!(
      tool_log(
        &write,
        &Message::tool_result("call_0", "Tool failed: no", true)
      ),
      "Write b\nTool failed: no"
    );
    let shell = call("shell", serde_json::json!({"command": "a\nb"}));
    assert_eq!(tool_title(&shell), "Shell a\\nb");
    let edit = call(
      "edit",
      serde_json::json!({"path": "c.rs", "old_string": "a", "new_string": "b"}),
    );
    assert_eq!(
      tool_log(
        &edit,
        &Message::tool_result("call_0", "Edited c.rs\n-a\n+b", false)
      ),
      "Edit c.rs"
    );
    let page = call("read", serde_json::json!({"path": "a.txt", "offset": "41"}));
    assert_eq!(tool_title(&page), "Read a.txt @41");
    let grep = call(
      "grep",
      serde_json::json!({"pattern": "fn\tmain", "path": "src"}),
    );
    assert_eq!(tool_title(&grep), "Grep fn\\tmain in src");
    assert_eq!(
      tool_title(&call("glob", serde_json::json!({"pattern": "**/*.rs"}))),
      "Glob **/*.rs"
    );
  }

  #[test]
  fn approval_diffs_are_cut_after_forty_lines() {
    let short = "--- a/x\n+++ b/x\n-a\n+b\n";
    assert_eq!(approval_preview(short), short.trim_end());
    let long: String = (0..50).map(|line| format!("+{line}\n")).collect();
    let preview = approval_preview(&long);
    assert_eq!(preview.lines().count(), PREVIEW_LINES + 1);
    assert!(preview.lines().nth(PREVIEW_LINES - 1).unwrap() == "+39");
  }

  #[test]
  fn hash_names_an_agent_only_before_a_task() {
    assert_eq!(
      agent_prefix("#reviewer check  the diff "),
      Some(("reviewer", "check  the diff"))
    );
    assert_eq!(agent_prefix("#reviewer\nlook"), Some(("reviewer", "look")));
    assert_eq!(agent_prefix("#reviewer"), None);
    assert_eq!(agent_prefix("#reviewer   "), None);
    assert_eq!(agent_prefix("# Title"), None);
    assert_eq!(agent_prefix("#a/b task"), None);
    assert_eq!(agent_prefix("see #reviewer task"), None);
    assert_eq!(
      model_from(" /models/a.gguf "),
      Some(Model::Gguf("/models/a.gguf".into()))
    );
    assert_eq!(model_from("qwen3"), Some(Model::Ollama("qwen3".into())));
    assert_eq!(model_from(" "), None);
  }

  #[test]
  fn delegated_steps_show_under_the_agent_name() {
    let call = ToolCall {
      id: "call_0".into(),
      name: "delegate".into(),
      arguments: serde_json::json!({"agent": "explorer", "task": "Find the parser\nand more"}),
    };
    assert_eq!(tool_title(&call), "Delegate explorer · Find the parser");
    let read = ToolCall {
      id: "call_1".into(),
      name: "read".into(),
      arguments: serde_json::json!({"path": "src/lib.rs"}),
    };
    let nested = |event| AgentEvent::Subagent {
      agent: "explorer".into(),
      event: Box::new(event),
    };
    let updates = agent_updates(nested(AgentEvent::ToolStarted(read)), 4096);
    assert!(matches!(
      updates.as_slice(),
      [Update::Activity(step)] if step == "explorer · Read src/lib.rs"
    ));
    let metrics = argvus_ferret::inference::Metrics {
      output_tokens_per_second: Some(9.0),
      ..Default::default()
    };
    let updates = agent_updates(nested(AgentEvent::Metrics(metrics)), 4096);
    assert!(matches!(
      updates.as_slice(),
      [Update::Progress(progress)] if progress.starts_with("explorer · ")
    ));
    let answer = agent_updates(nested(AgentEvent::Text("hidden".into())), 4096);
    assert!(answer.is_empty());
    // The agent's own reasoning streams; a delegated agent's stays hidden.
    let thinking = agent_updates(AgentEvent::Reasoning("Let me see".into()), 4096);
    assert!(matches!(
      thinking.as_slice(),
      [Update::Reasoning(text)] if text == "Let me see"
    ));
    let nested_thinking = agent_updates(nested(AgentEvent::Reasoning("inner".into())), 4096);
    assert!(nested_thinking.is_empty());
  }

  #[test]
  fn approvals_of_delegated_agents_name_the_agent() {
    let call = ToolCall {
      id: "call_0".into(),
      name: "write".into(),
      arguments: serde_json::json!({"path": "a.txt", "content": "x"}),
    };
    let ask = |agent| {
      let (sender, updates) = mpsc::channel();
      let prompt = ApprovalPrompt {
        reason: ApprovalReason::Confirm,
        call: &call,
        project: Path::new("/project"),
        target: None,
        preview: None,
        agent,
      };
      let canceled = AtomicBool::new(true);
      let reply = ChannelApprover { sender: &sender }.ask(&prompt, &canceled);
      assert!(matches!(reply, ApprovalReply::Canceled));
      match updates.try_recv() {
        Ok(Update::Approval(text, _)) => text,
        _ => panic!("no approval"),
      }
    };
    let own = ask(None);
    assert_eq!(ask(Some("coder")), format!("coder · {own}"));
  }
}

#[cfg(test)]
mod live_agent_tests {
  use super::*;

  #[test]
  #[ignore = "requires ARGVUS_TEST_AGENT_MODEL and isolated XDG_DATA_HOME"]
  fn local_model_implements_plan() {
    let model = std::env::var("ARGVUS_TEST_AGENT_MODEL").unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut chat = Chat::open(Some(root.path().into()), root.path()).unwrap();
    chat.settings.global.launch.context = Some(4096);
    chat.settings.global.ollama.num_ctx = Some(4096);
    chat.settings.global.sampling.temperature = Some(0.0);
    let run = |chat: &mut Chat, input: &str| {
      if input.is_empty() {
        chat.implement_plan(&model).unwrap();
      } else {
        chat.submit(&model, input).unwrap();
      }
      let start = std::time::Instant::now();
      while chat.generation.is_some() {
        chat.poll();
        assert!(start.elapsed().as_secs() < 240);
        if chat.approval.is_some() {
          chat.answer(ApprovalReply::Declined(String::new()));
        }
        thread::sleep(std::time::Duration::from_millis(25));
      }
      eprintln!(
        "Status: {}. Last: {:?}",
        chat.status,
        chat.conversation.messages.last()
      );
    };
    assert_eq!(chat.conversation.mode, Mode::Chat);
    chat.action(&model, "/plan").unwrap();
    run(
      &mut chat,
      "Plan to create hello.txt containing hello. Give a short plan.",
    );
    assert!(!root.path().join("hello.txt").exists());
    assert_eq!(chat.conversation.messages.last().unwrap().role, Role::Plan);
    run(&mut chat, "");
    assert_eq!(
      std::fs::read_to_string(root.path().join("hello.txt"))
        .unwrap()
        .trim(),
      "hello"
    );
  }
}
