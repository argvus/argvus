//! Project operations the model may request in Plan and Build.

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Write as _};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::AtomicBool;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use super::policy::Access;
use super::shell;
use crate::Permission;
use crate::workspace::read_text;

/// Largest project file a tool reads or compares.
const FILE_LIMIT: u64 = 65536;
/// Entries listed from one directory.
const LIST_LIMIT: usize = 256;
/// Matching lines returned by one search.
const SEARCH_LIMIT: usize = 100;

/// State a tool works with during one turn.
pub struct ToolContext<'a> {
  /// Directory that relative paths resolve against: the working directory,
  /// or `/` for an approved path outside it.
  pub root: &'a Path,
  /// Working directory where commands run.
  pub project: &'a Path,
  pub build: bool,
  pub permission: Permission,
  /// Contents the model has seen, by path. Write and Delete refuse to
  /// touch a file that changed since then.
  pub reads: &'a mut HashMap<PathBuf, String>,
  /// Host directories the command sandbox mounts read-only.
  pub ro_binds: &'a [String],
  pub canceled: &'a AtomicBool,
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
  /// Record what the approval depends on before asking the user, and
  /// report whether the file changed since the model read it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read.
  fn prepare(&self, _arguments: &Value, _context: &mut ToolContext<'_>) -> io::Result<bool> {
    Ok(false)
  }
  /// Run the call and return the text sent back to the model.
  ///
  /// # Errors
  ///
  /// Returns an error when the arguments are invalid or the operation fails.
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String>;
}

/// Tools in the order they are declared to the model.
static TOOLS: [&dyn Tool; 6] = [&Read, &List, &Search, &WriteFile, &Delete, &Shell];

/// Find a tool by the name the model used.
pub fn find(name: &str) -> Option<&'static dyn Tool> {
  TOOLS.iter().copied().find(|tool| tool.name() == name)
}

/// Native function declarations; Plan gets only the reading tools.
pub fn declarations(build: bool) -> Value {
  TOOLS
    .iter()
    .filter(|tool| build || !tool.build_only())
    .map(|tool| {
      json!({"type":"function","function":{"name":tool.name(),"description":tool.description(),"parameters":tool.parameters()}})
    })
    .collect()
}

/// Schema of a structured step: one tool and its arguments.
pub fn action_schema(declarations: &Value) -> Value {
  let names: Vec<_> = declarations
    .as_array()
    .into_iter()
    .flatten()
    .map(|tool| tool["function"]["name"].clone())
    .collect();
  json!({"type":"object","properties":{"tool":{"type":"string","enum":names},"arguments":{"type":"object","properties":{"path":{"type":"string","description":"Relative to the working directory. For a file in the directory use its bare filename."},"content":{"type":"string"},"query":{"type":"string"},"command":{"type":"string"},"network":{"type":"boolean"},"unrestricted":{"type":"boolean"}},"additionalProperties":false}},"required":["tool","arguments"],"additionalProperties":false})
}

/// An object schema whose fields are all required strings.
fn string_fields(fields: &[&str]) -> Value {
  let properties: Map<String, Value> = fields
    .iter()
    .map(|field| (field.to_string(), json!({"type":"string"})))
    .collect();
  json!({"type":"object","properties":properties,"required":fields})
}

fn parse<T: DeserializeOwned>(arguments: &Value) -> Result<T, String> {
  T::deserialize(arguments).map_err(|error| error.to_string())
}

fn parse_io<T: DeserializeOwned>(arguments: &Value) -> io::Result<T> {
  parse(arguments).map_err(io::Error::other)
}

