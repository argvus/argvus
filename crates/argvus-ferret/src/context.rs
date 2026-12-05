//! The messages a model receives for a conversation, and how older turns
//! are dropped when they no longer fit the context.

use crate::{Message, Role};

/// The request of a Chat turn: the conversation as typed, with plans sent
/// as assistant replies. A single system message appears only when the user
/// set one with `/system` or referenced files or skills.
pub fn chat_messages(conversation: &[Message], references: &[String]) -> Vec<Message> {
  let system: Vec<&str> = conversation
    .iter()
    .filter(|message| message.role == Role::System)
    .map(|message| message.content.as_str())
    .chain(references.iter().map(String::as_str))
    .collect();
  let mut messages = Vec::with_capacity(conversation.len() + 1);
  if !system.is_empty() {
    messages.push(Message {
      role: Role::System,
      content: system.join("\n\n"),
    });
  }
  messages.extend(
    conversation
      .iter()
      .filter(|message| message.role != Role::System)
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
    content: message.content.clone(),
  }
}

/// Conservative token estimate for runtimes that only report usage after
/// evaluation: two bytes per token plus the role overhead.
pub fn estimate_tokens(messages: &[Message]) -> usize {
  16 + messages
    .iter()
    .map(|message| message.content.len().div_ceil(2) + 8)
    .sum::<usize>()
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
    Message {
      role,
      content: content.into(),
    }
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
