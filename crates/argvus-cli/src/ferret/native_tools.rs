//! ARGVUS operations offered to Ferret's agents as extension tools. Each
//! one runs the `argvus` command as a separate process, so the Ferret
//! crate never depends on the desktop crates. Tools that only read run
//! without asking, also in Plan; the others change the desktop and are
//! confirmed unless access is full.

use std::io;
use std::path::Path;

use argvus_ferret::agent::hooks::expand;
use argvus_ferret::agent::policy::Access;
use argvus_ferret::agent::shell;
use argvus_ferret::agent::tools::{Tool, ToolContext};
use serde_json::{Value, json};

/// The dispatcher the tools run.
const ARGVUS: &str = "/usr/bin/argvus";

/// One `argvus` command offered as a tool.
pub(super) struct ArgvusTool {
  name: &'static str,
  description: &'static str,
  /// The command after `argvus`; `{value}` stands for the argument.
  command: &'static str,
  /// The one argument the model gives, with its description.
  argument: Option<(&'static str, &'static str)>,
  access: Access,
}

const TOOLS: [ArgvusTool; 4] = [
  ArgvusTool {
    name: "argvus__theme_list",
    description: "List the installed ARGVUS desktop themes.",
    command: "theme list",
    argument: None,
    access: Access::Read,
  },
  ArgvusTool {
    name: "argvus__theme_check",
    description: "Check an ARGVUS theme directory, such as one being written in the project, and report its problems.",
    command: "theme check {value}",
    argument: Some(("directory", "Theme directory, relative to the project")),
    access: Access::Read,
  },
  ArgvusTool {
    name: "argvus__theme_apply",
    description: "Apply an installed ARGVUS theme to the desktop.",
    command: "theme apply {value}",
    argument: Some(("id", "Theme ID from argvus__theme_list")),
    access: Access::System,
  },
  ArgvusTool {
    name: "argvus__diagnostics",
    description: "Check the ARGVUS installation: package files, failed services, the desktop session and Hyprland configuration errors.",
    command: "update verify",
    argument: None,
    access: Access::Read,
  },
];

/// The tools, when the `argvus` command is installed.
pub(super) fn available() -> impl Iterator<Item = &'static dyn Tool> {
  let installed = crate::exec::is_executable(Path::new(ARGVUS));
  TOOLS
    .iter()
    .filter(move |_| installed)
    .map(|tool| tool as &dyn Tool)
}

impl ArgvusTool {
  /// The argument the call gives, if the tool takes one.
  fn value<'v>(&self, arguments: &'v Value) -> Result<Option<&'v str>, String> {
    let Some((field, _)) = self.argument else {
      return Ok(None);
    };
    let value = arguments
      .get(field)
      .and_then(Value::as_str)
      .map(str::trim)
      .filter(|value| !value.is_empty())
      .ok_or_else(|| format!("{field} is required"))?;
    if value.starts_with('-') {
      return Err(format!("{field} cannot start with -"));
    }
    Ok(Some(value))
  }
}

impl Tool for ArgvusTool {
  fn name(&self) -> &str {
    self.name
  }
  fn description(&self) -> &str {
    self.description
  }
  fn parameters(&self) -> Value {
    match self.argument {
      Some((field, description)) => json!({
        "type": "object",
        "properties": {field: {"type": "string", "description": description}},
        "required": [field],
      }),
      None => json!({"type": "object", "properties": {}}),
    }
  }
  fn build_only(&self) -> bool {
    self.access != Access::Read
  }
  fn access(&self, _arguments: &Value) -> Access {
    self.access
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    self.value(arguments).map(drop)
  }
  /// Run `argvus` in the project directory and return its output.
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let value = self.value(arguments).map_err(io::Error::other)?;
    let command = format!(
      "{ARGVUS} {}",
      expand(self.command, "{value}", value.unwrap_or_default())
    );
    let output = shell::run(context.project, &command, context.canceled)?;
    if shell::succeeded(&output) {
      Ok(output)
    } else {
      Err(io::Error::other(output))
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn only_reading_tools_are_offered_in_plan_and_arguments_are_checked() {
    let apply = &TOOLS[2];
    assert!(apply.build_only());
    assert_eq!(apply.access(&json!({})), Access::System);
    assert!(apply.validate(&json!({})).is_err());
    assert!(apply.validate(&json!({"id": "--replace"})).is_err());
    assert!(apply.validate(&json!({"id": "sunset"})).is_ok());
    let list = &TOOLS[0];
    assert!(!list.build_only());
    assert_eq!(list.parameters()["properties"], json!({}));
    for tool in &TOOLS {
      assert!(tool.name.starts_with("argvus__"), "{}", tool.name);
    }
  }
}
