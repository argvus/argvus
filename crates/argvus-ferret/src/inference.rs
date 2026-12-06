//! Local runtime lifecycle and streaming adapters.

use std::collections::HashMap;
use std::io::BufReader;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use reqwest::blocking::Client;
use serde_json::{Value, json};

use crate::agent::{BackendError, ChatBackend, ChatRequest, TokenCount, ToolEncoding};
use crate::reasoning::Control;
use crate::{Message, OLLAMA_ENDPOINT, Role, ToolCall, loopback_endpoint};

type Error = Box<dyn std::error::Error + Send + Sync>;
type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Model {
  Gguf(PathBuf),
  Ollama(String),
}

pub use crate::settings::Options;

impl Model {
  /// The runtime that serves this model.
  pub fn backend(&self) -> crate::settings::Backend {
    match self {
      Self::Gguf(_) => crate::settings::Backend::LlamaServer,
      Self::Ollama(_) => crate::settings::Backend::Ollama,
    }
  }
}

/// Generation events shared by both transports.
pub enum StreamEvent<'a> {
  Text(&'a str),
  Reasoning(&'a str),
  Metrics(Metrics),
  /// A native tool call, complete once the stream ended. Its id is empty
  /// when the runtime does not assign one. Arguments that are not valid
  /// JSON arrive as the raw text, for the agent to report to the model.
  ToolCall(ToolCall),
}

/// Calls one reply may request.
const CALL_LIMIT: usize = 32;

/// A native tool call assembled from streamed fragments.
#[derive(Default)]
struct PendingCall {
  id: String,
  name: String,
  arguments: String,
}

impl PendingCall {
  fn absorb(&mut self, delta: &Value) {
    if self.id.is_empty()
      && let Some(id) = delta["id"].as_str()
    {
      self.id = id.to_owned();
    }
    let function = &delta["function"];
    self
      .name
      .push_str(function["name"].as_str().unwrap_or_default());
    if let Some(fragment) = function["arguments"].as_str() {
      self.arguments.push_str(fragment);
    } else if function["arguments"].is_object() {
      self.arguments.push_str(&function["arguments"].to_string());
    }
  }

  fn finish(self) -> Option<ToolCall> {
    if self.name.is_empty() {
      return None;
    }
    let arguments = if self.arguments.trim().is_empty() {
      Value::Object(serde_json::Map::new())
    } else {
      serde_json::from_str(&self.arguments).unwrap_or(Value::String(self.arguments))
    };
    Some(ToolCall {
      id: self.id,
      name: self.name,
      arguments,
    })
  }
}

/// The calls of one reply. OpenAI-style streams send each call in string
/// pieces tagged with its `index`; Ollama sends every call whole.
#[derive(Default)]
struct PendingCalls(Vec<PendingCall>);

impl PendingCalls {
  fn absorb(&mut self, fragment: &Value, ollama: bool) -> Result<()> {
    let starts = |field: &Value| field.as_str().is_some_and(|text| !text.is_empty());
    let position = match fragment["index"].as_u64() {
      _ if ollama => self.0.len(),
      Some(index) => usize::try_from(index).unwrap_or(usize::MAX),
      None
        if self.0.is_empty()
          || starts(&fragment["id"])
          || starts(&fragment["function"]["name"]) =>
      {
        self.0.len()
      }
      None => self.0.len() - 1,
    };
    if position >= CALL_LIMIT {
      return Err("The model requested too many tools in one step".into());
    }
    if position >= self.0.len() {
      self.0.resize_with(position + 1, PendingCall::default);
    }
    self.0[position].absorb(fragment);
    Ok(())
  }

  fn finish(self) -> Vec<ToolCall> {
    self.0.into_iter().filter_map(PendingCall::finish).collect()
  }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Metrics {
  /// Prompt tokens evaluated for this request, without reused cache entries.
  pub prompt_tokens: Option<u64>,
  /// Prompt tokens reused from the runtime cache (`llama-server` only).
  pub cached_tokens: Option<u64>,
  pub output_tokens: Option<u64>,
  pub prompt_tokens_per_second: Option<f64>,
  pub output_tokens_per_second: Option<f64>,
}

impl Metrics {
  /// Tokens the conversation occupies after this response: the whole prompt,
  /// cached or evaluated, plus the generated reply.
  pub fn context_tokens(&self) -> Option<u64> {
    let prompt = self.prompt_tokens? + self.cached_tokens.unwrap_or(0);
    Some(prompt + self.output_tokens.unwrap_or(0))
  }
}

struct OwnedChild {
  process: Child,
  diagnostic: Arc<Mutex<String>>,
}

impl Drop for OwnedChild {
  fn drop(&mut self) {
    let _ = self.process.kill();
    let _ = self.process.wait();
  }
}

pub struct Runtime {
  endpoint: SocketAddr,
  client: Client,
  _child: Option<OwnedChild>,
  ollama: bool,
  api_key: Option<String>,
  /// What the GGUF model's chat template accepts. Ollama models are read
  /// from their metadata on each request instead.
  reasoning: Control,
  kept: Kept,
}

/// What a runtime keeps between requests so agent steps do not repeat
/// the same setup.
#[derive(Default)]
struct Kept {
  /// Built on the first streamed request.
  streaming: OnceLock<Streaming>,
  /// `/api/show` of each Ollama model, by explicit local name.
  metadata: Mutex<HashMap<String, Value>>,
  /// `/api/version` reported support for explicit local references.
  explicit_local: AtomicBool,
}

/// The executor and client of streamed requests. Keeping them reuses the
/// connections to the runtime.
struct Streaming {
  executor: tokio::runtime::Runtime,
  client: reqwest::Client,
}

/// The messages in the runtime's chat format. Plans travel as assistant
/// replies, display-only messages are left out, and tool calls use the
/// native shape: OpenAI-style servers take the arguments as a JSON string,
/// Ollama as an object, and Ollama also wants the tool name on the result.
fn wire_messages(messages: &[Message], ollama: bool) -> Value {
  let mut names = std::collections::HashMap::new();
  let mut wire = Vec::with_capacity(messages.len());
  for message in messages.iter().filter(|message| !message.display_only) {
    let role = match message.role {
      Role::User => "user",
      Role::Assistant | Role::Plan => "assistant",
      Role::System => "system",
      Role::Tool => "tool",
    };
    let mut entry = json!({"role": role, "content": message.content});
    if !message.tool_calls.is_empty() {
      let calls: Vec<Value> = message
        .tool_calls
        .iter()
        .map(|call| {
          names.insert(call.id.as_str(), call.name.as_str());
          // Malformed arguments are kept as their raw text: OpenAI-style
          // servers receive it unchanged, Ollama an empty object.
          let arguments = match &call.arguments {
            Value::Object(_) if ollama => call.arguments.clone(),
            _ if ollama => json!({}),
            Value::String(raw) => json!(raw),
            arguments => json!(arguments.to_string()),
          };
          json!({"id": call.id, "type": "function", "function": {"name": call.name, "arguments": arguments}})
        })
        .collect();
      entry["tool_calls"] = json!(calls);
    }
    if let Some(id) = &message.tool_call_id {
      entry["tool_call_id"] = json!(id);
      if let Some(name) = names.get(id.as_str()) {
        entry["tool_name"] = json!(name);
      }
    }
    wire.push(entry);
  }
  json!(wire)
}

impl Runtime {
  pub fn start(model: &Model, options: &Options, canceled: &AtomicBool) -> Result<Self> {
    let client = Client::builder()
      .no_proxy()
      .redirect(reqwest::redirect::Policy::none())
      .connect_timeout(Duration::from_secs(2))
      .timeout(Duration::from_secs(180))
      .build()?;
    match model {
      Model::Gguf(path) => {
        let path = path.canonicalize()?;
        if !path.is_file() {
          return Err("GGUF path must refer to a file".into());
        }
        let mut magic = [0; 4];
        std::io::Read::read_exact(&mut std::fs::File::open(&path)?, &mut magic)?;
        if &magic != b"GGUF" {
          return Err("Selected model is not a GGUF file".into());
        }
        let mut last_error = None;
        for _ in 0..3 {
          let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
          let endpoint = listener.local_addr()?;
          let mut random = [0_u8; 32];
          std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom")?, &mut random)?;
          let api_key: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
          let mut command = Command::new("llama-server");
          command
            .arg("-m")
            .arg(&path)
            .args([
              "--host",
              "127.0.0.1",
              "--port",
              &endpoint.port().to_string(),
              "--offline",
              "--no-webui",
              "--jinja",
              "--parallel",
              "1",
              "--no-context-shift",
            ])
            .args(crate::settings::launch_arguments(options))
            .env("LLAMA_ARG_API_KEY", &api_key);
          drop(listener);
          let mut runtime = Self {
            endpoint,
            client: client.clone(),
            _child: Some(spawn(&mut command)?),
            ollama: false,
            api_key: Some(api_key),
            reasoning: Control::of_gguf(&path),
            kept: Kept::default(),
          };
          match runtime.wait_ready("/v1/models", canceled) {
            Ok(()) => return Ok(runtime),
            Err(error) if runtime.child_exited()? && !canceled.load(Ordering::Relaxed) => {
              last_error = Some(error);
            }
            Err(error) => return Err(error),
          }
        }
        Err(last_error.unwrap_or_else(|| "llama-server did not start".into()))
      }
      Model::Ollama(_) => {
        let endpoint = loopback_endpoint(OLLAMA_ENDPOINT).ok_or("Invalid Ollama endpoint")?;
        let mut runtime = Self {
          endpoint,
          client,
          _child: None,
          ollama: true,
          api_key: None,
          reasoning: Control::None,
          kept: Kept::default(),
        };
        if !runtime.ready("/api/version") {
          let mut command = Command::new("ollama");
          command
            .arg("serve")
            .env("OLLAMA_HOST", OLLAMA_ENDPOINT)
            .env("OLLAMA_NO_CLOUD", "1")
            .env("OLLAMA_MAX_LOADED_MODELS", "1");
          runtime._child = Some(spawn(&mut command)?);
          runtime.wait_ready("/api/version", canceled)?;
        }
        Ok(runtime)
      }
    }
  }

  fn url(&self, path: &str) -> String {
    format!("http://{}{path}", self.endpoint)
  }

  fn request(&self, method: reqwest::Method, path: &str) -> reqwest::blocking::RequestBuilder {
    let request = self.client.request(method, self.url(path));
    if let Some(key) = &self.api_key {
      request.bearer_auth(key)
    } else {
      request
    }
  }

  fn child_exited(&mut self) -> Result<bool> {
    match self._child.as_mut() {
      Some(child) => Ok(child.process.try_wait()?.is_some()),
      None => Ok(false),
    }
  }

  fn ready(&self, path: &str) -> bool {
    self
      .request(reqwest::Method::GET, path)
      .timeout(Duration::from_millis(750))
      .send()
      .is_ok_and(|response| response.status().is_success())
  }

  fn wait_ready(&mut self, path: &str, canceled: &AtomicBool) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(120);
    while !canceled.load(Ordering::Relaxed) && Instant::now() < deadline {
      if self.child_exited()? {
        let diagnostic = self
          ._child
          .as_ref()
          .and_then(|child| {
            child
              .diagnostic
              .lock()
              .ok()
              .map(|text| text.trim().to_owned())
          })
          .filter(|text| !text.is_empty());
        return Err(
          diagnostic
            .unwrap_or_else(|| "Local runtime exited during startup".into())
            .into(),
        );
      }
      if self.ready(path) {
        return Ok(());
      }
      thread::sleep(Duration::from_millis(150));
    }
    Err("Local runtime startup timed out or was canceled".into())
  }

  /// Query an already-running local Ollama without starting a runtime.
  pub fn running_ollama_models() -> Result<Vec<String>> {
    Ok(
      Self::running_ollama_catalog()?
        .into_iter()
        .map(|(name, _)| name)
        .collect(),
    )
  }

  pub fn running_ollama_catalog() -> Result<Vec<(String, String)>> {
    Self::running_ollama()?.ollama_catalog()
  }

  /// What each named model of an Ollama that is already running accepts
  /// as reasoning effort. A model Ollama cannot describe is left out.
  pub fn running_ollama_reasoning(names: &[String]) -> HashMap<String, Control> {
    let Ok(runtime) = Self::running_ollama() else {
      return HashMap::new();
    };
    names
      .iter()
      .filter_map(|name| {
        let metadata = runtime.local_metadata(name).ok()?;
        Some((name.clone(), Control::from_ollama(&metadata)))
      })
      .collect()
  }

  /// A client of the Ollama at the default endpoint, which it does not start.
  fn running_ollama() -> Result<Self> {
    let endpoint = loopback_endpoint(OLLAMA_ENDPOINT).ok_or("Invalid Ollama endpoint")?;
    let client = Client::builder()
      .no_proxy()
      .redirect(reqwest::redirect::Policy::none())
      .timeout(Duration::from_secs(2))
      .build()?;
    Ok(Self {
      endpoint,
      client,
      _child: None,
      ollama: true,
      api_key: None,
      reasoning: Control::None,
      kept: Kept::default(),
    })
  }

  pub fn ollama_models(&self) -> Result<Vec<String>> {
    Ok(
      self
        .ollama_catalog()?
        .into_iter()
        .map(|(name, _)| name)
        .collect(),
    )
  }

  fn ollama_catalog(&self) -> Result<Vec<(String, String)>> {
    let body: Value = self
      .request(reqwest::Method::GET, "/api/tags")
      .send()?
      .error_for_status()?
      .json()?;
    Ok(
      body["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|model| model["remote_host"].as_str().is_none_or(str::is_empty))
        .filter(|model| model["remote_model"].as_str().is_none_or(str::is_empty))
        .filter_map(|model| {
          let name = model["name"].as_str()?;
          explicit_local(name).ok()?;
          let details = &model["details"];
          let summary = ["family", "parameter_size", "quantization_level"]
            .iter()
            .filter_map(|key| details[key].as_str())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
          Some((name.to_owned(), summary))
        })
        .collect(),
    )
  }

  pub fn loaded_models(&self) -> Result<Value> {
    Ok(
      self
        .request(reqwest::Method::GET, "/api/ps")
        .send()?
        .error_for_status()?
        .json()?,
    )
  }

  pub fn pull(
    &self,
    model: &str,
    canceled: &AtomicBool,
    mut progress: impl FnMut(&str),
  ) -> Result<()> {
    self.forget_metadata(&explicit_local(model)?);
    let streaming = self.streaming()?;
    streaming.executor.block_on(async {
      let request = streaming.client.post(self.url("/api/pull"))
        .json(&json!({"model": model.trim_end_matches(":local"), "stream": true}));
      tokio::select! {
        biased;
        () = wait_cancel(canceled) => Err("Download canceled".into()),
        result = stream_lines(request, |line| {
          if line.is_empty() {
            return Ok(false);
          }
          let value: Value = serde_json::from_str(line)?;
          if let Some(error) = value["error"].as_str() {
            return Err(error.to_owned().into());
          }
          if let Some(status) = value["status"].as_str() {
            if let (Some(done), Some(total)) = (value["completed"].as_u64(), value["total"].as_u64()) {
              progress(&format!("{status} {done}/{total}"));
            } else {
              progress(status);
            }
            return Ok(status == "success");
          }
          Ok(false)
        }) => result,
      }
    })
  }

  pub fn show(&self, model: &str) -> Result<Value> {
    Ok(
      self
        .request(reqwest::Method::POST, "/api/show")
        .json(&json!({"model": explicit_local(model)?}))
        .send()?
        .error_for_status()?
        .json()?,
    )
  }

  pub fn delete(&self, model: &str) -> Result<()> {
    self.forget_metadata(&explicit_local(model)?);
    self
      .request(reqwest::Method::DELETE, "/api/delete")
      .json(&json!({"model": model.trim_end_matches(":local")}))
      .send()?
      .error_for_status()?;
    Ok(())
  }

  /// Return the number of tokens in the model's actual rendered chat
  /// template, with the native tool declarations when given. A server that
  /// cannot render them counts the messages and estimates the tools.
  pub fn llama_chat_tokens(&self, messages: &[Message], tools: Option<&Value>) -> Result<usize> {
    let messages = wire_messages(messages, false);
    if let Some(tools) = tools
      && let Ok(tokens) = self.llama_template_tokens(&json!({"messages": messages, "tools": tools}))
    {
      return Ok(tokens);
    }
    let estimate = tools.map_or(0, crate::context::estimate_tools);
    Ok(self.llama_template_tokens(&json!({"messages": messages}))? + estimate)
  }

  /// Tokens of the chat template rendered for `body`.
  fn llama_template_tokens(&self, body: &Value) -> Result<usize> {
    let rendered: Value = self
      .request(reqwest::Method::POST, "/apply-template")
      .json(body)
      .send()?
      .error_for_status()?
      .json()?;
    let prompt = rendered["prompt"]
      .as_str()
      .ok_or("Missing rendered chat template")?;
    let tokenized: Value = self
      .request(reqwest::Method::POST, "/tokenize")
      .json(&json!({"content": prompt, "add_special": true, "parse_special": true}))
      .send()?
      .error_for_status()?
      .json()?;
    Ok(
      tokenized["tokens"]
        .as_array()
        .ok_or("Missing token count")?
        .len(),
    )
  }

  pub fn chat(
    &self,
    model: &Model,
    options: &Options,
    messages: &[Message],
    canceled: &AtomicBool,
    mut update: impl FnMut(&str),
  ) -> Result<()> {
    self.chat_events(model, options, messages, canceled, |event| {
      if let StreamEvent::Text(text) = event {
        update(text);
      }
    })
  }

  /// Stream a Chat reply: the messages and the values the user set, without
  /// tools.
  pub fn chat_events(
    &self,
    model: &Model,
    options: &Options,
    messages: &[Message],
    canceled: &AtomicBool,
    mut update: impl FnMut(StreamEvent<'_>),
  ) -> Result<()> {
    let request = ChatRequest {
      model,
      options,
      messages,
      tools: ToolEncoding::None,
    };
    self
      .stream_request(&request, canceled, &mut update)
      .map_err(|error| match error {
        BackendError::ToolsUnsupported => "The runtime rejected the request".into(),
        BackendError::Failed(error) => error,
      })
  }

  /// Send one chat request and stream its events. Native tools rejected by
  /// the runtime (HTTP 400 or 422, or an Ollama model without the `tools`
  /// capability) report `ToolsUnsupported` so the agent can fall back.
  fn stream_request(
    &self,
    request: &ChatRequest<'_>,
    canceled: &AtomicBool,
    update: &mut dyn FnMut(StreamEvent<'_>),
  ) -> std::result::Result<(), BackendError> {
    let body = self.request_body(request)?;
    let path = if self.ollama {
      "/api/chat"
    } else {
      "/v1/chat/completions"
    };
    let native = matches!(request.tools, ToolEncoding::Native(_));
    let streaming = self.streaming().map_err(BackendError::Failed)?;
    let result = streaming.executor.block_on(async {
      let mut http = streaming.client.post(self.url(path)).json(&body);
      if let Some(key) = &self.api_key {
        http = http.bearer_auth(key);
      }
      tokio::select! {
        result = self.read_chat(http, update) => result,
        () = wait_cancel(canceled) => Ok(()),
      }
    });
    if native
      && result
        .as_ref()
        .err()
        .and_then(|error| error.downcast_ref::<reqwest::Error>())
        .and_then(reqwest::Error::status)
        .is_some_and(|status| matches!(status.as_u16(), 400 | 422))
    {
      return Err(BackendError::ToolsUnsupported);
    }
    result.map_err(BackendError::Failed)
  }

  /// The request body for the active runtime.
  fn request_body(&self, request: &ChatRequest<'_>) -> std::result::Result<Value, BackendError> {
    let messages = wire_messages(request.messages, self.ollama);
    let mut reasoning = self.reasoning;
    let local = if self.ollama {
      let Model::Ollama(name) = request.model else {
        return Err(BackendError::Failed(
          "Model does not belong to the active runtime".into(),
        ));
      };
      let metadata = self.local_metadata(name).map_err(BackendError::Failed)?;
      let capability = |name: &str| {
        metadata["capabilities"]
          .as_array()
          .is_some_and(|items| items.iter().any(|item| item == name))
      };
      if matches!(request.tools, ToolEncoding::Native(_)) && !capability("tools") {
        return Err(BackendError::ToolsUnsupported);
      }
      reasoning = Control::from_ollama(&metadata);
      Some(explicit_local(name).map_err(BackendError::Failed)?)
    } else {
      None
    };
    let mut body = request_body(local.as_deref(), messages, request.options, reasoning);
    match request.tools {
      ToolEncoding::None => {}
      ToolEncoding::Native(tools) => {
        body["tools"] = tools.clone();
        body["parallel_tool_calls"] = json!(false);
      }
      ToolEncoding::Schema(schema) if self.ollama => body["format"] = schema.clone(),
      ToolEncoding::Schema(schema) => {
        body["response_format"] =
          json!({"type":"json_schema","json_schema":{"name":"agent_step","schema":schema}});
      }
    }
    Ok(body)
  }

  /// The executor and client of streamed requests, built once.
  fn streaming(&self) -> Result<&Streaming> {
    if let Some(streaming) = self.kept.streaming.get() {
      return Ok(streaming);
    }
    let streaming = Streaming {
      executor: tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?,
      client: reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(2))
        .build()?,
    };
    Ok(self.kept.streaming.get_or_init(|| streaming))
  }

  /// Metadata of a local Ollama model, asked once per runtime. Refuses
  /// Ollama versions without explicit local references and models served
  /// from a remote host.
  fn local_metadata(&self, name: &str) -> Result<Value> {
    let name = explicit_local(name)?;
    let cache = || {
      self
        .kept
        .metadata
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
    };
    if let Some(metadata) = cache().get(&name) {
      return Ok(metadata.clone());
    }
    if !self.kept.explicit_local.load(Ordering::Relaxed) {
      let version: Value = self
        .request(reqwest::Method::GET, "/api/version")
        .send()?
        .error_for_status()?
        .json()?;
      let version = version["version"].as_str().unwrap_or_default();
      if !supports_explicit_local(version) {
        return Err("This Ollama version does not support explicit local inference".into());
      }
      self.kept.explicit_local.store(true, Ordering::Relaxed);
    }
    let metadata: Value = self
      .request(reqwest::Method::POST, "/api/show")
      .json(&json!({"model": name}))
      .send()?
      .error_for_status()?
      .json()?;
    if ["remote_host", "remote_model"].iter().any(|field| {
      metadata[*field]
        .as_str()
        .is_some_and(|value| !value.is_empty())
    }) {
      return Err("Remote Ollama models are unavailable in ARGVUS Ferret".into());
    }
    cache().insert(name, metadata.clone());
    Ok(metadata)
  }

  /// The parameter count of `model` from its metadata, or else from its
  /// name; `None` when neither states it.
  pub fn parameter_count(&self, model: &Model) -> Option<u64> {
    match model {
      Model::Gguf(path) => crate::gguf::inspect(path)
        .ok()
        .and_then(|metadata| crate::model_size::from_gguf(&metadata))
        .or_else(|| crate::model_size::from_name(&path.to_string_lossy())),
      Model::Ollama(name) => self
        .local_metadata(name)
        .ok()
        .and_then(|metadata| crate::model_size::from_ollama(&metadata))
        .or_else(|| crate::model_size::from_name(name)),
    }
  }

  /// Ask for the metadata of `name` again after it is pulled or deleted.
  fn forget_metadata(&self, name: &str) {
    self
      .kept
      .metadata
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .remove(name);
  }

  /// Stream one reply. Tool call fragments are assembled and reported once,
  /// after the stream ends.
  async fn read_chat(
    &self,
    request: reqwest::RequestBuilder,
    update: &mut dyn FnMut(StreamEvent<'_>),
  ) -> Result<()> {
    let mut calls = PendingCalls::default();
    stream_lines(request, |line| {
      self.read_chat_line(line, &mut calls, update)
    })
    .await?;
    for call in calls.finish() {
      update(StreamEvent::ToolCall(call));
    }
    Ok(())
  }

  fn read_chat_line(
    &self,
    line: &str,
    calls: &mut PendingCalls,
    update: &mut dyn FnMut(StreamEvent<'_>),
  ) -> Result<bool> {
    let payload = if self.ollama {
      line.trim()
    } else if let Some(data) = line.strip_prefix("data:") {
      data.trim()
    } else {
      return Ok(false);
    };
    if payload == "[DONE]" {
      return Ok(true);
    }
    if payload.is_empty() {
      return Ok(false);
    }
    let chunk: Value = serde_json::from_str(payload)?;
    if let Some(error) = chunk.get("error") {
      return Err(error.to_string().into());
    }
    let delta = if self.ollama {
      &chunk["message"]
    } else {
      &chunk["choices"][0]["delta"]
    };
    for fragment in delta["tool_calls"].as_array().into_iter().flatten() {
      calls.absorb(fragment, self.ollama)?;
    }
    let part = if self.ollama {
      &chunk["message"]["content"]
    } else {
      &chunk["choices"][0]["delta"]["content"]
    };
    if let Some(text) = part.as_str() {
      update(StreamEvent::Text(text));
    }
    let reasoning = if self.ollama {
      &chunk["message"]["thinking"]
    } else {
      &chunk["choices"][0]["delta"]["reasoning_content"]
    };
    if let Some(text) = reasoning.as_str() {
      update(StreamEvent::Reasoning(text));
    }
    if self.ollama && chunk["done"] == true {
      update(StreamEvent::Metrics(Metrics {
        prompt_tokens: chunk["prompt_eval_count"].as_u64(),
        cached_tokens: None,
        output_tokens: chunk["eval_count"].as_u64(),
        prompt_tokens_per_second: rate(&chunk, "prompt_eval_count", "prompt_eval_duration"),
        output_tokens_per_second: rate(&chunk, "eval_count", "eval_duration"),
      }));
    } else if let Some(timings) = chunk["timings"].as_object() {
      update(StreamEvent::Metrics(Metrics {
        prompt_tokens: timings.get("prompt_n").and_then(Value::as_u64),
        cached_tokens: timings.get("cache_n").and_then(Value::as_u64),
        output_tokens: timings.get("predicted_n").and_then(Value::as_u64),
        prompt_tokens_per_second: timings.get("prompt_per_second").and_then(Value::as_f64),
        output_tokens_per_second: timings.get("predicted_per_second").and_then(Value::as_f64),
      }));
    }
    Ok(chunk["done"] == true)
  }
}

impl ChatBackend for Runtime {
  /// llama-server reports missing support by rejecting the request, so it
  /// is assumed; Ollama reports the `tools` capability per model.
  fn supports_tools(&self, model: &Model) -> Result<bool> {
    let Model::Ollama(name) = model else {
      return Ok(true);
    };
    let metadata = self.local_metadata(name)?;
    Ok(
      metadata["capabilities"]
        .as_array()
        .is_some_and(|items| items.iter().any(|item| item == "tools")),
    )
  }

  /// GGUF prompts are counted with the model's chat template; Ollama reports
  /// usage only after evaluation, so its prompt is estimated. Native
  /// declarations are rendered into the prompt and count; a JSON Schema
  /// becomes a grammar and does not.
  fn count_tokens(
    &self,
    model: &Model,
    messages: &[Message],
    tools: ToolEncoding<'_>,
  ) -> Result<TokenCount> {
    let declarations = match tools {
      ToolEncoding::Native(declarations) => Some(declarations),
      ToolEncoding::None | ToolEncoding::Schema(_) => None,
    };
    Ok(match model {
      Model::Gguf(_) => TokenCount {
        tokens: self.llama_chat_tokens(messages, declarations)?,
        exact: true,
      },
      Model::Ollama(_) => TokenCount {
        tokens: crate::context::estimate_tokens(messages)
          + declarations.map_or(0, crate::context::estimate_tools),
        exact: false,
      },
    })
  }

  fn stream(
    &self,
    request: &ChatRequest<'_>,
    canceled: &AtomicBool,
    on_event: &mut dyn FnMut(StreamEvent<'_>),
  ) -> std::result::Result<(), BackendError> {
    self.stream_request(request, canceled, on_event)
  }
}

/// Chat request with only the values the user set. `ollama_model` selects
/// the Ollama `/api/chat` shape; `None` builds a `/v1/chat/completions` body.
/// The reasoning effort is sent only in the form `reasoning` accepts.
fn request_body(
  ollama_model: Option<&str>,
  messages: Value,
  options: &Options,
  reasoning: Control,
) -> Value {
  let mut body = match ollama_model {
    Some(model) => {
      let (inner, top) = crate::settings::ollama_request(options);
      let mut body =
        json!({"model": model, "messages": messages, "stream": true, "options": inner});
      for (key, value) in top {
        body[key] = value;
      }
      body
    }
    None => {
      let mut body = json!({"messages": messages, "stream": true});
      for (key, value) in crate::settings::request_fields(options) {
        body[key] = value;
      }
      body
    }
  };
  if let Some((field, value)) = options
    .effort()
    .and_then(|effort| reasoning.wire(effort, ollama_model.is_some()))
  {
    body[field] = value;
  }
  body
}

async fn stream_lines(
  request: reqwest::RequestBuilder,
  mut consume: impl FnMut(&str) -> Result<bool>,
) -> Result<()> {
  let mut response = request.send().await?.error_for_status()?;
  let mut pending = Vec::new();
  while let Some(bytes) = response.chunk().await? {
    pending.extend_from_slice(&bytes);
    let mut complete = 0;
    for line in pending.split_inclusive(|byte| *byte == b'\n') {
      if !line.ends_with(b"\n") {
        break;
      }
      complete += line.len();
      let line = std::str::from_utf8(line)?.trim_end();
      if consume(line)? {
        return Ok(());
      }
    }
    pending.drain(..complete);
    if pending.len() > 8 * 1024 * 1024 {
      return Err("Local runtime sent an oversized streaming event".into());
    }
  }
  if !pending.is_empty() && consume(std::str::from_utf8(&pending)?)? {
    return Ok(());
  }
  Err("Local runtime disconnected before the final event".into())
}

fn rate(chunk: &Value, count: &str, elapsed: &str) -> Option<f64> {
  let duration = chunk[elapsed].as_u64()?;
  (duration > 0).then_some(chunk[count].as_u64()? as f64 * 1_000_000_000.0 / duration as f64)
}

pub(crate) async fn wait_cancel(canceled: &AtomicBool) {
  while !canceled.load(Ordering::Relaxed) {
    tokio::time::sleep(Duration::from_millis(40)).await;
  }
}

fn supports_explicit_local(version: &str) -> bool {
  let mut numbers = version.split('.').map(str::parse::<u32>);
  matches!(
    (numbers.next(), numbers.next()),
    (Some(Ok(0)), Some(Ok(40..))) | (Some(Ok(1..)), Some(Ok(_)))
  )
}

fn explicit_local(name: &str) -> Result<String> {
  let name = name.trim();
  if name.is_empty()
    || name.contains("://")
    || !name
      .bytes()
      .all(|byte| byte.is_ascii_alphanumeric() || b"-_./:".contains(&byte))
    || name.ends_with(":cloud")
    || name.ends_with("-cloud")
  {
    return Err("Invalid or remote Ollama model identifier".into());
  }
  Ok(if name.ends_with(":local") {
    name.to_owned()
  } else {
    format!("{name}:local")
  })
}

fn spawn(command: &mut Command) -> std::io::Result<OwnedChild> {
  use std::os::unix::process::CommandExt;
  let parent = std::process::id();
  // SAFETY: The hook calls only async-signal-safe Linux syscalls before exec.
  unsafe {
    command.pre_exec(move || {
      if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) == -1 {
        return Err(std::io::Error::last_os_error());
      }
      if libc::getppid() as u32 != parent {
        return Err(std::io::Error::from(std::io::ErrorKind::Interrupted));
      }
      Ok(())
    });
  }
  let mut process = command
    .env_remove("HF_TOKEN")
    .env_remove("OLLAMA_API_KEY")
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::piped())
    .spawn()?;
  let diagnostic = Arc::new(Mutex::new(String::new()));
  if let Some(stderr) = process.stderr.take() {
    let tail = Arc::clone(&diagnostic);
    thread::spawn(move || {
      use std::io::Read;
      let mut reader = BufReader::new(stderr);
      let mut buffer = [0; 1024];
      while let Ok(length) = reader.read(&mut buffer) {
        if length == 0 {
          break;
        }
        if let Ok(mut tail) = tail.lock() {
          tail.push_str(&String::from_utf8_lossy(&buffer[..length]));
          if tail.len() > 4096 {
            let keep = tail.ceil_char_boundary(tail.len() - 4096);
            tail.drain(..keep);
          }
        }
      }
    });
  }
  Ok(OwnedChild {
    process,
    diagnostic,
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn tool_results_reference_the_native_request_in_both_transports() {
    let messages = [
      Message::new(Role::Plan, "# Plan"),
      Message::tool_request(ToolCall {
        id: "call_0".into(),
        name: "read".into(),
        arguments: json!({"path": "main.rs"}),
      }),
      Message::tool_result("call_0", "contents", false),
      Message {
        display_only: true,
        ..Message::new(Role::Tool, "Read main.rs")
      },
    ];
    for ollama in [false, true] {
      let wire = wire_messages(&messages, ollama);
      assert_eq!(wire.as_array().unwrap().len(), 3);
      assert_eq!(wire[0], json!({"role": "assistant", "content": "# Plan"}));
      let call = &wire[1]["tool_calls"][0];
      assert_eq!(wire[2]["role"], "tool");
      assert_eq!(wire[2]["tool_call_id"], call["id"]);
      assert_eq!(wire[2]["tool_name"], "read");
      assert_eq!(wire[2]["content"], "contents");
      assert_eq!(call["function"]["arguments"].is_object(), ollama);
    }
  }

  #[test]
  fn fragmented_sse_tool_call_is_assembled() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let server = serve_once(
      listener,
      b"data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"abc\",\"type\":\"function\",\"function\":{\"name\":\"re\",\"arguments\":\"{\\\"pa\"}}]}}]}\n\n\
        data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":1,\"id\":\"def\",\"type\":\"function\",\"function\":{\"name\":\"list\",\"arguments\":\"{\\\"path\\\":\"}}]}}]}\n\n\
        data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"name\":\"ad\",\"arguments\":\"th\\\":\\\"a.txt\\\"}\"}}]}}]}\n\n\
        data: [DONE]\n\n",
    );
    let declarations = crate::agent::tools::declarations(false);
    let model = Model::Gguf(PathBuf::new());
    let request = ChatRequest {
      model: &model,
      options: &Options::default(),
      messages: &[Message::new(Role::User, "read a.txt")],
      tools: ToolEncoding::Native(&declarations),
    };
    let mut calls = Vec::new();
    fake_runtime(endpoint, false)
      .stream(&request, &AtomicBool::new(false), &mut |event| {
        if let StreamEvent::ToolCall(call) = event {
          calls.push(call);
        }
      })
      .unwrap();
    let body = server.join().unwrap();
    assert_eq!(body["tools"], declarations);
    assert_eq!(body["parallel_tool_calls"], false);
    // Two interleaved calls; the unfinished arguments of the second stay as
    // text for the agent to report.
    assert_eq!(
      calls,
      [
        ToolCall {
          id: "abc".into(),
          name: "read".into(),
          arguments: json!({"path": "a.txt"}),
        },
        ToolCall {
          id: "def".into(),
          name: "list".into(),
          arguments: json!("{\"path\":"),
        }
      ]
    );
    let wire = wire_messages(&[Message::tool_request(calls[1].clone())], false);
    assert_eq!(
      wire[0]["tool_calls"][0]["function"]["arguments"],
      "{\"path\":"
    );
    let wire = wire_messages(&[Message::tool_request(calls[1].clone())], true);
    assert_eq!(wire[0]["tool_calls"][0]["function"]["arguments"], json!({}));
  }

  /// Accept one HTTP request and return the socket, the request line and
  /// the raw body.
  fn accept_request(listener: &TcpListener) -> (std::net::TcpStream, String, Vec<u8>) {
    use std::io::{BufRead, Read};
    let (socket, _) = listener.accept().unwrap();
    socket
      .set_read_timeout(Some(Duration::from_secs(5)))
      .unwrap();
    let mut reader = BufReader::new(socket);
    let mut request_line = String::new();
    reader.read_line(&mut request_line).unwrap();
    let mut length = 0;
    loop {
      let mut line = String::new();
      reader.read_line(&mut line).unwrap();
      if line.trim().is_empty() {
        break;
      }
      if let Some((name, value)) = line.split_once(':')
        && name.eq_ignore_ascii_case("content-length")
      {
        length = value.trim().parse().unwrap();
      }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    (reader.into_inner(), request_line, body)
  }

  fn reply_json(socket: &mut std::net::TcpStream, status: &str, value: &str) {
    use std::io::Write;
    let header = format!(
      "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
      value.len()
    );
    socket.write_all(header.as_bytes()).unwrap();
    socket.write_all(value.as_bytes()).unwrap();
  }

  /// Answer `/api/version` and `/api/show` with `capabilities` until the
  /// chat request arrives, then stream `reply` and return the chat body.
  fn serve_ollama(
    listener: TcpListener,
    capabilities: &'static str,
    reply: &'static [u8],
  ) -> thread::JoinHandle<Option<Value>> {
    use std::io::Write;
    thread::spawn(move || {
      loop {
        let (mut socket, request_line, body) = accept_request(&listener);
        if request_line.contains("/api/version") {
          reply_json(&mut socket, "200 OK", r#"{"version":"0.40.0"}"#);
        } else if request_line.contains("/api/show") {
          reply_json(&mut socket, "200 OK", capabilities);
          if !capabilities.contains("tools") {
            return None;
          }
        } else {
          socket
            .write_all(
              b"HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nConnection: close\r\n\r\n",
            )
            .unwrap();
          socket.write_all(reply).unwrap();
          return Some(serde_json::from_slice(&body).unwrap());
        }
      }
    })
  }

  #[test]
  fn ollama_ndjson_tool_call_is_typed() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let server = serve_ollama(
      listener,
      r#"{"capabilities":["completion","tools"]}"#,
      b"{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{\"function\":{\"index\":0,\"name\":\"list\",\"arguments\":{\"path\":\".\"}}},{\"function\":{\"index\":1,\"name\":\"read\",\"arguments\":{\"path\":\"a\"}}}]},\"done\":false}\n\
        {\"message\":{\"role\":\"assistant\",\"content\":\"\"},\"done\":true,\"eval_count\":4,\"eval_duration\":1000000000}\n",
    );
    let runtime = fake_runtime(endpoint, true);
    let model = Model::Ollama("qwen".into());
    assert!(runtime.supports_tools(&model).unwrap());
    let declarations = crate::agent::tools::declarations(true);
    let messages = [
      Message::new(Role::User, "list"),
      Message::tool_request(ToolCall {
        id: "call_0".into(),
        name: "read".into(),
        arguments: json!({"path": "a"}),
      }),
      Message::tool_result("call_0", "text", false),
    ];
    let request = ChatRequest {
      model: &model,
      options: &Options::default(),
      messages: &messages,
      tools: ToolEncoding::Native(&declarations),
    };
    let mut calls = Vec::new();
    let mut metrics = None;
    runtime
      .stream(
        &request,
        &AtomicBool::new(false),
        &mut |event| match event {
          StreamEvent::ToolCall(call) => calls.push(call),
          StreamEvent::Metrics(value) => metrics = Some(value),
          _ => {}
        },
      )
      .unwrap();
    let body = server.join().unwrap().unwrap();
    // The metadata is kept: it is still known after the server is gone.
    assert!(runtime.supports_tools(&model).unwrap());
    assert!(runtime.request_body(&request).is_ok());
    assert_eq!(body["model"], "qwen:local");
    assert_eq!(
      body["messages"][1]["tool_calls"][0]["function"]["arguments"],
      json!({"path": "a"})
    );
    assert_eq!(body["messages"][2]["tool_name"], "read");
    // Ollama ignores `parallel_tool_calls` and may send several calls.
    assert_eq!(
      calls,
      [
        ToolCall {
          id: String::new(),
          name: "list".into(),
          arguments: json!({"path": "."}),
        },
        ToolCall {
          id: String::new(),
          name: "read".into(),
          arguments: json!({"path": "a"}),
        }
      ]
    );
    assert_eq!(metrics.unwrap().output_tokens_per_second, Some(4.0));
  }

  #[test]
  fn ollama_without_tool_capability_reports_unsupported() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let server = serve_ollama(listener, r#"{"capabilities":["completion"]}"#, b"");
    let declarations = crate::agent::tools::declarations(false);
    let model = Model::Ollama("tiny".into());
    let request = ChatRequest {
      model: &model,
      options: &Options::default(),
      messages: &[Message::new(Role::User, "hi")],
      tools: ToolEncoding::Native(&declarations),
    };
    let result =
      fake_runtime(endpoint, true).stream(&request, &AtomicBool::new(false), &mut |_| {});
    assert_eq!(server.join().unwrap(), None);
    assert!(matches!(result, Err(BackendError::ToolsUnsupported)));
  }

  #[test]
  fn llama_rejecting_tools_reports_unsupported() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
      let (mut socket, _, _) = accept_request(&listener);
      reply_json(&mut socket, "400 Bad Request", "{}");
    });
    let declarations = crate::agent::tools::declarations(false);
    let model = Model::Gguf(PathBuf::new());
    let request = ChatRequest {
      model: &model,
      options: &Options::default(),
      messages: &[Message::new(Role::User, "hi")],
      tools: ToolEncoding::Native(&declarations),
    };
    let result =
      fake_runtime(endpoint, false).stream(&request, &AtomicBool::new(false), &mut |_| {});
    server.join().unwrap();
    assert!(matches!(result, Err(BackendError::ToolsUnsupported)));
  }

  /// Answer `/apply-template` (refusing bodies with tools when
  /// `refuse_tools`) and `/tokenize` with three tokens, and return the
  /// template bodies.
  fn serve_template(listener: TcpListener, refuse_tools: bool) -> thread::JoinHandle<Vec<Value>> {
    thread::spawn(move || {
      let mut bodies = Vec::new();
      loop {
        let (mut socket, request_line, body) = accept_request(&listener);
        if request_line.contains("/tokenize") {
          reply_json(&mut socket, "200 OK", r#"{"tokens":[1,2,3]}"#);
          return bodies;
        }
        let body: Value = serde_json::from_slice(&body).unwrap();
        let refused = refuse_tools && body.get("tools").is_some();
        bodies.push(body);
        if refused {
          reply_json(&mut socket, "400 Bad Request", "{}");
        } else {
          reply_json(&mut socket, "200 OK", r#"{"prompt":"rendered"}"#);
        }
      }
    })
  }

  #[test]
  fn llama_token_counts_render_the_native_tools() {
    let declarations = crate::agent::tools::declarations(true);
    let messages = [Message::new(Role::User, "hi")];
    let model = Model::Gguf(PathBuf::new());
    for refuse_tools in [false, true] {
      let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
      let endpoint = listener.local_addr().unwrap();
      let server = serve_template(listener, refuse_tools);
      let count = fake_runtime(endpoint, false)
        .count_tokens(&model, &messages, ToolEncoding::Native(&declarations))
        .unwrap();
      let bodies = server.join().unwrap();
      assert_eq!(bodies[0]["tools"], declarations);
      assert_eq!(bodies[0]["messages"][0]["content"], "hi");
      if refuse_tools {
        // The server could not render them: the messages are counted and
        // the declarations estimated.
        assert!(bodies[1].get("tools").is_none());
        assert_eq!(
          count.tokens,
          3 + crate::context::estimate_tools(&declarations)
        );
      } else {
        assert_eq!(bodies.len(), 1);
        assert_eq!(count.tokens, 3);
      }
      assert!(count.exact);
    }
    let estimate = |tools| {
      fake_runtime(SocketAddr::from((Ipv4Addr::LOCALHOST, 9)), true)
        .count_tokens(&Model::Ollama("m".into()), &messages, tools)
        .unwrap()
        .tokens
    };
    let schema = json!({"type": "object"});
    assert_eq!(
      estimate(ToolEncoding::Native(&declarations)),
      estimate(ToolEncoding::None) + crate::context::estimate_tools(&declarations)
    );
    assert_eq!(
      estimate(ToolEncoding::Schema(&schema)),
      estimate(ToolEncoding::None)
    );
  }

  #[test]
  fn ollama_requires_explicit_local_model_references() {
    assert_eq!(
      explicit_local("qwen2.5:0.5b").unwrap(),
      "qwen2.5:0.5b:local"
    );
    assert!(explicit_local("model:cloud").is_err());
    assert!(explicit_local("https://remote.example/model").is_err());
    assert!(supports_explicit_local("0.40.19"));
    assert!(!supports_explicit_local("0.35.0"));
  }

  #[test]
  fn sse_handles_fragmented_utf8_and_cancels_a_stalled_connection() {
    use std::io::{Read, Write};

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let canceled = AtomicBool::new(false);
    let (released, release) = std::sync::mpsc::channel();
    let server = thread::spawn(move || {
      let (mut socket, _) = listener.accept().unwrap();
      socket
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
      let mut request = [0; 4096];
      assert!(socket.read(&mut request).unwrap() > 0);
      socket
        .write_all(
          b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n",
        )
        .unwrap();
      socket
        .write_all(b"data: {\"choices\":[{\"delta\":{\"content\":\"h\xc3")
        .unwrap();
      thread::sleep(Duration::from_millis(20));
      socket.write_all(b"\xa9\"}}]}\n\n").unwrap();
      let _ = release.recv_timeout(Duration::from_secs(5));
    });
    let runtime = fake_runtime(endpoint, false);
    let mut text = String::new();
    let options = Options::default();
    runtime
      .chat(
        &Model::Gguf(PathBuf::new()),
        &options,
        &[],
        &canceled,
        |piece| {
          text.push_str(piece);
          canceled.store(true, Ordering::Relaxed);
        },
      )
      .unwrap();
    let _ = released.send(());
    server.join().unwrap();
    assert_eq!(text, "hé");
  }

  /// Accept one HTTP request, return its JSON body, and answer with `reply`.
  fn serve_once(listener: TcpListener, reply: &'static [u8]) -> thread::JoinHandle<Value> {
    use std::io::{BufRead, Read, Write};
    thread::spawn(move || {
      let (socket, _) = listener.accept().unwrap();
      socket
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
      let mut reader = BufReader::new(socket);
      let mut length = 0;
      loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        if line.trim().is_empty() {
          break;
        }
        if let Some((name, value)) = line.split_once(':')
          && name.eq_ignore_ascii_case("content-length")
        {
          length = value.trim().parse().unwrap();
        }
      }
      let mut body = vec![0; length];
      reader.read_exact(&mut body).unwrap();
      let mut socket = reader.into_inner();
      socket
        .write_all(
          b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n",
        )
        .unwrap();
      socket.write_all(reply).unwrap();
      serde_json::from_slice(&body).unwrap()
    })
  }

  fn fake_runtime(endpoint: SocketAddr, ollama: bool) -> Runtime {
    Runtime {
      endpoint,
      client: Client::new(),
      _child: None,
      ollama,
      api_key: None,
      reasoning: Control::None,
      kept: Kept::default(),
    }
  }

  #[test]
  fn plain_chat_sends_only_messages_and_values_the_user_set() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let server = serve_once(
      listener,
      b"data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\n\n\
        data: {\"choices\":[{\"delta\":{}}],\"timings\":{\"cache_n\":30,\"prompt_n\":12,\"predicted_n\":5,\"prompt_per_second\":42.7,\"predicted_per_second\":14.8}}\n\n\
        data: [DONE]\n\n",
    );
    let mut options = Options::default();
    options.sampling.temperature = Some(0.0);
    options.sampling.seed = Some(1);
    let messages = [Message::new(
      crate::Role::User,
      "Which command finds files on Linux?",
    )];
    let mut text = String::new();
    let mut metrics = None;
    fake_runtime(endpoint, false)
      .chat_events(
        &Model::Gguf(PathBuf::new()),
        &options,
        &messages,
        &AtomicBool::new(false),
        |event| match event {
          StreamEvent::Text(piece) => text.push_str(piece),
          StreamEvent::Metrics(value) => metrics = Some(value),
          _ => {}
        },
      )
      .unwrap();
    assert_eq!(
      server.join().unwrap(),
      json!({
        "messages": [{"role": "user", "content": "Which command finds files on Linux?"}],
        "stream": true,
        "temperature": 0.0,
        "seed": 1
      })
    );
    assert_eq!(text, "ok");
    let metrics = metrics.unwrap();
    assert_eq!(metrics.context_tokens(), Some(47));
    assert_eq!(metrics.output_tokens_per_second, Some(14.8));
  }

  #[test]
  fn consecutive_streams_share_one_executor_and_client() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
      use std::io::Write;
      for _ in 0..2 {
        let (mut socket, _, _) = accept_request(&listener);
        socket
          .write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n\
              data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\n\ndata: [DONE]\n\n",
          )
          .unwrap();
      }
    });
    let runtime = fake_runtime(endpoint, false);
    let model = Model::Gguf(PathBuf::new());
    let options = Options::default();
    let messages = [Message::new(Role::User, "hi")];
    let mut text = String::new();
    let mut executors = Vec::new();
    for _ in 0..2 {
      runtime
        .chat(
          &model,
          &options,
          &messages,
          &AtomicBool::new(false),
          |piece| text.push_str(piece),
        )
        .unwrap();
      executors.push(std::ptr::from_ref(runtime.kept.streaming.get().unwrap()));
    }
    server.join().unwrap();
    assert_eq!(text, "okok");
    assert_eq!(executors[0], executors[1]);
  }

  #[test]
  fn ollama_requests_keep_model_defaults_except_the_context() {
    let messages = wire_messages(&[Message::new(Role::User, "hi")], true);
    let body = request_body(
      Some("qwen:local"),
      messages.clone(),
      &Options::default(),
      Control::Toggle,
    );
    assert_eq!(
      body,
      json!({"model": "qwen:local", "messages": [{"role": "user", "content": "hi"}], "stream": true, "options": {"num_ctx": 4096}})
    );
    let mut options = Options::default();
    options.reasoning.effort = Some("high".into());
    options.ollama.keep_alive = Some("10m".into());
    let body = request_body(
      Some("qwen:local"),
      messages.clone(),
      &options,
      Control::None,
    );
    assert_eq!(body["keep_alive"], "10m");
    assert!(body.get("think").is_none());
    let body = request_body(
      Some("qwen:local"),
      messages.clone(),
      &options,
      Control::Toggle,
    );
    assert_eq!(body["think"], true);
    let body = request_body(
      Some("gpt-oss:local"),
      messages.clone(),
      &options,
      Control::Levels,
    );
    assert_eq!(body["think"], "high");
    // llama-server renders the effort through the chat template.
    let body = request_body(None, messages, &options, Control::Levels);
    assert_eq!(
      body["chat_template_kwargs"],
      json!({"reasoning_effort": "high"})
    );
  }

  #[test]
  #[ignore = "requires a local GGUF and the installed llama-server"]
  fn local_llama_stream() {
    let model = Model::Gguf(std::env::var_os("ARGVUS_TEST_GGUF").unwrap().into());
    let gpu = std::env::var("ARGVUS_TEST_GPU").ok();
    let mut options = Options::default();
    options.sampling.max_tokens = Some(24);
    options.launch.device = Some(gpu.clone().unwrap_or_else(|| "none".into()));
    if gpu.is_some() {
      options.launch.gpu_layers = Some(crate::settings::GpuLayers::Count(3));
    }
    let canceled = AtomicBool::new(false);
    let runtime = Runtime::start(&model, &options, &canceled).unwrap();
    let messages = [Message::new(crate::Role::User, "Say hello briefly.")];
    let plain = runtime.llama_chat_tokens(&messages, None).unwrap();
    assert!(plain > 0);
    let declarations = crate::agent::tools::declarations(true);
    assert!(
      runtime
        .llama_chat_tokens(&messages, Some(&declarations))
        .unwrap()
        > plain
    );
    let mut output = String::new();
    runtime
      .chat(&model, &options, &messages, &canceled, |text| {
        output.push_str(text)
      })
      .unwrap();
    assert!(!output.trim().is_empty());
  }

  #[test]
  #[ignore = "requires a locally installed Ollama model"]
  fn local_ollama_stream() {
    let name = std::env::var("ARGVUS_TEST_OLLAMA_MODEL").unwrap();
    let model = Model::Ollama(name.clone());
    let mut options = Options::default();
    options.sampling.max_tokens = Some(24);
    let canceled = AtomicBool::new(false);
    let runtime = Runtime::start(&model, &options, &canceled).unwrap();
    assert!(
      runtime
        .ollama_models()
        .unwrap()
        .iter()
        .any(|installed| installed == &name)
    );
    let messages = [Message::new(crate::Role::User, "Say hello briefly.")];
    let mut output = String::new();
    runtime
      .chat(&model, &options, &messages, &canceled, |text| {
        output.push_str(text)
      })
      .unwrap();
    assert!(!output.trim().is_empty());
  }
}
