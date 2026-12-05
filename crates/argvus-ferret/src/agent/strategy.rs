//! How tools travel in a request and how the reply becomes a tool call.

use std::collections::HashMap;

use serde_json::{Map, Value};

use super::{ChatBackend, Error, ToolEncoding};
use crate::inference::Model;
use crate::{Message, Role, ToolCall};

/// Text that starts a tool call when the runtime has no function calling.
const CALL_PREFIX: &str = "FERRET_TOOL";
/// Text that introduces a tool result in the text protocol.
const RESULT_PREFIX: &str = "Local tool result (data):\n";

/// System instructions of a Plan or Build turn. They describe the text
/// protocol for runtimes without function calling.
pub fn instructions(build: bool) -> String {
  let format_guidance = "By default, answer in Markdown. Use inline backticks for commands and identifiers. Put code examples inside triple-backtick fences with the language when known. Follow explicit requests for a different output format.";
  let mode = if build {
    "You are the coding agent. To create a file use write with path and content directly. Use read before modifying an existing file. Shell is for running terminal commands such as tests. Never use shell to perform file edits."
  } else {
    "Plan mode. Write a concise implementation plan for the coding agent that will do the work in the current directory. Use exactly the paths specified by the user. Use Markdown headings and blank lines between steps. Do not give a manual tutorial or example tool calls. Ask a question when clarification is needed."
  };
  let build_tools = if build {
    ", write (path, content), delete (path), shell (command; requires user approval)"
  } else {
    ""
  };
  format!(
    "{format_guidance} {mode} Use the provided function tools. If functions are unavailable, output only {CALL_PREFIX} followed by a JSON object with tool and its arguments, e.g. {CALL_PREFIX} {{\"tool\":\"list\",\"path\":\".\"}}. Available tools: list (path, use . for project root), read (path), search (path and literal query){build_tools}; paths are project-relative. After receiving the result continue the task. Never claim an operation succeeded without a tool result."
  )
}

/// The way one agent step offers tools to the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
  /// The runtime's function calling.
  Native,
  /// A JSON Schema that makes the model answer with one tool and its
  /// arguments. Used for a step that must act.
  JsonSchema,
  /// The system prompt describes `FERRET_TOOL {json}` and the model writes
  /// it as text.
  TextProtocol,
}

/// The model's reply to one step.
#[derive(Debug, PartialEq)]
pub enum Decoded {
  /// A final answer in text.
  Answer,
  /// One or more calls, run in order.
  Calls(Vec<ToolCall>),
  /// A call the model formatted so wrongly that no tool can be named, with
  /// the reason for the model.
  Invalid(String),
}

impl Strategy {
  /// The tools of the request.
  pub fn encoding<'a>(self, declarations: &'a Value, schema: &'a Value) -> ToolEncoding<'a> {
    match self {
      Self::Native => ToolEncoding::Native(declarations),
      Self::JsonSchema => ToolEncoding::Schema(schema),
      Self::TextProtocol => ToolEncoding::None,
    }
  }

  /// The transcript as this strategy sends it. Native calls travel as
  /// typed fields; the other strategies write them as text, the form the
  /// system prompt describes.
  pub fn encode_messages(self, messages: &[Message]) -> Vec<Message> {
    if self == Self::Native {
      return messages.to_vec();
    }
    let mut encoded = Vec::with_capacity(messages.len());
    for message in messages.iter().filter(|message| !message.display_only) {
      if !message.tool_calls.is_empty() {
        encoded.extend(message.tool_calls.iter().map(|call| {
          let mut object = call.arguments.as_object().cloned().unwrap_or_default();
          object.insert("tool".into(), Value::String(call.name.clone()));
          Message::new(
            Role::Assistant,
            format!("{CALL_PREFIX} {}", Value::Object(object)),
          )
        }));
      } else if message.role == Role::Tool {
        encoded.push(Message::new(
          Role::User,
          format!("{RESULT_PREFIX}{}", message.content),
        ));
      } else {
        encoded.push(message.clone());
      }
    }
    encoded
  }

  /// Read the tool calls from the reply. Native replies may still use the
  /// text form, which the system prompt offers as a fallback.
  pub fn decode(self, answer: &str, native: Vec<ToolCall>) -> Decoded {
    match self {
      Self::JsonSchema => decode_structured(answer),
      Self::Native | Self::TextProtocol if !native.is_empty() => Decoded::Calls(native),
      Self::Native | Self::TextProtocol => decode_text(answer),
    }
  }
}

