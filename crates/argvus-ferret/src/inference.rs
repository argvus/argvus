//! Local runtime lifecycle and streaming adapters.

use std::io::BufReader;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use reqwest::blocking::Client;
use serde_json::{Value, json};

use crate::{Message, OLLAMA_ENDPOINT, loopback_endpoint};

type Error = Box<dyn std::error::Error + Send + Sync>;
type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, PartialEq, Debug)]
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

/// Tools offered to the model in one agent step. A JSON schema asks for a
/// structured decision instead of native function calls.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToolRequest<'a> {
  pub tools: Option<&'a Value>,
  pub schema: Option<&'a Value>,
}

/// Generation events shared by both transports.
pub enum StreamEvent<'a> {
  Text(&'a str),
  Reasoning(&'a str),
  Metrics(Metrics),
  ToolCall(Value),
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
}

// The local loop keeps tool results in a transport-independent transcript.
fn native_messages(messages: &[Message], ollama: bool) -> Result<Value> {
  let mut wire = Vec::new();
  let mut iter = messages.iter().peekable();
  while let Some(message) = iter.next() {
    if message.role == crate::Role::Assistant
      && let Some(call) = message.content.strip_prefix("FERRET_TOOL ")
      && let Some(result) = iter.peek().filter(|m| m.role == crate::Role::User)
      && let Some(content) = result.content.strip_prefix("Local tool result (data):\n")
    {
      let mut args: Value = serde_json::from_str(call)?;
      let name = args
        .as_object_mut()
        .and_then(|v| v.remove("tool"))
        .ok_or("Missing tool name")?;
      let id = format!("call_{}", wire.len());
      let arguments = if ollama {
        args
      } else {
        json!(args.to_string())
      };
      wire.push(json!({"role":"assistant","content":"","tool_calls":[{"id":id,"type":"function","function":{"name":name,"arguments":arguments}}]}));
      wire.push(json!({"role":"tool","tool_call_id":id,"tool_name":name,"content":content}));
      iter.next();
    } else {
      wire.push(serde_json::to_value(message)?);
    }
  }
  Ok(json!(wire))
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
    let endpoint = loopback_endpoint(OLLAMA_ENDPOINT).ok_or("Invalid Ollama endpoint")?;
    let client = Client::builder()
      .no_proxy()
      .redirect(reqwest::redirect::Policy::none())
      .timeout(Duration::from_secs(2))
      .build()?;
    Self {
      endpoint,
      client,
      _child: None,
      ollama: true,
      api_key: None,
    }
    .ollama_catalog()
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
    explicit_local(model)?;
    let executor = tokio::runtime::Builder::new_current_thread()
      .enable_all()
      .build()?;
    executor.block_on(async {
      let client = reqwest::Client::builder()
        .no_proxy().redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(2)).build()?;
      let request = client.post(self.url("/api/pull"))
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
    explicit_local(model)?;
    self
      .request(reqwest::Method::DELETE, "/api/delete")
      .json(&json!({"model": model.trim_end_matches(":local")}))
      .send()?
      .error_for_status()?;
    Ok(())
  }

  /// Return the number of tokens in the model's actual rendered chat template.
  pub fn llama_chat_tokens(&self, messages: &[Message]) -> Result<usize> {
    let rendered: Value = self
      .request(reqwest::Method::POST, "/apply-template")
      .json(&json!({"messages": messages}))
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

  pub fn chat_events(
    &self,
    model: &Model,
    options: &Options,
    messages: &[Message],
    canceled: &AtomicBool,
    mut update: impl FnMut(StreamEvent<'_>),
  ) -> Result<()> {
    self.agent_events(
      model,
      options,
      messages,
      canceled,
      ToolRequest::default(),
      &mut update,
    )
  }

  pub fn agent_events(
    &self,
    model: &Model,
    options: &Options,
    messages: &[Message],
    canceled: &AtomicBool,
    request: ToolRequest<'_>,
    mut update: impl FnMut(StreamEvent<'_>),
  ) -> Result<()> {
    let ToolRequest { mut tools, schema } = request;
    let mut thinking = false;
    let (path, local) = if self.ollama {
      let Model::Ollama(name) = model else {
        return Err("Model does not belong to the active runtime".into());
      };
      let version: Value = self
        .request(reqwest::Method::GET, "/api/version")
        .send()?
        .error_for_status()?
        .json()?;
      let version = version["version"].as_str().unwrap_or_default();
      if !supports_explicit_local(version) {
        return Err("This Ollama version does not support explicit local inference".into());
      }
      let local = explicit_local(name)?;
      let metadata: Value = self
        .request(reqwest::Method::POST, "/api/show")
        .json(&json!({"model": local}))
        .send()?
        .error_for_status()?
        .json()?;
      let capability = |name: &str| {
        metadata["capabilities"]
          .as_array()
          .is_some_and(|items| items.iter().any(|item| item == name))
      };
      if !capability("tools") {
        tools = None;
      }
      thinking = capability("thinking");
      if ["remote_host", "remote_model"].iter().any(|field| {
        metadata[*field]
          .as_str()
          .is_some_and(|value| !value.is_empty())
      }) {
        return Err("Remote Ollama models are unavailable in ARGVUS Ferret".into());
      }
      ("/api/chat", Some(local))
    } else {
      ("/v1/chat/completions", None)
    };
    let mut body = request_body(local.as_deref(), messages, options, thinking);
    if let Some(schema) = schema {
      if self.ollama {
        body["format"] = schema.clone();
      } else {
        body["response_format"] =
          json!({"type":"json_schema","json_schema":{"name":"agent_step","schema":schema}});
      }
    } else if let Some(tools) = tools {
      body["messages"] = native_messages(messages, self.ollama)?;
      body["tools"] = tools.clone();
      body["parallel_tool_calls"] = json!(false);
    }
    let executor = tokio::runtime::Builder::new_current_thread()
      .enable_all()
      .build()?;
    executor.block_on(async {
      let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(2))
        .build()?;
      loop {
        let mut request = client.post(self.url(path)).json(&body);
        if let Some(key) = &self.api_key {
          request = request.bearer_auth(key);
        }
        let result = tokio::select! {
          result=self.read_chat(request,&mut update)=>result,
          ()=wait_cancel(canceled)=>return Ok(()),
        };
        if body.get("tools").is_some()
          && result
            .as_ref()
            .err()
            .and_then(|e| e.downcast_ref::<reqwest::Error>())
            .and_then(reqwest::Error::status)
            .is_some_and(|s| matches!(s.as_u16(), 400 | 422))
        {
          if let Some(obj) = body.as_object_mut() {
            obj.remove("tools");
            obj.remove("parallel_tool_calls");
          }
          body["messages"] = serde_json::to_value(messages)?;
          continue;
        }
        return result;
      }
    })
  }

  async fn read_chat(
    &self,
    request: reqwest::RequestBuilder,
    update: &mut impl FnMut(StreamEvent<'_>),
  ) -> Result<()> {
    let mut name = String::new();
    let mut arguments = String::new();
    stream_lines(request, |line| {
      self.read_chat_line(line, &mut |event| {
        if let StreamEvent::ToolCall(call) = event {
          name.push_str(call["name"].as_str().unwrap_or_default());
          if let Some(fragment) = call["arguments"].as_str() {
            arguments.push_str(fragment);
          } else if call["arguments"].is_object() {
            arguments.push_str(&call["arguments"].to_string());
          }
        } else {
          update(event);
        }
      })
    })
    .await?;
    if !name.is_empty() {
      let mut args: Value = serde_json::from_str(&arguments)?;
      args
        .as_object_mut()
        .ok_or("Invalid tool arguments")?
        .insert("tool".into(), json!(name));
      update(StreamEvent::ToolCall(args));
    }
    Ok(())
  }

  fn read_chat_line(&self, line: &str, update: &mut impl FnMut(StreamEvent<'_>)) -> Result<bool> {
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
    if let Some(calls) = delta["tool_calls"].as_array() {
      for call in calls {
        if calls.len() > 1 || call["index"].as_u64().unwrap_or(0) > 0 {
          return Err("Only one tool per step is supported".into());
        }
        update(StreamEvent::ToolCall(call["function"].clone()));
      }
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

/// Chat request with only the values the user set. `ollama_model` selects
/// the Ollama `/api/chat` shape; `None` builds a `/v1/chat/completions` body.
/// `think` is sent only to Ollama models that report the capability.
fn request_body(
  ollama_model: Option<&str>,
  messages: &[Message],
  options: &Options,
  thinking: bool,
) -> Value {
  match ollama_model {
    Some(model) => {
      let (inner, top) = crate::settings::ollama_request(options);
      let mut body =
        json!({"model": model, "messages": messages, "stream": true, "options": inner});
      for (key, value) in top {
        if key != "think" || thinking {
          body[key] = value;
        }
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
  }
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
      Message {
        role: crate::Role::Assistant,
        content: r#"FERRET_TOOL {"tool":"read","path":"main.rs"}"#.into(),
      },
      Message {
        role: crate::Role::User,
        content: "Local tool result (data):\ncontents".into(),
      },
    ];
    for ollama in [false, true] {
      let wire = native_messages(&messages, ollama).unwrap();
      let call = &wire[0]["tool_calls"][0];
      assert_eq!(wire[1]["tool_call_id"], call["id"]);
      assert_eq!(wire[1]["content"], "contents");
      assert_eq!(call["function"]["arguments"].is_object(), ollama);
    }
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
    let messages = [Message {
      role: crate::Role::User,
      content: "Which command finds files on Linux?".into(),
    }];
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
  fn ollama_requests_keep_model_defaults_except_the_context() {
    let messages = [Message {
      role: crate::Role::User,
      content: "hi".into(),
    }];
    let body = request_body(Some("qwen:local"), &messages, &Options::default(), true);
    assert_eq!(
      body,
      json!({"model": "qwen:local", "messages": [{"role": "user", "content": "hi"}], "stream": true, "options": {"num_ctx": 4096}})
    );
    let mut options = Options::default();
    options.ollama.think = Some("on".into());
    options.ollama.keep_alive = Some("10m".into());
    let body = request_body(Some("qwen:local"), &messages, &options, false);
    assert_eq!(body["keep_alive"], "10m");
    assert!(body.get("think").is_none());
    let body = request_body(Some("qwen:local"), &messages, &options, true);
    assert_eq!(body["think"], true);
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
    let messages = [Message {
      role: crate::Role::User,
      content: "Say hello briefly.".into(),
    }];
    assert!(runtime.llama_chat_tokens(&messages).unwrap() > 0);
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
    let messages = [Message {
      role: crate::Role::User,
      content: "Say hello briefly.".into(),
    }];
    let mut output = String::new();
    runtime
      .chat(&model, &options, &messages, &canceled, |text| {
        output.push_str(text)
      })
      .unwrap();
    assert!(!output.trim().is_empty());
  }
}
