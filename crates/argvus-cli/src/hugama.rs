//! Entry point and conversation controller for ARGVUS Hugama.

use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use argvus_hugama::inference::{Model, Options, Runtime, StreamEvent};
use argvus_hugama::{Conversation, History, Message, Role};

use crate::exec::{Failure, Outcome, is_executable};

mod shell;
mod tui_frontend;

const USAGE: &str = "argvus hugama [--workspace DIRECTORY]";

fn tr(key: &str) -> &'static str {
  static LANGUAGE: std::sync::OnceLock<argvus_i18n::Lang> = std::sync::OnceLock::new();
  let language =
    LANGUAGE.get_or_init(|| argvus_i18n::Lang::for_domain(&argvus_i18n::user_locale(), "hugama"));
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
    crate::dispatch::picker_terminal("hugama", &arguments)
  }
}

type ModelDescriptions = std::collections::HashMap<String, String>;

enum Update {
  Shell(String, io::Result<String>),
  Token(String),
  Reasoning(String),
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

struct Chat {
  build_mode: bool,
  cwd: PathBuf,
  workspace: Option<PathBuf>,
  history: History,
  directory: PathBuf,
  model_directory: PathBuf,
  default_model: Option<String>,
  model_output: String,
  available_models: Vec<String>,
  model_descriptions: ModelDescriptions,
  options: Options,
  id: Option<i64>,
  revision: i64,
  conversation: Conversation,
  generation: Option<Generation>,
  response: String,
  reasoning: String,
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
  argvus_hugama::workspace::read_text(&root, relative, 32768)
}

fn blank() -> Conversation {
  Conversation {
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
    let directory = root.join("argvus/prompt");
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
      .recursive(true)
      .mode(0o700)
      .create(&directory)
      .map_err(Failure::new)?;
    let history = History::open(&directory.join("history.sqlite3")).map_err(Failure::new)?;
    let configuration = argvus_config_core::ConfigStore::from_environment()
      .and_then(|store| store.load_effective())
      .map_err(Failure::new)?;
    let options = configuration
      .get("/extensions/prompt/inference")
      .cloned()
      .map(serde_json::from_value)
      .transpose()
      .map_err(Failure::new)?
      .unwrap_or_default();
    let model_directory = configuration
      .get("/extensions/prompt/model_directory")
      .and_then(serde_json::Value::as_str)
      .map(PathBuf::from)
      .filter(|path| path.is_absolute())
      .unwrap_or_else(|| directory.join("models"));
    let default_model = configuration
      .get("/extensions/prompt/default_model")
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
    Ok(Self {
      build_mode: false,
      workspace,
      cwd,
      history,
      directory,
      model_directory,
      default_model,
      model_output: String::new(),
      available_models: Vec::new(),
      model_descriptions: ModelDescriptions::new(),
      options,
      id: None,
      revision: 0,
      conversation: blank(),
      generation: None,
      response: String::new(),
      reasoning: String::new(),
      status: String::new(),
      warnings: Vec::new(),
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
      self.reasoning.clear();
      self.model_output.clear();
      self.status.clear();
      self.warnings.clear();
    }
  }

  fn warn(&mut self, error: String) {
    self.status.clone_from(&error);
    self.warnings.push(error);
  }

  fn copy_response(&mut self) {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let Some(message) = self
      .conversation
      .messages
      .iter()
      .rev()
      .find(|message| message.role == Role::Assistant)
    else {
      return;
    };
    let result = (|| -> io::Result<()> {
      let mut process = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
      if let Some(mut input) = process.stdin.take() {
        input.write_all(message.content.as_bytes())?;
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
    if command == "/retry" || edit.is_some() {
      let index = self
        .conversation
        .messages
        .iter()
        .rposition(|message| message.role == Role::User)
        .ok_or_else(|| Failure::new(tr("no_user_turn")))?;
      let input = edit
        .unwrap_or(&self.conversation.messages[index].content)
        .to_owned();
      return self.send_message(model_name, &input, Some(index));
    }
    if input.starts_with('/') {
      return self.action(input.trim());
    }
    self.send_message(model_name, input, None)
  }

  fn send_message(
    &mut self,
    model_name: &str,
    input: &str,
    replace: Option<usize>,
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
        let body = argvus_hugama::workspace::read_text(&self.cwd, Path::new(path), 32 * 1024)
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
    self.reasoning.clear();
    let mut messages = self.conversation.messages.clone();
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
        argvus_hugama::workspace::read_text(root, Path::new("AGENTS.md"), 16 * 1024)
    {
      messages.insert(
        0,
        Message {
          role: Role::System,
          content: format!("Project guidance from AGENTS.md:\n{instructions}"),
        },
      );
    }
    let options = self.options.clone();
    let model_lock = self.directory.join("inference.lock");
    let (sender, events) = mpsc::channel();
    let canceled = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&canceled);
    thread::spawn(move || {
      let result = inference_lock(&model_lock).and_then(|_lease| {
        let runtime = Runtime::start(&model, &options, &worker_cancel)?;

        let exact = matches!(model, Model::Gguf(_));
        let budget = options.context.saturating_sub(options.max_tokens) as usize;
        let mut omitted = 0;
        loop {
          if worker_cancel.load(Ordering::Relaxed) {
            return Ok(());
          }
          let tokens = if exact {
            runtime.llama_chat_tokens(&messages)?
          } else {
            // The Ollama API reports actual usage after evaluation. Before
            // sending, use a conservative byte-based estimate including roles.
            16 + messages
              .iter()
              .map(|message| message.content.len().div_ceil(2) + 8)
              .sum::<usize>()
          };
          if tokens <= budget {
            let key = if exact {
              "context"
            } else {
              "estimated_context"
            };
            if omitted > 0 {
              let _ = sender.send(Update::Warning(format!("{}: {omitted}", tr("omitted"))));
            }
            let _ = sender.send(Update::Progress(format!(
              "{}: {tokens}/{budget} · {}: {omitted}",
              tr(key),
              tr("omitted"),
            )));
            break;
          }
          let Some(first) = messages
            .iter()
            .position(|message| message.role == Role::User)
          else {
            return Err(tr("context_full").into());
          };
          let Some(next) = messages[first + 1..]
            .iter()
            .position(|message| message.role == Role::User)
          else {
            return Err(tr("context_full").into());
          };
          let end = first + next + 1;
          messages.drain(first..end);
          omitted += 1;
        }
        runtime.chat_events(&model, &options, &messages, &worker_cancel, |event| {
          let update = match event {
            StreamEvent::Text(text) => Update::Token(text.into()),
            StreamEvent::Reasoning(text) => Update::Reasoning(text.into()),
            StreamEvent::Metrics(metrics) => {
              let mut values = Vec::new();
              if let Some(tokens) = metrics.prompt_tokens {
                values.push(format!("{}: {tokens}", tr("prompt_tokens")));
              }
              if let Some(tokens) = metrics.output_tokens {
                values.push(format!("{}: {tokens}", tr("output_tokens")));
              }
              if let Some(rate) = metrics.output_tokens_per_second {
                values.push(format!("{rate:.1} tokens/s"));
              }
              if values.is_empty() {
                return;
              }
              Update::Progress(values.join(" · "))
            }
          };
          if sender.send(update).is_err() {
            worker_cancel.store(true, Ordering::Relaxed);
          }
        })
      });
      let _ = sender.send(Update::Finished(result.map_err(|error| error.to_string())));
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

  fn action(&mut self, input: &str) -> Result<(), Failure> {
    match input {
      "/plan" | "/build" => {
        self.build_mode = input == "/build";
        self.status.clear();
        return Ok(());
      }
      "/new" => {
        self.clear();
        self.build_mode = false;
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
      let previous = std::mem::replace(&mut self.cwd, path.clone());
      if self.id.is_some()
        && let Err(error) = self.save()
      {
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
      self.build_mode = false;
      return Ok(());
    }
    if let Some(path) = input.strip_prefix("/read ") {
      let workspace = self
        .workspace
        .as_deref()
        .ok_or_else(|| Failure::new(tr("invalid_workspace")))?;
      self.model_output =
        argvus_hugama::workspace::read_text(workspace, Path::new(path.trim()), 32 * 1024)
          .map_err(Failure::new)?;
      return Ok(());
    }
    if input == "/help" {
      self.model_output = tui_frontend::command_help();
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
      argvus_hugama::gguf::inspect(&file).map_err(Failure::new)?;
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
        .and_then(|store| store.update("/extensions/prompt/default_model", name.into()))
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
            "/extensions/prompt/model_directory",
            directory.as_ref().into(),
          )
        })
        .map_err(Failure::new)?;
      self.model_directory = path.to_owned();
      self.status = tr("settings_applied").into();
      return Ok(());
    }
    if let Some(value) = input.strip_prefix("/set ") {
      let fields: Vec<_> = value.split_whitespace().collect();
      let [
        device,
        layers,
        threads,
        context,
        temperature,
        maximum,
        top_p,
        top_k,
        repeat_penalty,
        seed,
      ] = fields.as_slice()
      else {
        return Err(Failure::new(tr("settings_hint")));
      };
      let options = Options {
        device: (*device).to_owned(),
        gpu_layers: layers
          .parse()
          .map_err(|_| Failure::new(tr("settings_hint")))?,
        threads: threads
          .parse()
          .map_err(|_| Failure::new(tr("settings_hint")))?,
        context: context
          .parse()
          .map_err(|_| Failure::new(tr("settings_hint")))?,
        temperature: temperature
          .parse()
          .map_err(|_| Failure::new(tr("settings_hint")))?,
        max_tokens: maximum
          .parse()
          .map_err(|_| Failure::new(tr("settings_hint")))?,
        top_p: top_p
          .parse()
          .map_err(|_| Failure::new(tr("settings_hint")))?,
        top_k: top_k
          .parse()
          .map_err(|_| Failure::new(tr("settings_hint")))?,
        repeat_penalty: repeat_penalty
          .parse()
          .map_err(|_| Failure::new(tr("settings_hint")))?,
        seed: if *seed == "-" {
          None
        } else {
          Some(
            seed
              .parse()
              .map_err(|_| Failure::new(tr("settings_hint")))?,
          )
        },
      };
      if options.threads == 0
        || options.max_tokens == 0
        || options.context <= options.max_tokens
        || !options.temperature.is_finite()
        || options.temperature < 0.0
        || !(0.0..=1.0).contains(&options.top_p)
        || !options.repeat_penalty.is_finite()
        || options.repeat_penalty <= 0.0
      {
        return Err(Failure::new(tr("settings_hint")));
      }
      let stored = serde_json::to_value(&options).map_err(Failure::new)?;
      argvus_config_core::ConfigStore::from_environment()
        .and_then(|store| store.update("/extensions/prompt/inference", stored))
        .map_err(Failure::new)?;
      self.options = options;
      self.model_output = tr("settings_applied").into();
      return Ok(());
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
      let result = crate::hugama_actions::run(&directory, &input, &mut descriptions);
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
          if let Ok(metadata) = argvus_hugama::gguf::inspect(Path::new(path)) {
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
        Ok(Update::Token(text)) => {
          changed = true;
          self.response.push_str(&text);
        }
        Ok(Update::Reasoning(text)) => {
          self.reasoning.push_str(&text);
          changed = true;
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
              role: Role::Assistant,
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
    if !self.reasoning.is_empty() {
      output.push_str(&format!("{}\n{}\n\n", tr("reasoning"), self.reasoning));
    }

    if !self.model_output.is_empty() {
      output.push_str(&self.model_output);
    }
    output
  }
}

fn inference_lock(path: &Path) -> Result<std::fs::File, Box<dyn std::error::Error + Send + Sync>> {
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
