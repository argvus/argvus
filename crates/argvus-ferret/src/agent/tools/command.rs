//! Shell commands requested by the model.

use std::io;

use serde::Deserialize;
use serde_json::Value;

use super::{Tool, ToolContext, flag, lenient, object, parse, parse_io, text};
use crate::Permission;
use crate::agent::policy::Access;
use crate::agent::shell;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShellArguments {
  command: String,
  #[serde(default, deserialize_with = "lenient")]
  network: Option<bool>,
  #[serde(default, deserialize_with = "lenient")]
  unrestricted: Option<bool>,
}

pub struct Shell;

impl Tool for Shell {
  fn name(&self) -> &'static str {
    "shell"
  }
  fn description(&self) -> &'static str {
    "Run a shell command in the project directory, such as a build or tests. Not for reading or editing files."
  }
  fn parameters(&self) -> Value {
    object(
      &[("command", text(""))],
      &[
        ("network", flag("Request internet access")),
        (
          "unrestricted",
          flag("Request execution outside the workspace sandbox"),
        ),
      ],
    )
  }
  fn build_only(&self) -> bool {
    true
  }
  fn access(&self, arguments: &Value) -> Access {
    match parse::<ShellArguments>(arguments) {
      Ok(ShellArguments {
        unrestricted: Some(true),
        ..
      }) => Access::Unrestricted,
      Ok(ShellArguments {
        network: Some(true),
        ..
      }) => Access::Network,
      _ => Access::Execute,
    }
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    parse::<ShellArguments>(arguments).map(drop)
  }
  /// Commands run in the Bubblewrap sandbox unless the user approved
  /// `unrestricted` or granted full access.
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let ShellArguments {
      command,
      network,
      unrestricted,
    } = parse_io(arguments)?;
    if !context.build {
      return Err(io::Error::other("Read-only Plan mode"));
    }
    if unrestricted.unwrap_or(false) || context.permission == Permission::Full {
      shell::run(context.project, &command, context.canceled)
    } else {
      shell::isolated(
        context.project,
        &command,
        &shell::Sandbox {
          writable: context.permission != Permission::ReadOnly,
          network: network.unwrap_or(false),
          ro_binds: context.ro_binds,
        },
        context.canceled,
      )
    }
  }
}
