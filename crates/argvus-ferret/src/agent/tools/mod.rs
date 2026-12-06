//! Project operations the model may request in Plan and Build.

use std::collections::HashMap;
use std::ffi::CString;
use std::fmt::Display;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::AtomicBool;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value, json};

use super::policy::Access;
use crate::Permission;

mod command;
mod delegate;
mod files;
mod search;

pub(super) use files::known_files;

/// Largest project file a tool reads, compares or searches.
const FILE_LIMIT: u64 = 1 << 20;
/// Bytes of one tool result sent back to the model.
pub const OUTPUT_LIMIT: usize = 16384;
/// Directories a listing or search never enters.
const SKIPPED_DIRECTORIES: [&str; 3] = [".git", "target", "node_modules"];

/// State a tool works with during one turn.
pub struct ToolContext<'a> {
  /// Directory that relative paths resolve against: the working directory,
  /// or `/` for an approved path outside it.
  pub root: &'a Path,
  /// Working directory where commands run.
  pub project: &'a Path,
  pub build: bool,
  pub permission: Permission,
  /// Contents the model has seen, by path. Edit, Write and Delete refuse to
  /// touch a file that changed since then.
  pub reads: &'a mut HashMap<PathBuf, String>,
  /// Host directories the command sandbox mounts read-only.
  pub ro_binds: &'a [String],
  pub canceled: &'a AtomicBool,
}

/// What a tool learned before the user is asked.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Prepared {
  /// The file changed since the model read it.
  pub changed: bool,
  /// The change the approval shows, as a unified diff.
  pub preview: Option<String>,
}

/// Separates the parts of an extension tool name, such as
/// `mcp__server__tool`. Ferret's own tools never contain it.
pub const EXTENSION_SEPARATOR: &str = "__";

/// One operation offered to the model.
pub trait Tool: Sync {
  fn name(&self) -> &str;
  fn description(&self) -> &str;
  /// JSON Schema of the arguments.
  fn parameters(&self) -> Value;
  /// Plan does not offer the tool.
  fn build_only(&self) -> bool;
  /// What the call does with these arguments.
  fn access(&self, arguments: &Value) -> Access;
  /// Check the arguments against the declared fields.
  ///
  /// # Errors
  ///
  /// Returns the reason the arguments are invalid, for the model to read.
  fn validate(&self, arguments: &Value) -> Result<(), String>;
  /// Record what the approval depends on before asking the user.
  ///
  /// # Errors
  ///
  /// Returns an error when the call cannot succeed, so the user is not
  /// asked about it.
  fn prepare(&self, _arguments: &Value, _context: &mut ToolContext<'_>) -> io::Result<Prepared> {
    Ok(Prepared::default())
  }
  /// Run the call and return the text sent back to the model.
  ///
  /// # Errors
  ///
  /// Returns an error when the arguments are invalid or the operation fails.
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String>;
}

/// Tools in the order they are declared to the model.
static TOOLS: [&dyn Tool; 8] = [
  &files::Read,
  &search::Grep,
  &search::Glob,
  &search::List,
  &files::Edit,
  &files::WriteFile,
  &files::Delete,
  &command::Shell,
];

/// Find a project tool by the name the model used. `delegate` is not one:
/// only a [`Toolset`] that can delegate offers it.
pub fn find(name: &str) -> Option<&'static dyn Tool> {
  TOOLS.iter().copied().find(|tool| tool.name() == name)
}

/// Find any tool, `delegate` included, whether or not a turn offers it.
pub fn find_any(name: &str) -> Option<&'static dyn Tool> {
  find(name).or_else(|| (name == delegate::Delegate.name()).then_some(&delegate::Delegate as _))
}

fn offered(build: bool) -> impl Iterator<Item = &'static dyn Tool> {
  TOOLS
    .iter()
    .copied()
    .filter(move |tool| build || !tool.build_only())
}

/// The tools one turn offers: those of the mode that the agent allows,
/// Ferret's own first, then the extension tools the frontend provides, and
/// `delegate` when there are agents to hand tasks to.
pub struct Toolset<'a> {
  tools: Vec<&'a dyn Tool>,
  /// Every extension tool of the turn, offered or not.
  extensions: &'a [&'a dyn Tool],
  /// Agents `delegate` may run, as `(name, description)`.
  agents: Vec<(String, String)>,
}