/// Open `relative` below `root` one component at a time without following
/// symbolic links. `.git` is reserved.
fn directory(root: &Path, relative: &Path) -> io::Result<File> {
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PathArguments {
  path: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchArguments {
  path: PathBuf,
  query: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WriteArguments {
  path: PathBuf,
  content: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShellArguments {
  command: String,
  #[serde(default)]
  network: bool,
  #[serde(default)]
  unrestricted: bool,
}

struct Read;

impl Tool for Read {
  fn name(&self) -> &'static str {
    "read"
  }
  fn description(&self) -> &'static str {
    "Read a project file"
  }
  fn parameters(&self) -> Value {
    string_fields(&["path"])
  }
  fn build_only(&self) -> bool {
    false
  }
  fn access(&self, _arguments: &Value) -> Access {
    Access::Read
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    parse::<PathArguments>(arguments).map(drop)
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let PathArguments { path } = parse_io(arguments)?;
    let content = read_text(context.root, &path, FILE_LIMIT)?;
    context.reads.insert(path, content.clone());
    Ok(content)
  }
}

struct List;

impl Tool for List {
  fn name(&self) -> &'static str {
    "list"
  }
  fn description(&self) -> &'static str {
    "List a project directory"
  }
  fn parameters(&self) -> Value {
    string_fields(&["path"])
  }
  fn build_only(&self) -> bool {
    false
  }
  fn access(&self, _arguments: &Value) -> Access {
    Access::Read
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    parse::<PathArguments>(arguments).map(drop)
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let PathArguments { path } = parse_io(arguments)?;
    let listed = directory(context.root, &path)?;
    let mut names = std::fs::read_dir(descriptor_path(&listed))?
      .take(LIST_LIMIT)
      .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
      .collect::<Result<Vec<_>, _>>()?;
    names.sort();
    Ok(names.join("\n"))
  }
}

struct Search;

impl Tool for Search {
  fn name(&self) -> &'static str {
    "search"
  }
  fn description(&self) -> &'static str {
    "Search a file for a literal string"
  }
  fn parameters(&self) -> Value {
    string_fields(&["path", "query"])
  }
  fn build_only(&self) -> bool {
    false
  }
  fn access(&self, _arguments: &Value) -> Access {
    Access::Read
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    parse::<SearchArguments>(arguments).map(drop)
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let SearchArguments { path, query } = parse_io(arguments)?;
    let text = read_text(context.root, &path, FILE_LIMIT)?;
    Ok(
      text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(&query))
        .take(SEARCH_LIMIT)
        .map(|(index, line)| format!("{}: {line}", index + 1))
        .collect::<Vec<_>>()
        .join("\n"),
    )
  }
}

struct WriteFile;

impl Tool for WriteFile {
  fn name(&self) -> &'static str {
    "write"
  }
  fn description(&self) -> &'static str {
    "Create or update a file"
  }
  fn parameters(&self) -> Value {
    string_fields(&["path", "content"])
  }
  fn build_only(&self) -> bool {
    true
  }
  fn access(&self, _arguments: &Value) -> Access {
    Access::Write
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    parse::<WriteArguments>(arguments).map(drop)
  }
  /// A file the model read is compared again; when it changed, the new
  /// contents become the reference and the user is asked to overwrite.
  fn prepare(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<bool> {
    let WriteArguments { path, .. } = parse_io(arguments)?;
    let Some(seen) = context.reads.get(&path) else {
      return Ok(false);
    };
    let current = read_text(context.root, &path, FILE_LIMIT)?;
    let changed = *seen != current;
    if changed {
      context.reads.insert(path, current);
    }
    Ok(changed)
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let WriteArguments { path, content } = parse_io(arguments)?;
    if !context.build {
      return Err(io::Error::other("Read-only Plan mode"));
    }
    let name = path
      .file_name()
      .filter(|name| *name != ".git")
      .ok_or_else(|| io::Error::other("Invalid file name"))?;
    let parent = directory(context.root, path.parent().unwrap_or(Path::new("")))?;
    let parent = descriptor_path(&parent);
    let target = parent.join(name);
    // Write a temporary file beside the target and rename it, so a reader
    // never sees a partial file.
    let mut temporary = tempfile::NamedTempFile::new_in(&parent)?;
    temporary.write_all(content.as_bytes())?;
    if let Some(original) = context.reads.get(&path) {
      if read_text(context.root, &path, FILE_LIMIT)? != *original {
        return Err(io::Error::other("File changed since read"));
      }
      temporary
        .as_file()
        .set_permissions(std::fs::metadata(&target)?.permissions())?;
      temporary.persist(&target)?;
    } else {
      // A file the model never read must not exist yet.
      temporary.persist_noclobber(&target)?;
    }
    let before = context
      .reads
      .insert(path.clone(), content.clone())
      .unwrap_or_default();
    Ok(change_report(&path, &before, &content))
  }
}

