//! `/compact`: the model summarizes the older turns of a conversation.
//! Requests then send the summary in their place, while the conversation
//! keeps every message.

use crate::{Message, Role, Summary};

/// Latest user turns `/compact` keeps as written.
pub const KEPT_TURNS: usize = 2;
/// Bytes of one tool call or result in the text the model summarizes.
const TOOL_TEXT_LIMIT: usize = 1024;

/// Instructions of the summarizing request.
const PROMPT: &str = "You summarize the earlier part of a conversation between a user and a coding assistant, so the assistant can continue without it. Keep the user's goals and requirements, decisions taken, file paths, commands and their results, errors, and what remains to be done. Write concise Markdown without a preamble.";

/// Index of the first message `/compact` keeps: the start of the
/// `kept`-th latest user turn. `None` when no message between `covered`,
/// where an earlier summary ends, and that turn is left to summarize.
pub fn split(messages: &[Message], covered: usize, kept: usize) -> Option<usize> {
  let first = messages
    .iter()
    .enumerate()
    .filter(|(_, message)| message.role == Role::User && !message.display_only)
    .map(|(index, _)| index)
    .rev()
    .nth(kept.checked_sub(1)?)?;
  let summarizable = messages
    .get(covered..first)?
    .iter()
    .any(|message| message.role != Role::System && !message.display_only);
  summarizable.then_some(first)
}

/// The request that summarizes `messages`, continuing `previous`. The
/// transcript keeps its latest `limit` bytes.
pub fn request(previous: Option<&str>, messages: &[Message], limit: usize) -> Vec<Message> {
  let mut text = String::new();
  if let Some(previous) = previous {
    text.push_str("Summary of the conversation before this part:\n");
    text.push_str(previous);
    text.push_str("\n\n");
  }
  text.push_str("Conversation to summarize:\n");
  text.push_str(&tail(&transcript(messages), limit));
  vec![
    Message::new(Role::System, PROMPT),
    Message::new(Role::User, text),
  ]
}

/// The messages a model receives: the system messages, the summary, then
/// the messages from `summary.first` on.
pub fn apply(messages: &[Message], summary: Option<&Summary>) -> Vec<Message> {
  let Some(summary) = summary.filter(|summary| summary.first <= messages.len()) else {
    return messages.to_vec();
  };
  let mut applied: Vec<Message> = messages
    .iter()
    .filter(|message| message.role == Role::System)
    .cloned()
    .collect();
  applied.push(Message::new(
    Role::System,
    format!("Summary of the earlier conversation:\n{}", summary.text),
  ));
  applied.extend(
    messages[summary.first..]
      .iter()
      .filter(|message| message.role != Role::System)
      .cloned(),
  );
  applied
}

/// The dialogue as text: who said what, with tool calls and results cut
/// to [`TOOL_TEXT_LIMIT`].
fn transcript(messages: &[Message]) -> String {
  let mut lines = Vec::new();
  for message in messages.iter().filter(|message| !message.display_only) {
    match message.role {
      Role::System => {}
      Role::User => lines.push(format!("User: {}", message.content)),
      Role::Assistant | Role::Plan => {
        if !message.content.trim().is_empty() {
          lines.push(format!("Assistant: {}", message.content));
        }
        for call in &message.tool_calls {
          let call = format!("Assistant called {} {}", call.name, call.arguments);
          lines.push(cut(&call, TOOL_TEXT_LIMIT));
        }
      }
      Role::Tool => {
        let label = if message.is_error {
          "Tool error"
        } else {
          "Tool result"
        };
        lines.push(cut(
          &format!("{label}: {}", message.content),
          TOOL_TEXT_LIMIT,
        ));
      }
    }
  }
  lines.join("\n\n")
}

/// `text` cut to its first `limit` bytes at a character boundary.
fn cut(text: &str, limit: usize) -> String {
  if text.len() <= limit {
    return text.to_owned();
  }
  let mut end = limit;
  while !text.is_char_boundary(end) {
    end -= 1;
  }
  format!("{} […]", &text[..end])
}

/// `text` cut to its last `limit` bytes at a character boundary.
fn tail(text: &str, limit: usize) -> String {
  if text.len() <= limit {
    return text.to_owned();
  }
  let mut start = text.len() - limit;
  while !text.is_char_boundary(start) {
    start += 1;
  }
  format!("[…]\n{}", &text[start..])
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::ToolCall;

  fn dialogue() -> Vec<Message> {
    vec![
      Message::new(Role::System, "Be brief."),
      Message::new(Role::User, "one"),
      Message::new(Role::Assistant, "1"),
      Message::new(Role::User, "two"),
      Message::new(Role::Assistant, "2"),
      Message::new(Role::User, "three"),
      Message::new(Role::Assistant, "3"),
    ]
  }

  #[test]
  fn the_latest_turns_are_kept() {
    let messages = dialogue();
    assert_eq!(split(&messages, 0, 2), Some(3));
    assert_eq!(split(&messages, 0, 3), None);
    // Nothing new since the summary that ends at the kept turns.
    assert_eq!(split(&messages, 3, 2), None);
    assert_eq!(split(&messages, 0, 0), None);
  }

  #[test]
  fn the_summary_replaces_the_covered_messages() {
    let summary = Summary {
      first: 3,
      text: "Counted to one.".into(),
    };
    let applied = apply(&dialogue(), Some(&summary));
    let contents: Vec<&str> = applied
      .iter()
      .map(|message| message.content.as_str())
      .collect();
    assert_eq!(
      contents,
      [
        "Be brief.",
        "Summary of the earlier conversation:\nCounted to one.",
        "two",
        "2",
        "three",
        "3"
      ]
    );
    assert_eq!(apply(&dialogue(), None), dialogue());
  }

  #[test]
  fn the_request_lists_calls_and_keeps_the_latest_text() {
    let call = ToolCall {
      id: "call_0".into(),
      name: "read".into(),
      arguments: serde_json::json!({"path": "a.rs"}),
    };
    let messages = vec![
      Message::new(Role::User, "fix a.rs"),
      Message::tool_request(call),
      Message::tool_result("call_0", "x".repeat(4000), false),
    ];
    let request = request(Some("Before."), &messages, 1 << 20);
    let text = &request[1].content;
    assert!(text.starts_with("Summary of the conversation before this part:\nBefore."));
    assert!(text.contains("Assistant called read {\"path\":\"a.rs\"}"));
    assert!(text.contains("Tool result: xxx"));
    assert!(text.len() < 2000, "{}", text.len());
    let short = super::request(None, &messages, 20);
    assert!(
      short[1]
        .content
        .starts_with("Conversation to summarize:\n[…]\n"),
      "{}",
      short[1].content
    );
    assert!(short[1].content.len() < 80);
  }
}