impl<'a> Toolset<'a> {
  pub fn new(
    build: bool,
    allows: impl Fn(&str) -> bool,
    agents: Vec<(String, String)>,
    extensions: &'a [&'a dyn Tool],
  ) -> Self {
    let mut tools: Vec<&'a dyn Tool> = offered(build)
      .map(|tool| tool as &'a dyn Tool)
      .chain(
        extensions
          .iter()
          .copied()
          .filter(|tool| build || !tool.build_only()),
      )
      .filter(|tool| allows(tool.name()))
      .collect();
    let agents = if allows(delegate::Delegate.name()) {
      agents
    } else {
      Vec::new()
    };
    if !agents.is_empty() {
      tools.push(&delegate::Delegate);
    }
    Self {
      tools,
      extensions,
      agents,
    }
  }

  /// The offered tool named `name`.
  pub fn find(&self, name: &str) -> Option<&'a dyn Tool> {
    self.tools.iter().copied().find(|tool| tool.name() == name)
  }

  /// Any tool named `name`, whether or not this turn offers it.
  pub fn known(&self, name: &str) -> Option<&'a dyn Tool> {
    find_any(name).or_else(|| {
      self
        .extensions
        .iter()
        .copied()
        .find(|tool| tool.name() == name)
    })
  }

  pub fn names(&self) -> Vec<&str> {
    self.tools.iter().map(|tool| tool.name()).collect()
  }

  /// Names of the agents `delegate` may run.
  pub fn agents(&self) -> Vec<&str> {
    self.agents.iter().map(|(name, _)| name.as_str()).collect()
  }

  /// Native function declarations. The `agent` field of `delegate` lists
  /// the agents with their descriptions.
  pub fn declarations(&self) -> Value {
    self
      .tools
      .iter()
      .map(|tool| {
        let mut parameters = tool.parameters();
        if tool.name() == delegate::Delegate.name() {
          let described: Vec<String> = self
            .agents
            .iter()
            .map(|(name, description)| format!("{name} ({description})"))
            .collect();
          parameters["properties"]["agent"] = json!({
            "type": "string",
            "enum": self.agents(),
            "description": format!("Agent to run: {}", described.join("; ")),
          });
        }
        json!({"type":"function","function":{"name":tool.name(),"description":tool.description(),"parameters":parameters}})
      })
      .collect()
  }

  /// The tools as the text protocol lists them: `name(required,
  /// optional?)`, required fields in declared order and optional ones by
  /// name, so the prompt does not depend on how the JSON map orders its
  /// keys. The agents `delegate` may run follow the list.
  pub fn signatures(&self) -> String {
    let mut text = self
      .tools
      .iter()
      .map(|tool| signature(*tool))
      .collect::<Vec<_>>()
      .join(", ");
    if !self.agents.is_empty() {
      text.push_str(&format!(". Agents: {}", self.agents().join(", ")));
    }
    text
  }
}

/// Native function declarations of every tool of the mode.
pub fn declarations(build: bool) -> Value {
  Toolset::new(build, |_| true, Vec::new(), &[]).declarations()
}

/// The text protocol list of every tool of the mode.
pub fn signatures(build: bool) -> String {
  Toolset::new(build, |_| true, Vec::new(), &[]).signatures()
}

/// `name(required, optional?)` for one tool.
fn signature(tool: &dyn Tool) -> String {
  let parameters = tool.parameters();
  let required: Vec<&str> = parameters["required"]
    .as_array()
    .into_iter()
    .flatten()
    .filter_map(Value::as_str)
    .collect();
  let mut optional: Vec<&str> = parameters["properties"]
    .as_object()
    .into_iter()
    .flatten()
    .map(|(field, _)| field.as_str())
    .filter(|field| !required.contains(field))
    .collect();
  optional.sort_unstable();
  let fields: Vec<String> = required
    .iter()
    .map(|field| field.to_string())
    .chain(optional.iter().map(|field| format!("{field}?")))
    .collect();
  format!("{}({})", tool.name(), fields.join(", "))
}

/// Schema of a structured step: one of the declared tools and its
/// arguments, whose fields are those of every declared tool.
pub fn action_schema(declarations: &Value) -> Value {
  let mut names = Vec::new();
  let mut properties = Map::new();
  for tool in declarations.as_array().into_iter().flatten() {
    let function = &tool["function"];
    names.push(function["name"].clone());
    for (field, schema) in function["parameters"]["properties"]
      .as_object()
      .into_iter()
      .flatten()
    {
      properties
        .entry(field.clone())
        .or_insert_with(|| schema.clone());
    }
  }
  json!({"type":"object","properties":{"tool":{"type":"string","enum":names},"arguments":{"type":"object","properties":properties,"additionalProperties":false}},"required":["tool","arguments"],"additionalProperties":false})
}