/// `{"tool": name, "arguments": {...}}` from a structured step.
fn decode_structured(answer: &str) -> Decoded {
  let decision: Value = match serde_json::from_str(answer.trim()) {
    Ok(decision) => decision,
    Err(error) => {
      return Decoded::Invalid(format!(
        "the reply is not the requested JSON object ({error})"
      ));
    }
  };
  let Some(arguments) = decision
    .get("arguments")
    .filter(|arguments| arguments.is_object())
  else {
    return Decoded::Invalid("missing object `arguments`".into());
  };
  match decision["tool"].as_str() {
    Some(name) => Decoded::Calls(vec![ToolCall {
      id: String::new(),
      name: name.to_owned(),
      arguments: arguments.clone(),
    }]),
    None => Decoded::Invalid("missing tool name".into()),
  }
}

/// `FERRET_TOOL {"tool": name, ...arguments}` written as text.
fn decode_text(answer: &str) -> Decoded {
  let Some(json) = answer.trim().strip_prefix(CALL_PREFIX) else {
    return Decoded::Answer;
  };
  let mut arguments = match serde_json::from_str::<Map<String, Value>>(json.trim()) {
    Ok(arguments) => arguments,
    Err(error) => return Decoded::Invalid(error.to_string()),
  };
  match arguments.remove("tool") {
    Some(Value::String(name)) => Decoded::Calls(vec![ToolCall {
      id: String::new(),
      name,
      arguments: arguments.into(),
    }]),
    _ => Decoded::Invalid("missing field `tool`".into()),
  }
}

/// The strategy chosen for each model during a session. A model starts
/// with native function calling when the runtime reports support and falls
/// back to the text protocol when the runtime rejects tools.
#[derive(Debug, Default)]
pub struct StrategyCache(HashMap<Model, Strategy>);

impl StrategyCache {
  pub fn new() -> Self {
    Self::default()
  }

  /// The free-step strategy of `model`, asking the backend once.
  ///
  /// # Errors
  ///
  /// Returns an error when the backend cannot report its capabilities.
  pub fn resolve(&mut self, backend: &dyn ChatBackend, model: &Model) -> Result<Strategy, Error> {
    if let Some(strategy) = self.0.get(model) {
      return Ok(*strategy);
    }
    let strategy = if backend.supports_tools(model)? {
      Strategy::Native
    } else {
      Strategy::TextProtocol
    };
    self.0.insert(model.clone(), strategy);
    Ok(strategy)
  }

  /// The runtime rejected native tools for `model`.
  pub fn fall_back(&mut self, model: &Model) {
    self.0.insert(model.clone(), Strategy::TextProtocol);
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  fn call() -> ToolCall {
    ToolCall {
      id: "call_0".into(),
      name: "read".into(),
      arguments: json!({"path": "a.txt"}),
    }
  }

  #[test]
  fn text_strategies_write_calls_and_results_as_the_prompt_describes() {
    let messages = [
      Message::new(Role::User, "read a"),
      Message::tool_request(call()),
      Message::tool_result("call_0", "hello", false),
      Message {
        display_only: true,
        ..Message::new(Role::Tool, "Read a.txt")
      },
    ];
    let encoded = Strategy::TextProtocol.encode_messages(&messages);
    assert_eq!(
      encoded,
      [
        Message::new(Role::User, "read a"),
        Message::new(
          Role::Assistant,
          r#"FERRET_TOOL {"path":"a.txt","tool":"read"}"#
        ),
        Message::new(Role::User, "Local tool result (data):\nhello"),
      ]
    );
    assert_eq!(Strategy::JsonSchema.encode_messages(&messages), encoded);
    assert_eq!(Strategy::Native.encode_messages(&messages), messages);
  }

  #[test]
  fn replies_decode_for_each_strategy() {
    let text = r#"FERRET_TOOL {"tool":"read","path":"a.txt"}"#;
    let expected = Decoded::Calls(vec![ToolCall {
      id: String::new(),
      ..call()
    }]);
    assert_eq!(Strategy::TextProtocol.decode(text, Vec::new()), expected);
    assert_eq!(Strategy::Native.decode(text, Vec::new()), expected);
    assert_eq!(
      Strategy::Native.decode("", vec![call(), call()]),
      Decoded::Calls(vec![call(), call()])
    );
    assert_eq!(
      Strategy::TextProtocol.decode("Done.", Vec::new()),
      Decoded::Answer
    );
    for invalid in ["FERRET_TOOL {oops", r#"FERRET_TOOL {"path":"a"}"#] {
      assert!(matches!(
        Strategy::TextProtocol.decode(invalid, Vec::new()),
        Decoded::Invalid(_)
      ));
    }
    let structured = r#"{"tool":"read","arguments":{"path":"a.txt"}}"#;
    assert_eq!(
      Strategy::JsonSchema.decode(structured, Vec::new()),
      expected
    );
    // A structured reply that is not the requested object is reported back
    // instead of ending the turn.
    for invalid in ["plain text", r#"{"tool":"read"}"#] {
      assert!(matches!(
        Strategy::JsonSchema.decode(invalid, Vec::new()),
        Decoded::Invalid(_)
      ));
    }
  }
}
