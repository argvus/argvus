//! A Model Context Protocol client over stdio. Each configured server is a
//! process that exchanges one JSON-RPC message per line; its tools become
//! extension tools named `mcp__<server>__<tool>`, which go through the
//! same policy and approvals as Ferret's own. Tools the server marks as
//! read-only run without asking, also in Plan; any other call is confirmed
//! unless access is full, because the server runs outside the sandbox.

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::agent::policy::Access;
use crate::agent::tools::{EXTENSION_SEPARATOR, Tool, ToolContext};

/// The protocol revision Ferret speaks.
const PROTOCOL_VERSION: &str = "2025-06-18";
/// How long a server may take to start and list its tools.
const START_TIMEOUT: Duration = Duration::from_secs(20);
/// How long one tool call may take.
const CALL_TIMEOUT: Duration = Duration::from_secs(300);
/// Pages of `tools/list` read from one server.
const PAGE_LIMIT: usize = 20;

/// One server of the `ferret.mcp` configuration.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
  /// The program to start, found through `PATH` when it has no slash.
  pub command: String,
  #[serde(default)]
  pub args: Vec<String>,
  /// Variables added to Ferret's environment.
  #[serde(default)]
  pub env: BTreeMap<String, String>,
  #[serde(default = "enabled")]
  pub enabled: bool,
}

fn enabled() -> bool {
  true
}

/// The configured servers by name.
pub type Servers = BTreeMap<String, ServerConfig>;

/// Read the `ferret.mcp` object: server names and their settings.
///
/// # Errors
///
/// Returns why the object does not describe servers.
pub fn parse_servers(value: &Value) -> Result<Servers, String> {
  let servers = Servers::deserialize(value).map_err(|error| error.to_string())?;
  match servers.keys().find(|name| !valid_name(name)) {
    Some(name) => Err(format!(
      "invalid server name {name}: use letters, digits and -"
    )),
    None => Ok(servers),
  }
}

/// Server names may not contain the separator of extension tool names.
fn valid_name(name: &str) -> bool {
  !name.is_empty()
    && name
      .chars()
      .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

/// A running server.
pub struct Server {
  name: String,
  connection: Mutex<Connection>,
}

struct Connection {
  child: Child,
  input: ChildStdin,
  lines: Receiver<String>,
  next_id: u64,
}

impl Drop for Connection {
  fn drop(&mut self) {
    let _ = self.child.kill();
    let _ = self.child.wait();
  }
}

impl Server {
  /// Start the server `name` and complete the protocol handshake.
  ///
  /// # Errors
  ///
  /// Returns why the process did not start or answer.
  pub fn start(name: &str, config: &ServerConfig) -> Result<Arc<Self>, String> {
    let mut child = Command::new(&config.command)
      .args(&config.args)
      .envs(&config.env)
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::null())
      .spawn()
      .map_err(|error| format!("{}: {error}", config.command))?;
    let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
      return Err("the server has no standard streams".into());
    };
    let (sender, lines) = mpsc::channel();
    std::thread::spawn(move || {
      for line in BufReader::new(output).lines() {
        let Ok(line) = line else { break };
        if sender.send(line).is_err() {
          break;
        }
      }
    });
    let server = Arc::new(Self {
      name: name.to_owned(),
      connection: Mutex::new(Connection {
        child,
        input,
        lines,
        next_id: 1,
      }),
    });
    let never = AtomicBool::new(false);
    server.request(
      "initialize",
      json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {},
        "clientInfo": {"name": "argvus-ferret", "version": env!("CARGO_PKG_VERSION")},
      }),
      START_TIMEOUT,
      &never,
    )?;
    server.notify("notifications/initialized", json!({}))?;
    Ok(server)
  }

  /// The server's tools as extension tools.
  ///
  /// # Errors
  ///
  /// Returns why the list could not be read.
  pub fn tools(self: &Arc<Self>) -> Result<Vec<McpTool>, String> {
    let never = AtomicBool::new(false);
    let mut tools = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..PAGE_LIMIT {
      let parameters = match &cursor {
        Some(cursor) => json!({ "cursor": cursor }),
        None => json!({}),
      };
      let page = self.request("tools/list", parameters, START_TIMEOUT, &never)?;
      for tool in page["tools"].as_array().into_iter().flatten() {
        if let Some(tool) = McpTool::new(self, tool) {
          tools.push(tool);
        }
      }
      cursor = page["nextCursor"].as_str().map(str::to_owned);
      if cursor.is_none() {
        break;
      }
    }
    Ok(tools)
  }

  fn notify(&self, method: &str, params: Value) -> Result<(), String> {
    let mut connection = self.lock()?;
    send(
      &mut connection.input,
      &json!({"jsonrpc": "2.0", "method": method, "params": params}),
    )
  }

  /// Send one request and wait for its response, answering requests from
  /// the server on the way. Cancelling sends `notifications/cancelled`.
  fn request(
    &self,
    method: &str,
    params: Value,
    timeout: Duration,
    canceled: &AtomicBool,
  ) -> Result<Value, String> {
    let mut connection = self.lock()?;
    let id = connection.next_id;
    connection.next_id += 1;
    send(
      &mut connection.input,
      &json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}),
    )?;
    let deadline = Instant::now() + timeout;
    loop {
      if canceled.load(Ordering::Relaxed) {
        let _ = send(
          &mut connection.input,
          &json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": id}}),
        );
        return Err("Canceled".into());
      }
      if Instant::now() >= deadline {
        return Err(format!("the server did not answer {method} in time"));
      }
      let line = match connection.lines.recv_timeout(Duration::from_millis(100)) {
        Ok(line) => line,
        Err(RecvTimeoutError::Timeout) => continue,
        Err(RecvTimeoutError::Disconnected) => return Err("the server exited".into()),
      };
      let Ok(message) = serde_json::from_str::<Value>(&line) else {
        continue;
      };
      if message.get("method").is_some() {
        if let Some(request) = message.get("id") {
          // Ferret offers no client features: answer pings, refuse the rest.
          let reply = if message["method"] == "ping" {
            json!({"jsonrpc": "2.0", "id": request, "result": {}})
          } else {
            json!({"jsonrpc": "2.0", "id": request, "error": {"code": -32601, "message": "Method not found"}})
          };
          send(&mut connection.input, &reply)?;
        }
        continue;
      }
      if message["id"] != json!(id) {
        continue;
      }
      if let Some(error) = message.get("error") {
        return Err(
          error["message"]
            .as_str()
            .unwrap_or("the server reported an error")
            .to_owned(),
        );
      }
      return Ok(message["result"].clone());
    }
  }

  fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, String> {
    self
      .connection
      .lock()
      .map_err(|_| format!("the connection to {} failed earlier", self.name))
  }
}