/// An object schema: `required` and `optional` fields with their schemas.
fn object(required: &[(&str, Value)], optional: &[(&str, Value)]) -> Value {
  let properties: Map<String, Value> = required
    .iter()
    .chain(optional)
    .map(|(field, schema)| (field.to_string(), schema.clone()))
    .collect();
  let required: Vec<&str> = required.iter().map(|(field, _)| *field).collect();
  json!({"type":"object","properties":properties,"required":required})
}

fn text(description: &str) -> Value {
  if description.is_empty() {
    json!({"type":"string"})
  } else {
    json!({"type":"string","description":description})
  }
}

fn integer(description: &str) -> Value {
  json!({"type":"integer","description":description})
}

fn flag(description: &str) -> Value {
  json!({"type":"boolean","description":description})
}

fn parse<T: DeserializeOwned>(arguments: &Value) -> Result<T, String> {
  T::deserialize(arguments).map_err(|error| error.to_string())
}

fn parse_io<T: DeserializeOwned>(arguments: &Value) -> io::Result<T> {
  parse(arguments).map_err(io::Error::other)
}

/// An optional number or boolean that small models may also send as a
/// string, such as `"10"` or `"true"`.
fn lenient<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
  D: Deserializer<'de>,
  T: Deserialize<'de> + FromStr,
  T::Err: Display,
{
  #[derive(Deserialize)]
  #[serde(untagged)]
  enum Lenient<T> {
    Value(T),
    Text(String),
  }
  match Option::<Lenient<T>>::deserialize(deserializer)? {
    None => Ok(None),
    Some(Lenient::Value(value)) => Ok(Some(value)),
    Some(Lenient::Text(text)) => text
      .trim()
      .parse()
      .map(Some)
      .map_err(serde::de::Error::custom),
  }
}

/// `path` without `.` components, the form reads are recorded under.
pub(super) fn clean(path: &Path) -> PathBuf {
  path
    .components()
    .filter(|part| *part != Component::CurDir)
    .collect()
}

/// Open `relative` below `root` one component at a time without following
/// symbolic links. `.git` is reserved.
fn directory(root: &Path, relative: &Path) -> io::Result<File> {
  walk_directories(root, relative, false)
}

/// Like [`directory`], creating the missing directories on the way.
fn create_directories(root: &Path, relative: &Path) -> io::Result<File> {
  walk_directories(root, relative, true)
}

fn walk_directories(root: &Path, relative: &Path, create: bool) -> io::Result<File> {
  let mut directory = File::open(root)?;
  for part in relative.components() {
    if part == Component::CurDir {
      continue;
    }
    let Component::Normal(name) = part else {
      return Err(io::Error::other("Invalid project path"));
    };
    if name == ".git" {
      return Err(io::Error::other("Reserved directory"));
    }
    if create {
      let c_name = CString::new(name.as_bytes())?;
      // SAFETY: the directory descriptor and the name stay live for the call.
      let status = unsafe { libc::mkdirat(directory.as_raw_fd(), c_name.as_ptr(), 0o777) };
      if status != 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::EEXIST) {
          return Err(error);
        }
      }
    }
    directory = OpenOptions::new()
      .read(true)
      .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
      .open(descriptor_path(&directory).join(name))?;
  }
  Ok(directory)
}

fn descriptor_path(file: &File) -> PathBuf {
  PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()))
}

/// `text` cut to at most `limit` bytes at a character boundary.
fn cut(text: &str, limit: usize) -> &str {
  if text.len() <= limit {
    return text;
  }
  let mut end = limit;
  while !text.is_char_boundary(end) {
    end -= 1;
  }
  &text[..end]
}

/// `output` cut to [`OUTPUT_LIMIT`] bytes, with a note of what was left out.
pub fn bounded(output: String) -> String {
  bounded_to(output, OUTPUT_LIMIT)
}

/// `output` cut to `limit` bytes, with a note of what was left out.
pub fn bounded_to(output: String, limit: usize) -> String {
  if output.len() <= limit {
    return output;
  }
  let kept = cut(&output, limit);
  format!("{kept}\n[truncated: {} bytes]", output.len() - kept.len())
}

#[cfg(test)]
mod tests;
