//! Handing a task to another agent. The turn runs the agent itself; this
//! tool only declares and checks the call.

use std::io;

use serde::Deserialize;
use serde_json::Value;

use super::{Tool, ToolContext, object, parse, text};
use crate::agent::policy::Access;
use crate::agent::profile::DELEGATE;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DelegateArguments {
  agent: String,
  task: String,
}

pub struct Delegate;

impl Tool for Delegate {
  fn name(&self) -> &'static str {
    DELEGATE
  }
  fn description(&self) -> &'static str {
    "Give a self-contained task to another agent. It starts without this conversation and returns its final answer and the files it changed."
  }
  fn parameters(&self) -> Value {
    object(
      &[
        ("agent", text("Agent to run")),
        (
          "task",
          text("The task with every path and detail the agent needs"),
        ),
      ],
      &[],
    )
  }
  fn build_only(&self) -> bool {
    false
  }
  /// The call itself only reads; each call of the agent is checked on its
  /// own, within this turn's mode and permission.
  fn access(&self, _arguments: &Value) -> Access {
    Access::Read
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    let DelegateArguments { agent, task } = parse(arguments)?;
    if agent.trim().is_empty() || task.trim().is_empty() {
      return Err("agent and task must not be empty".into());
    }
    Ok(())
  }
  fn run(&self, _arguments: &Value, _context: &mut ToolContext<'_>) -> io::Result<String> {
    Err(io::Error::other("delegate runs in the turn"))
  }
}