/// `Wrote path` followed by the changed lines as `-old` and `+new`.
fn change_report(path: &Path, before: &str, after: &str) -> String {
  let mut report = format!("Wrote {}", path.display());
  let old: Vec<_> = before.lines().collect();
  let new: Vec<_> = after.lines().collect();
  let prefix = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
  let suffix = old[prefix..]
    .iter()
    .rev()
    .zip(new[prefix..].iter().rev())
    .take_while(|(a, b)| a == b)
    .count();
  for line in &old[prefix..old.len() - suffix] {
    report.push_str(&format!("\n-{line}"));
  }
  for line in &new[prefix..new.len() - suffix] {
    report.push_str(&format!("\n+{line}"));
  }
  report
}

struct Delete;

impl Tool for Delete {
  fn name(&self) -> &'static str {
    "delete"
  }
  fn description(&self) -> &'static str {
    "Request deletion of a project file"
  }
  fn parameters(&self) -> Value {
    string_fields(&["path"])
  }
  fn build_only(&self) -> bool {
    true
  }
  fn access(&self, _arguments: &Value) -> Access {
    Access::Delete
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    parse::<PathArguments>(arguments).map(drop)
  }
  /// The user approves the contents read now; `run` refuses to delete the
  /// file if it changes before then.
  fn prepare(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<bool> {
    let PathArguments { path } = parse_io(arguments)?;
    let current = read_text(context.root, &path, FILE_LIMIT)?;
    context.reads.insert(path, current);
    Ok(false)
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let PathArguments { path } = parse_io(arguments)?;
    if !context.build {
      return Err(io::Error::other("Read-only Plan mode"));
    }
    let current = read_text(context.root, &path, FILE_LIMIT)?;
    if context.reads.get(&path) != Some(&current) {
      return Err(io::Error::other("File changed since approval"));
    }
    let parent = directory(
      context.root,
      path
        .parent()
        .ok_or_else(|| io::Error::other("Invalid path"))?,
    )?;
    let name = path
      .file_name()
      .filter(|name| *name != ".git")
      .ok_or_else(|| io::Error::other("Invalid name"))?;
    std::fs::remove_file(descriptor_path(&parent).join(name))?;
    context.reads.remove(&path);
    Ok(format!("Deleted {}", path.display()))
  }
}

struct Shell;

