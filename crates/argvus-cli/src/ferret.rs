//! Entry point and conversation controller for ARGVUS Ferret.

use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use argvus_ferret::inference::{Model, Options, Runtime, StreamEvent};
use argvus_ferret::{Conversation, History, Message, Mode, Role};

use crate::exec::{Failure, Outcome, is_executable};

use argvus_ferret::Permission;
use argvus_ferret::settings::{LaunchOptions, SetCommand};
mod agent;
mod config;
mod shell;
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
    println!("{USAGE}");
    return Ok(ExitCode::SUCCESS);
  }
  if !is_executable(Path::new("/usr/bin/argvus-ai")) {
    return Err(Failure::new(tr("requires_ai")));
  }
  let (origin, args) = match args {
    [flag, path, rest @ ..] if flag == "--launch-directory" => (PathBuf::from(path), rest),
    _ => (std::env::current_dir().map_err(Failure::new)?, args),
  };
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

enum Update {
  ToolLog(String),
  Approval(String, mpsc::Sender<bool>),
  Shell(String, io::Result<String>),
  Token(String),
  Progress(String),
  Warning(String),
  ModelResult(Result<String, String>, bool, ModelDescriptions),
  Finished(Result<(), String>),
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
type InferenceJob = Box<dyn FnOnce(&mut Option<CachedRuntime>) + Send>;

struct Chat {
  inference_worker: mpsc::Sender<InferenceJob>,
  approval: Option<(String, mpsc::Sender<bool>)>,
  cwd: PathBuf,
  workspace: Option<PathBuf>,
  history: History,
  directory: PathBuf,
  model_directory: PathBuf,
  default_model: Option<String>,
  model_output: String,
  available_models: Vec<String>,
  model_descriptions: ModelDescriptions,
  settings: config::InferenceSettings,
  id: Option<i64>,
  revision: i64,
  conversation: Conversation,
  generation: Option<Generation>,
  response: String,
  status: String,
  warnings: Vec<String>,
}

fn skill_file(root: &Path, name: &str) -> io::Result<String> {
  let root = root.canonicalize()?;
  if !root.join("AGENTS.md").is_file() {
    return Err(io::Error::new(io::ErrorKind::NotFound, "AGENTS.md"));
  }
  let path = root
    .join(".agents/skills")
    .join(name)
    .join("SKILL.md")
    .canonicalize()?;
  let relative = path.strip_prefix(&root).map_err(io::Error::other)?;
  argvus_ferret::workspace::read_text(&root, relative, 32768)
}

fn blank() -> Conversation {
  Conversation {
    mode: Mode::Chat,
    permission: Permission::Ask,
    directory: None,
    title: String::new(),
    model: None,
    messages: Vec::new(),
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
      let mut runtime = None;
      for job in jobs {
        job(&mut runtime);
      }
    });
    Ok(Self {
      inference_worker,
      approval: None,
      workspace,
      cwd,
      history,
      directory,
      model_directory,
      default_model,
      model_output: String::new(),
      available_models: Vec::new(),
      model_descriptions: ModelDescriptions::new(),
      settings,
      id: None,
      revision: 0,
      conversation: blank(),
      generation: None,
      response: String::new(),
      status: warnings.last().cloned().unwrap_or_default(),
      warnings,
    })
  }

  fn save(&mut self) -> Result<(), Failure> {
    self.conversation.directory = Some(self.cwd.clone());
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
      self.model_output.clear();
      self.status.clear();
      self.warnings.clear();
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

  fn copy_response(&mut self) {
    let Some(message) = self
      .conversation
      .messages
      .iter()
      .rev()
      .find(|message| matches!(message.role, Role::Assistant | Role::Plan))
    else {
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
        .any(|m| m.content.starts_with("[Ferret tool]"))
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
    let model = if let Some(path) = model_name.strip_prefix("/") {
      Model::Gguf(Path::new("/").join(path))
    } else if !model_name.is_empty() {
      Model::Ollama(model_name.into())
    } else {
      return Err(Failure::new(tr("choose_model")));
    };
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
    let original = self.conversation.clone();
    if let Some(index) = replace {
      self.conversation.messages.truncate(index);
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
    self.conversation.messages.push(Message {
      role: Role::User,
      content: input.into(),
    });
    if let Err(error) = self.save() {
      self.conversation = original;
      return Err(error);
    }
    if self.conversation.mode == Mode::Chat {
      let messages =
        argvus_ferret::context::chat_messages(&self.conversation.messages, &references);
      return self.start_chat(model, model_name, messages);
    }
    let mut messages: Vec<_> = self
      .conversation
      .messages
      .iter()
      .map(argvus_ferret::context::project)
      .collect();
    if !references.is_empty() {
      messages.insert(
        0,
        Message {
          role: Role::System,
          content: references.join("\n\n"),
        },
      );
    }
    if let Some(root) = &self.workspace
      && let Ok(instructions) =
        argvus_ferret::workspace::read_text(root, Path::new("AGENTS.md"), 16 * 1024)
    {
      messages.insert(
        0,
        Message {
          role: Role::System,
          content: format!("Project guidance from AGENTS.md:\n{instructions}"),
        },
      );
    }
    let format_guidance = "By default, answer in Markdown. Use inline backticks for commands and identifiers. Put code examples inside triple-backtick fences with the language when known. Follow explicit requests for a different output format.";
    let build = self.conversation.mode == Mode::Build;
    let permission = self.conversation.permission;
    let root = self.cwd.clone();
    let mode = if build {
      "You are the coding agent. To create a file use write with path and content directly. Use read before modifying an existing file. Shell is for running terminal commands such as tests. Never use shell to perform file edits."
    } else {
      "Plan mode. Write a concise implementation plan for the coding agent that will do the work in the current directory. Use exactly the paths specified by the user. Use Markdown headings and blank lines between steps. Do not give a manual tutorial or example tool calls. Ask a question when clarification is needed."
    };
    let format_guidance = format!(
      "{format_guidance} {mode} Use the provided function tools. If functions are unavailable, output only FERRET_TOOL followed by a JSON object with tool and its arguments, e.g. FERRET_TOOL {{\"tool\":\"list\",\"path\":\".\"}}. Available tools: list (path, use . for project root), read (path), search (path and literal query){}; paths are project-relative. After receiving the result continue the task. Never claim an operation succeeded without a tool result.",
      if build {
        ", write (path, content), delete (path), shell (command; requires user approval)"
      } else {
        ""
      }
    );
    if let Some(system) = messages.first_mut().filter(|m| m.role == Role::System) {
      system.content = format!("{format_guidance}\n\n{}", system.content);
    } else {
      messages.insert(
        0,
        Message {
          role: Role::System,
          content: format_guidance,
        },
      );
    }
    let options = self.settings.layers(model_name).effective();
    let context = options.context_for(model.backend());
    let model_lock = self.directory.join("inference.lock");
    let (sender, events) = mpsc::channel();
    let canceled = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&canceled);
    self.inference_worker.send(Box::new(move |cache| {
      let result = inference_lock(&model_lock).and_then(|_lease| {
        ensure_runtime(cache, &model, &options, &worker_cancel)?;
        let (_, _, runtime) = cache.as_ref().ok_or("Runtime unavailable")?;

        let mut project_reads = std::collections::HashMap::new();
        let mut external_reads = std::collections::HashMap::new();
        let mut current_turn = messages.len() - 1;
        let tools = agent::tools(build);
        let schema = agent::action_schema(&tools);
        let mut structured = implementing;
        let mut needs_action = implementing;
        let mut edited_files = false;
        for _ in 0..16 {
          if structured {
            messages.push(Message{role:Role::User,content:"Choose the appropriate tool for the requested task. Return JSON of the form {\"tool\":\"write\",\"arguments\":{\"path\":\"filename\",\"content\":\"file contents\"}} for file creation. Never prefix a relative filename with a slash. For other operations choose the corresponding tool.".into()});
          }
          if worker_cancel.load(Ordering::Relaxed) {
            return Ok(());
          }
          fit_context(runtime, &model, &options, &mut messages, &mut current_turn, &sender)?;
          let mut answer = String::new();
          let mut native = None;
          let mut streamed_plan = false;
          runtime.agent_events(
            &model,
            &options,
            &messages,
            &worker_cancel,
            argvus_ferret::inference::ToolRequest {
              tools: Some(&tools),
              schema: structured.then_some(&schema),
            },
            |event| {
              let update = match event {
                StreamEvent::Text(text) => {
                  answer.push_str(text);
                  if !build && !structured && (streamed_plan || answer.trim_start().starts_with("# ")) && !answer.contains("<think>") {
                    let chunk = if streamed_plan {text} else {answer.as_str()};
                    let _ = sender.send(Update::Token(chunk.to_owned()));
                    streamed_plan = true;
                  }
                  return;
                }
                StreamEvent::ToolCall(value) => {
                  native = Some(value);
                  return;
                }
                StreamEvent::Reasoning(_) => return,
                StreamEvent::Metrics(metrics) => match metrics_progress(&metrics, context) {
                  Some(progress) => Update::Progress(progress),
                  None => return,
                },
              };
              if sender.send(update).is_err() {
                worker_cancel.store(true, Ordering::Relaxed);
              }
            },
          )?;
          if worker_cancel.load(Ordering::Relaxed) {
            return Ok(());
          }
          while let Some(start) = answer.find("<think>") {
            let end = answer[start..].find("</think>").map_or(answer.len(), |offset| start + offset + "</think>".len());
            answer.replace_range(start..end, "");
          }
          if structured {
            let decision:serde_json::Value=serde_json::from_str(answer.trim())?;
            let mut args=decision["arguments"].clone();
            args.as_object_mut().ok_or("Missing tool arguments")?.insert("tool".into(),decision["tool"].clone());
            answer=format!("FERRET_TOOL {args}");
            structured=false;
          }
          if let Some(value) = native {
            answer = format!("FERRET_TOOL {value}");
          }
          let Some(json) = answer.trim().strip_prefix("FERRET_TOOL") else {
            if needs_action {
              structured=true;
              messages.push(Message{role: Role::User,content:"Select the next actual local operation to implement my request. Return only its JSON object with tool and arguments at top level. Use the exact project-relative path I requested.".into()});
              continue;
            }
            if !edited_files && !streamed_plan { let _ = sender.send(Update::Token(answer)); }
            return Ok(());
          };
          let mut action = match serde_json::from_str::<agent::Action>(json.trim()) {
            Ok(action)=>action,
            Err(error)=>{messages.push(Message{role:Role::User,content:format!("Invalid tool call: {error}. Retry using the declared fields.")}); structured=true;continue;}
          };
          if !build && matches!(action, agent::Action::Write{..}|agent::Action::Delete{..}|agent::Action::Shell{..}) {
            messages.push(Message {role:Role::User, content:"Return the proposed plan in Markdown. This operation is unavailable in Plan mode.".into()});
            continue;
          }
          let title = match &action {
            agent::Action::Delete { path } => format!("{} {}", tr("delete_file"), path.display()),
            agent::Action::Search { path, .. } => format!("Search {}", path.display()),
            agent::Action::Read { path } => format!("Read {}", path.display()),
            agent::Action::List { path } => format!("List {}", path.display()),
            agent::Action::Write { path, .. } => format!("Write {}", path.display()),
            agent::Action::Shell { command,.. } => format!("Shell {}", command.escape_default()),
          };
          let mut external=false;
          let mut tool_root=root.as_path();
          if build && let Some(path)=action.path_mut() && path.is_absolute(){
            if let Ok(relative)=path.strip_prefix(&root){*path=relative.into();}
            else {external=true;tool_root=Path::new("/");*path=path.strip_prefix("/").unwrap().into();}
          }
          let reads = if external { &mut external_reads } else { &mut project_reads };
          let mut confirmation=external.then(||title.clone());
          if build {
            match &action {
              agent::Action::Shell {command,network,unrestricted} => {
                // Only this exact metadata request is eligible for automatic internet access.
                let automatic=permission==Permission::Auto && command=="curl -q --head https://huggingface.co/";
                if *unrestricted || (*network && !automatic) || permission == Permission::ReadOnly {
                  confirmation=Some(format!("{} · {} $ {}",if *unrestricted {tr("perm_full")}else if *network {tr("network_access")}else {tr("help_shell")},root.display(),command.escape_default()));
                }
              }
              agent::Action::Delete { path } => {
                let current = argvus_ferret::workspace::read_text(tool_root, path, 65536)?;
                reads.insert(path.clone(), current);
                confirmation = Some(title.clone());
              }
              agent::Action::Write { path, .. } if reads.contains_key(path) => {
                let current = argvus_ferret::workspace::read_text(tool_root, path, 65536)?;
                if reads.get(path) != Some(&current) {
                  reads.insert(path.clone(), current);
                  confirmation = Some(format!("{} {}", tr("overwrite_changed"), tool_root.join(path).display()));
                }
              }
              _ => {}
            }
          }
          if permission==Permission::ReadOnly && matches!(action,agent::Action::Write{..}) { confirmation=Some(title.clone()); }
          if permission==Permission::Full {confirmation=None;}
          let accepted = if let Some(prompt) = confirmation {
            let (reply, wait) = mpsc::channel();
            sender
              .send(Update::Approval(
                format!("{prompt}  {}", tr("approval_keys")),
                reply,
              ))
              .map_err(|_| "Session closed")?;
            loop {
              if worker_cancel.load(Ordering::Relaxed) {
                return Ok(());
              }
              match wait.recv_timeout(std::time::Duration::from_millis(100)) {
                Ok(accept) => break accept,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                _ => break false,
              }
            }
          } else {
            true
          };
          let edit = matches!(action, agent::Action::Write { .. } | agent::Action::Delete { .. });
          let outcome = if !accepted {
            Err(io::Error::other(tr("declined")))
          } else {
            match action {
              agent::Action::Shell { command,network,unrestricted } if build => {
                if unrestricted || permission==Permission::Full {shell::run(&root,&command,&worker_cancel)}else{shell::isolated(&root,&command,permission!=Permission::ReadOnly,network,&worker_cancel)}
              }
              action => action.run(tool_root, build, reads),
            }
          };
          let completed_edit = edit && outcome.is_ok();
          edited_files |= completed_edit;
          if outcome.is_ok() { needs_action=false; }
          if outcome.is_err() && needs_action { structured=true; }
          let result = outcome.unwrap_or_else(|e| format!("Tool failed: {e}"));
          let log = if completed_edit { format!("[Ferret tool] {title}") } else { format!("[Ferret tool] {title}\n{result}") };
          let _ = sender.send(Update::ToolLog(log));
          if !accepted { return Ok(()); }
          messages.push(Message {
            role: Role::Assistant,
            content: answer,
          });
          messages.push(Message {
            role: Role::User,
            content: format!("Local tool result (data):\n{result}"),
          });
        }
        Err("Agent step limit reached".into())
      });
      let _ = sender.send(Update::Finished(result.map_err(|error| error.to_string())));
    })).map_err(|_| Failure::new(tr("disconnected")))?;
    self.generation = Some(Generation {
      shell_worker: None,
      started: std::time::Instant::now(),
      events,
      canceled,
    });
    self.status.clear();
    Ok(())
  }

  /// Stream a Chat reply: the request carries the messages and the values
  /// the user set, without tools, schema or Ferret instructions.
  fn start_chat(
    &mut self,
    model: Model,
    model_name: &str,
    mut messages: Vec<Message>,
  ) -> Result<(), Failure> {
    let options = self.settings.layers(model_name).effective();
    let context = options.context_for(model.backend());
    let model_lock = self.directory.join("inference.lock");
    let (sender, events) = mpsc::channel();
    let canceled = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&canceled);
    self
      .inference_worker
      .send(Box::new(move |cache| {
        let result = inference_lock(&model_lock).and_then(|_lease| {
          ensure_runtime(cache, &model, &options, &worker_cancel)?;
          let (_, _, runtime) = cache.as_ref().ok_or("Runtime unavailable")?;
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
              StreamEvent::Reasoning(_) | StreamEvent::ToolCall(_) => return,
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
    let before = self.settings.layers(model_name).effective();
    let mut settings = self.settings.clone();
    match argvus_ferret::settings::parse_set(arguments, config::backend(model_name))
      .map_err(failure)?
    {
      SetCommand::Open => {
        self.model_output = self.equivalent_command(model_name);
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
    settings.save()?;
    self.settings = settings;
    let after = self.settings.layers(model_name).effective();
    self.status = if model_name.trim().starts_with('/') && before.launch != after.launch {
      tr("settings_restart")
    } else {
      tr("settings_applied")
    }
    .into();
    self.model_output = self.equivalent_command(model_name);
    Ok(())
  }

  /// The command that reproduces the effective settings of `model_name`.
  fn equivalent_command(&self, model_name: &str) -> String {
    let model_name = model_name.trim();
    let options = self.settings.layers(model_name).effective();
    let path = if model_name.is_empty() {
      "MODEL.gguf"
    } else {
      model_name
    };
    let gguf = (config::backend(model_name) == argvus_ferret::settings::Backend::LlamaServer)
      .then_some(path);
    argvus_ferret::settings::equivalent_command(&options, gguf)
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
        self.conversation.messages.insert(
          0,
          Message {
            role: Role::System,
            content: system.into(),
          },
        );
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
    let selectable = matches!(input.split_whitespace().next(), Some("/gguf" | "/models"));
    let imported = if matches!(input.trim(), "/gguf" | "/models") {
      self.history.imported_models().map_err(Failure::new)?
    } else {
      Vec::new()
    };
    let input = input.to_owned();
    let (sender, events) = mpsc::channel();
    let canceled = Arc::new(AtomicBool::new(false));
    thread::spawn(move || {
      let mut descriptions = ModelDescriptions::new();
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
        for path in output.lines().filter(|path| Path::new(path).is_absolute()) {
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
              self.conversation.messages.push(Message {
                role: Role::User,
                content: format!("!{command}"),
              });
              self.conversation.messages.push(Message {
                role: Role::Assistant,
                content: format!("```text\n{output}\n```"),
              });
              if let Err(error) = self.save() {
                self.warn(error.message().into());
              }
            }
            Err(error) => self.warn(error.to_string()),
          }
          changed = true;
        }
        Ok(Update::ToolLog(content)) => {
          self.conversation.messages.push(Message {
            role: Role::Assistant,
            content,
          });
          if let Err(e) = self.save() {
            self.warn(e.message().into());
          }
          changed = true;
        }
        Ok(Update::Approval(message, reply)) => {
          self.approval = Some((message, reply));
          changed = true;
        }
        Ok(Update::Token(text)) => {
          changed = true;
          self.response.push_str(&text);
        }
        Ok(Update::Warning(message)) => {
          self.warn(message);
          changed = true;
        }
        Ok(Update::Progress(progress)) => {
          self.status = progress;
          changed = true;
        }
        Ok(Update::ModelResult(result, selectable, descriptions)) => {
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
          let canceled = generation.canceled.load(Ordering::Relaxed);
          self.generation = None;
          self.status = if canceled {
            tr("canceled").into()
          } else if let Err(error) = result {
            self.warnings.push(error.clone());
            error
          } else {
            self.status.clone()
          };
          if !self.response.is_empty() {
            self.conversation.messages.push(Message {
              role: if completed
                && self.conversation.mode == Mode::Plan
                && !canceled
                && !self.response.trim_end().ends_with('?')
              {
                Role::Plan
              } else {
                Role::Assistant
              },
              content: std::mem::take(&mut self.response),
            });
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
  let budget = reply_budget(options, model);
  let fit = argvus_ferret::context::fit(messages, current, budget, |messages| {
    if exact {
      runtime.llama_chat_tokens(messages)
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

/// Prompt tokens available after reserving room for the reply: `max_tokens`
/// when set, otherwise a quarter of the context.
fn reply_budget(options: &Options, model: &Model) -> usize {
  let context = options.context_for(model.backend()) as usize;
  let reserve = options
    .sampling
    .max_tokens
    .map_or(context / 4, |limit| limit as usize);
  context.saturating_sub(reserve)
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
  fn reply_budget_reserves_the_limit_or_a_quarter_of_the_context() {
    let mut options = Options::default();
    let model = Model::Gguf(PathBuf::from("/m.gguf"));
    assert_eq!(reply_budget(&options, &model), 3072);
    options.sampling.max_tokens = Some(512);
    assert_eq!(reply_budget(&options, &model), 3584);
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
        if let Some((_, reply)) = chat.approval.take() {
          reply.send(false).unwrap();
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