fn send(input: &mut ChildStdin, message: &Value) -> Result<(), String> {
  let mut line = message.to_string();
  line.push('\n');
  input
    .write_all(line.as_bytes())
    .and_then(|()| input.flush())
    .map_err(|error| format!("the server stopped reading: {error}"))
}

/// One tool of a server, offered to the model.
pub struct McpTool {
  server: Arc<Server>,
  /// `mcp__<server>__<tool>`.
  name: String,
  /// The name the server knows.
  remote: String,
  description: String,
  schema: Value,
  read_only: bool,
}

impl McpTool {
  fn new(server: &Arc<Server>, tool: &Value) -> Option<Self> {
    let remote = tool["name"].as_str()?.to_owned();
    let safe: String = remote
      .chars()
      .map(|character| {
        if character.is_ascii_alphanumeric() || character == '-' {
          character
        } else {
          '_'
        }
      })
      .collect();
    let mut schema = tool["inputSchema"].clone();
    if !schema.is_object() {
      schema = json!({});
    }
    schema["type"] = json!("object");
    if schema.get("properties").is_none() {
      schema["properties"] = json!({});
    }
    Some(Self {
      server: Arc::clone(server),
      name: format!(
        "mcp{EXTENSION_SEPARATOR}{}{EXTENSION_SEPARATOR}{safe}",
        server.name
      ),
      remote,
      description: tool["description"]
        .as_str()
        .unwrap_or_default()
        .chars()
        .take(1024)
        .collect(),
      schema,
      read_only: tool["annotations"]["readOnlyHint"] == json!(true),
    })
  }
}

impl Tool for McpTool {
  fn name(&self) -> &str {
    &self.name
  }
  fn description(&self) -> &str {
    &self.description
  }
  fn parameters(&self) -> Value {
    self.schema.clone()
  }
  fn build_only(&self) -> bool {
    !self.read_only
  }
  fn access(&self, _arguments: &Value) -> Access {
    if self.read_only {
      Access::Read
    } else {
      Access::System
    }
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    let missing: Vec<&str> = self.schema["required"]
      .as_array()
      .into_iter()
      .flatten()
      .filter_map(Value::as_str)
      .filter(|field| arguments.get(*field).is_none())
      .collect();
    if missing.is_empty() {
      Ok(())
    } else {
      Err(format!("missing fields: {}", missing.join(", ")))
    }
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let result = self
      .server
      .request(
        "tools/call",
        json!({"name": self.remote, "arguments": arguments}),
        CALL_TIMEOUT,
        context.canceled,
      )
      .map_err(io::Error::other)?;
    let text = content_text(&result);
    if result["isError"] == json!(true) {
      Err(io::Error::other(text))
    } else {
      Ok(text)
    }
  }
}