impl Tool for Shell {
  fn name(&self) -> &'static str {
    "shell"
  }
  fn description(&self) -> &'static str {
    "Request a shell command"
  }
  fn parameters(&self) -> Value {
    let mut parameters = string_fields(&["command"]);
    parameters["properties"]["network"] =
      json!({"type":"boolean","description":"Request internet access"});
    parameters["properties"]["unrestricted"] =
      json!({"type":"boolean","description":"Request execution outside the workspace sandbox"});
    parameters
  }
  fn build_only(&self) -> bool {
    true
  }
  fn access(&self, arguments: &Value) -> Access {
    match parse::<ShellArguments>(arguments) {
      Ok(ShellArguments {
        unrestricted: true, ..
      }) => Access::Unrestricted,
      Ok(ShellArguments { network: true, .. }) => Access::Network,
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
    if unrestricted || context.permission == Permission::Full {
      shell::run(context.project, &command, context.canceled)
    } else {
      shell::isolated(
        context.project,
        &command,
        &shell::Sandbox {
          writable: context.permission != Permission::ReadOnly,
          network,
          ro_binds: context.ro_binds,
        },
        context.canceled,
      )
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The declarations as the frontend built them before the move.
  fn former_declarations(build: bool) -> Value {
    let mut tools = Vec::new();
    for (name, fields, description) in [
      ("read", &["path"][..], "Read a project file"),
      ("list", &["path"][..], "List a project directory"),
      (
        "search",
        &["path", "query"][..],
        "Search a file for a literal string",
      ),
      ("write", &["path", "content"][..], "Create or update a file"),
      (
        "delete",
        &["path"][..],
        "Request deletion of a project file",
      ),
      ("shell", &["command"][..], "Request a shell command"),
    ] {
      if !build && matches!(name, "write" | "delete" | "shell") {
        continue;
      }
      let mut props: Map<String, Value> = fields
        .iter()
        .map(|field| (field.to_string(), json!({"type":"string"})))
        .collect();
      if name == "shell" {
        props.insert(
          "network".into(),
          json!({"type":"boolean","description":"Request internet access"}),
        );
        props.insert(
          "unrestricted".into(),
          json!({"type":"boolean","description":"Request execution outside the workspace sandbox"}),
        );
      }
      tools.push(json!({"type":"function","function":{"name":name,"description":description,"parameters":{"type":"object","properties":props,"required":fields}}}));
    }
    json!(tools)
  }

  #[test]
  fn declarations_are_unchanged_for_both_modes() {
    for build in [false, true] {
      assert_eq!(declarations(build), former_declarations(build));
    }
    let names = action_schema(&declarations(false))["properties"]["tool"]["enum"].clone();
    assert_eq!(names, json!(["read", "list", "search"]));
  }

  fn context<'a>(
    root: &'a Path,
    build: bool,
    reads: &'a mut HashMap<PathBuf, String>,
    canceled: &'a AtomicBool,
  ) -> ToolContext<'a> {
    ToolContext {
      root,
      project: root,
      build,
      permission: Permission::Ask,
      reads,
      ro_binds: &[],
      canceled,
    }
  }

  #[test]
  fn arguments_are_checked_against_the_declared_fields() {
    let read = find("read").unwrap();
    assert!(read.validate(&json!({"path": "a"})).is_ok());
    assert!(
      read
        .validate(&json!({"path": "a", "tool": "read"}))
        .is_err()
    );
    assert!(read.validate(&json!({"path": 1})).is_err());
    assert!(find("fly").is_none());
    let shell = find("shell").unwrap();
    assert_eq!(shell.access(&json!({"command": "ls"})), Access::Execute);
    assert_eq!(
      shell.access(&json!({"command": "ls", "network": true})),
      Access::Network
    );
    assert_eq!(
      shell.access(&json!({"command": "ls", "network": true, "unrestricted": true})),
      Access::Unrestricted
    );
  }

  #[test]
  fn deletion_checks_mode_and_approved_contents() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let target = root.join("sample");
    std::fs::write(&target, "original").unwrap();
    let canceled = AtomicBool::new(false);
    let mut reads = HashMap::from([(PathBuf::from("sample"), String::from("original"))]);
    let delete = find("delete").unwrap();
    let arguments = json!({"path": "sample"});
    assert!(
      delete
        .run(&arguments, &mut context(root, false, &mut reads, &canceled))
        .is_err()
    );
    std::fs::write(&target, "updated").unwrap();
    assert!(
      delete
        .run(&arguments, &mut context(root, true, &mut reads, &canceled))
        .is_err()
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "updated");
    let mut approval = context(root, true, &mut reads, &canceled);
    delete.prepare(&arguments, &mut approval).unwrap();
    delete.run(&arguments, &mut approval).unwrap();
    assert!(!target.exists());
  }

  #[test]
  fn plan_cannot_write_and_build_preserves_external_changes() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let canceled = AtomicBool::new(false);
    let mut reads = HashMap::new();
    let write = find("write").unwrap();
    let arguments = json!({"path": "file", "content": "hello"});
    assert!(
      write
        .run(&arguments, &mut context(root, false, &mut reads, &canceled))
        .is_err()
    );
    assert!(!root.join("file").exists());
    let report = write
      .run(&arguments, &mut context(root, true, &mut reads, &canceled))
      .unwrap();
    assert_eq!(report, "Wrote file\n+hello");
    std::fs::write(root.join("file"), "external").unwrap();
    let mut build = context(root, true, &mut reads, &canceled);
    assert!(write.prepare(&arguments, &mut build).unwrap());
    assert_eq!(build.reads[Path::new("file")], "external");
    std::fs::write(root.join("file"), "external again").unwrap();
    assert!(write.run(&arguments, &mut build).is_err());
    assert_eq!(
      std::fs::read_to_string(root.join("file")).unwrap(),
      "external again"
    );
    assert!(directory(root, Path::new("..")).is_err());
    assert!(directory(root, Path::new(".git")).is_err());
  }
}
