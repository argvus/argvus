//! The messages a model receives for a conversation, and how older turns
//! are dropped when they no longer fit the context.

use crate::settings::{Backend, Options};
use crate::{Message, Role};

/// The request of a Chat turn: the conversation as typed, with plans sent
/// as assistant replies. A single system message appears only when the user
/// set one with `/system` or referenced files or skills. Tool calls and
/// their results belong to Plan and Build turns and are left out, so a
/// model without tool support never receives them.
pub fn chat_messages(conversation: &[Message], references: &[String]) -> Vec<Message> {
  let system: Vec<&str> = conversation
    .iter()
    .filter(|message| message.role == Role::System)
    .map(|message| message.content.as_str())
    .chain(references.iter().map(String::as_str))
    .collect();
  let mut messages = Vec::with_capacity(conversation.len() + 1);
  if !system.is_empty() {
    messages.push(Message::new(Role::System, system.join("\n\n")));
  }
  messages.extend(
    conversation
      .iter()
      .filter(|message| message.role != Role::System)
      .filter(|message| !message.display_only && !message.is_tool_exchange())
      .map(project),
  );
  messages
}

/// The wire form of a stored message: plans are assistant replies.
pub fn project(message: &Message) -> Message {
  Message {
    role: match message.role {
      Role::Plan => Role::Assistant,
      ref role => role.clone(),
    },
    ..message.clone()
  }
}

/// Conservative token estimate for runtimes that only report usage after
/// evaluation: two bytes per token plus the role overhead. Tool arguments
/// count as well, since a written file travels in them.
pub fn estimate_tokens(messages: &[Message]) -> usize {
  16 + messages
    .iter()
    .map(|message| {
      let calls: usize = message
        .tool_calls
        .iter()
        .map(|call| call.name.len() + call.arguments.to_string().len())
        .sum();
      (message.content.len() + calls).div_ceil(2) + 8
    })
    .sum::<usize>()
}

/// Prompt tokens available after reserving room for the reply: `max_tokens`
/// when set, otherwise a quarter of the context.
pub fn reply_budget(options: &Options, backend: Backend) -> usize {
  let context = options.context_for(backend) as usize;
  let reserve = options
    .sampling
    .max_tokens
    .map_or(context / 4, |limit| limit as usize);
  context.saturating_sub(reserve)
}

/// Result of fitting a conversation into its prompt budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fit {
  pub tokens: usize,
  /// Older user turns removed to make room.
  pub omitted: usize,
}

/// Remove the oldest complete user turns until `count` fits `budget`. The
/// turn starting at `current` and everything after it are always kept;
/// `current` follows the removal. `Ok(None)` means even that does not fit.
pub fn fit<E>(
  messages: &mut Vec<Message>,
  current: &mut usize,
  budget: usize,
  mut count: impl FnMut(&[Message]) -> Result<usize, E>,
) -> Result<Option<Fit>, E> {
  let mut omitted = 0;
  loop {
    let tokens = count(messages)?;
    if tokens <= budget {
      return Ok(Some(Fit { tokens, omitted }));
    }
    let user = |message: &Message| message.role == Role::User;
    let Some(first) = messages.iter().position(user) else {
      return Ok(None);
    };
    let Some(next) = messages[first + 1..].iter().position(user) else {
      return Ok(None);
    };
    let end = first + next + 1;
    if end > *current {
      return Ok(None);
    }
    *current -= end - first;
    messages.drain(first..end);
    omitted += 1;
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn message(role: Role, content: &str) -> Message {
    Message::new(role, content)
  }

  #[test]
  fn chat_sends_no_system_message_unless_the_user_asked_for_one() {
    let conversation = [
      message(Role::User, "plan it"),
      message(Role::Plan, "# Plan"),
      message(Role::User, "thanks"),
    ];
    assert_eq!(
      chat_messages(&conversation, &[]),
      [
        message(Role::User, "plan it"),
        message(Role::Assistant, "# Plan"),
        message(Role::User, "thanks"),
      ]
    );
    let mut conversation = conversation.to_vec();
    conversation.insert(0, message(Role::System, "Answer in French."));
    let messages = chat_messages(&conversation, &["File a.txt\nhello".into()]);
    assert_eq!(
      messages[0],
      message(Role::System, "Answer in French.\n\nFile a.txt\nhello")
    );
    assert_eq!(
      messages
        .iter()
        .filter(|message| message.role == Role::System)
        .count(),
      1
    );
  }

  #[test]
  fn chat_leaves_out_tool_calls_results_and_legacy_logs() {
    let call = crate::ToolCall {
      id: "call_0".into(),
      name: "read".into(),
      arguments: serde_json::json!({"path": "a"}),
    };
    let conversation = [
      message(Role::User, "read a"),
      Message::tool_request(call),
      Message::tool_result("call_0", "contents", false),
      Message {
        display_only: true,
        ..message(Role::Tool, "Read a\ncontents")
      },
      message(Role::Assistant, "It says contents."),
    ];
    assert_eq!(
      chat_messages(&conversation, &[]),
      [
        message(Role::User, "read a"),
        message(Role::Assistant, "It says contents."),
      ]
    );
  }

  #[test]
  fn estimate_counts_tool_arguments() {
    let call = crate::ToolCall {
      id: "call_0".into(),
      name: "write".into(),
      arguments: serde_json::json!({"content": "x".repeat(400)}),
    };
    assert!(estimate_tokens(&[Message::tool_request(call)]) > 200);
  }

  #[test]
  fn reply_budget_reserves_the_limit_or_a_quarter_of_the_context() {
    let mut options = Options::default();
    assert_eq!(reply_budget(&options, Backend::LlamaServer), 3072);
    options.sampling.max_tokens = Some(512);
    assert_eq!(reply_budget(&options, Backend::LlamaServer), 3584);
  }

  #[test]
  fn fitting_drops_whole_old_turns_and_keeps_the_current_one() {
    let mut messages = vec![
      message(Role::System, "s"),
      message(Role::User, "one"),
      message(Role::Assistant, "1"),
      message(Role::User, "two"),
      message(Role::Assistant, "2"),
      message(Role::User, "three"),
    ];
    let mut current = 5;
    let fit = fit(&mut messages, &mut current, 4, |m| Ok::<_, ()>(m.len()));
    assert_eq!(
      fit,
      Ok(Some(Fit {
        tokens: 4,
        omitted: 1
      }))
    );
    assert_eq!(current, 3);
    assert_eq!(messages[1].content, "two");
    let mut current = 3;
    assert_eq!(
      super::fit(&mut messages, &mut current, 1, |m| Ok::<_, ()>(m.len())),
      Ok(None)
    );
  }
}