/// The text of a `tools/call` result. Other content is named, not sent.
fn content_text(result: &Value) -> String {
  let parts: Vec<String> = result["content"]
    .as_array()
    .into_iter()
    .flatten()
    .map(|part| match part["type"].as_str() {
      Some("text") => part["text"].as_str().unwrap_or_default().to_owned(),
      Some("resource_link" | "resource") => format!(
        "[resource {}]",
        part["uri"]
          .as_str()
          .or_else(|| part["resource"]["uri"].as_str())
          .unwrap_or_default()
      ),
      Some(kind) => format!("[{kind} content]"),
      None => String::new(),
    })
    .collect();
  if parts.is_empty() {
    result["structuredContent"].to_string()
  } else {
    parts.join("\n")
  }
}

/// Start every enabled server and collect its tools. A server that fails
/// is reported by name and left out.
pub fn start_all(servers: &Servers) -> (Vec<McpTool>, Vec<(String, String)>) {
  let mut tools = Vec::new();
  let mut failures = Vec::new();
  for (name, config) in servers.iter().filter(|(_, config)| config.enabled) {
    match Server::start(name, config).and_then(|server| server.tools()) {
      Ok(found) => tools.extend(found),
      Err(error) => failures.push((name.clone(), error)),
    }
  }
  (tools, failures)
}

#[cfg(test)]
mod tests {
  use super::*;

  /// A server written in shell: it answers the handshake, lists one
  /// read-only tool and one other, and echoes calls.
  const SERVER: &str = r#"
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9]*\).*/\1/p')
  case "$line" in
    *'"initialize"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"t","version":"1"}}}\n' "$id" ;;
    *'"tools/list"'*) printf '{"jsonrpc":"2.0","method":"notifications/message","params":{}}\n{"jsonrpc":"2.0","id":%s,"result":{"tools":[{"name":"look","description":"Look.","inputSchema":{"type":"object","properties":{"what":{"type":"string"}},"required":["what"]},"annotations":{"readOnlyHint":true}},{"name":"do.it","inputSchema":{"type":"object"}}]}}\n' "$id" ;;
    *'"tools/call"'*'"look"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"content":[{"type":"text","text":"seen"}]}}\n' "$id" ;;
    *'"tools/call"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"content":[{"type":"text","text":"failed"}],"isError":true}}\n' "$id" ;;
  esac
done
"#;

  fn server() -> Servers {
    let mut servers = Servers::new();
    servers.insert(
      "demo".into(),
      ServerConfig {
        command: "/bin/sh".into(),
        args: vec!["-c".into(), SERVER.into()],
        env: BTreeMap::new(),
        enabled: true,
      },
    );
    servers
  }

  fn call(tool: &McpTool, arguments: Value) -> io::Result<String> {
    let canceled = AtomicBool::new(false);
    let mut reads = std::collections::HashMap::new();
    let root = std::path::Path::new("/");
    let mut context = ToolContext {
      root,
      project: root,
      build: true,
      permission: crate::Permission::Ask,
      reads: &mut reads,
      ro_binds: &[],
      canceled: &canceled,
    };
    tool.run(&arguments, &mut context)
  }

  #[test]
  fn tools_of_a_stdio_server_are_listed_and_called() {
    let (tools, failures) = start_all(&server());
    assert!(failures.is_empty(), "{failures:?}");
    let names: Vec<&str> = tools.iter().map(|tool| tool.name()).collect();
    assert_eq!(names, ["mcp__demo__look", "mcp__demo__do_it"]);
    let (look, other) = (&tools[0], &tools[1]);
    assert_eq!(look.access(&json!({})), Access::Read);
    assert!(!look.build_only());
    assert_eq!(other.access(&json!({})), Access::System);
    assert!(other.build_only());
    assert!(look.validate(&json!({})).is_err());
    assert_eq!(call(look, json!({"what": "x"})).unwrap(), "seen");
    assert_eq!(call(other, json!({})).unwrap_err().to_string(), "failed");
  }

  #[test]
  fn servers_that_fail_are_reported_by_name() {
    let mut servers = server();
    servers.get_mut("demo").unwrap().command = "/nonexistent/server".into();
    let (tools, failures) = start_all(&servers);
    assert!(tools.is_empty());
    assert_eq!(failures[0].0, "demo");
  }

  #[test]
  fn configuration_names_and_fields_are_checked() {
    let servers =
      parse_servers(&json!({"files": {"command": "mcp-files", "args": ["/srv"]}})).unwrap();
    assert_eq!(servers["files"].args, ["/srv"]);
    assert!(servers["files"].enabled);
    assert!(parse_servers(&json!({"a__b": {"command": "x"}})).is_err());
    assert!(parse_servers(&json!({"a": {"command": "x", "cwd": "/"}})).is_err());
  }
}
