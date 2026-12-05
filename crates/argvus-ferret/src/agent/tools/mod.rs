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
mod files;
mod search;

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

/// One operation offered to the model.
pub trait Tool: Sync {
  fn name(&self) -> &'static str;
  fn description(&self) -> &'static str;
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

/// Find a tool by the name the model used.
pub fn find(name: &str) -> Option<&'static dyn Tool> {
  TOOLS.iter().copied().find(|tool| tool.name() == name)
}

fn offered(build: bool) -> impl Iterator<Item = &'static dyn Tool> {
  TOOLS
    .iter()
    .copied()
    .filter(move |tool| build || !tool.build_only())
}

/// Native function declarations; Plan gets only the reading tools.
pub fn declarations(build: bool) -> Value {
  offered(build)
    .map(|tool| {
      json!({"type":"function","function":{"name":tool.name(),"description":tool.description(),"parameters":tool.parameters()}})
    })
    .collect()
}

/// The tools as the text protocol lists them: `name(required, optional?)`,
/// required fields in declared order and optional ones by name, so the
/// prompt does not depend on how the JSON map orders its keys.
pub fn signatures(build: bool) -> String {
  offered(build)
    .map(|tool| {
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
    })
    .collect::<Vec<_>>()
    .join(", ")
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
fn clean(path: &Path) -> PathBuf {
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
  if output.len() <= OUTPUT_LIMIT {
    return output;
  }
  let kept = cut(&output, OUTPUT_LIMIT);
  format!("{kept}\n[truncated: {} bytes]", output.len() - kept.len())
}

#[cfg(test)]
mod tests;
