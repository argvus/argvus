//! Finding project files and text.

use std::fs::{File, OpenOptions};
use std::io::{self, Read as _};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use globset::GlobBuilder;
use ignore::overrides::OverrideBuilder;
use ignore::{DirEntry, WalkBuilder};
use regex::RegexBuilder;
use serde::Deserialize;
use serde_json::Value;

use super::{
  FILE_LIMIT, SKIPPED_DIRECTORIES, Tool, ToolContext, cut, descriptor_path, directory, flag,
  integer, lenient, object, parse, parse_io, text,
};
use crate::agent::policy::Access;

/// Matching lines one grep returns.
const GREP_LIMIT: usize = 200;
/// Paths one glob returns.
const GLOB_LIMIT: usize = 500;
/// Entries one listing returns.
const LIST_LIMIT: usize = 300;
/// Deepest listing the model may ask for.
const LIST_DEPTH: usize = 3;
/// Characters kept of one matching line.
const LINE_LIMIT: usize = 240;
/// Bytes checked for a NUL to tell binary files apart.
const BINARY_PROBE: usize = 8192;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GrepArguments {
  pattern: String,
  #[serde(default)]
  path: Option<PathBuf>,
  #[serde(default)]
  glob: Option<String>,
  #[serde(default, deserialize_with = "lenient")]
  case_insensitive: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GlobArguments {
  pattern: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListArguments {
  path: PathBuf,
  #[serde(default, deserialize_with = "lenient")]
  depth: Option<usize>,
}

/// A walk of the project below `root` that respects `.gitignore` and
/// `.ignore` files, includes hidden files, never follows symbolic links
/// and never enters `.git`, `target` or `node_modules`.
fn project_walk(root: &Path) -> WalkBuilder {
  let mut walk = WalkBuilder::new(root);
  walk
    .hidden(false)
    .follow_links(false)
    .require_git(false)
    .sort_by_file_name(|left, right| left.cmp(right))
    .filter_entry(|entry| {
      let skipped = entry
        .file_name()
        .to_str()
        .is_some_and(|name| SKIPPED_DIRECTORIES.contains(&name));
      !(skipped && entry.file_type().is_some_and(|kind| kind.is_dir()))
    });
  walk
}

/// The directory or file `path` names below `root`, checked so that no
/// component is a symbolic link.
fn search_root(root: &Path, path: &Path) -> io::Result<PathBuf> {
  if directory(root, path).is_ok() {
    return Ok(root.join(path));
  }
  let parent = directory(root, path.parent().unwrap_or(Path::new("")))?;
  let name = path
    .file_name()
    .ok_or_else(|| io::Error::other("Invalid project path"))?;
  // Opening without following links proves the file is not one.
  OpenOptions::new()
    .read(true)
    .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
    .open(descriptor_path(&parent).join(name))?;
  Ok(root.join(path))
}

/// `path` relative to `root`, as the model names it.
fn relative<'a>(path: &'a Path, root: &Path) -> &'a Path {
  path.strip_prefix(root).unwrap_or(path)
}

/// The text of a regular file, or `None` for a binary, oversized or
/// non-UTF-8 file. The file is opened without following links.
fn text_file(path: &Path) -> Option<String> {
  let file = OpenOptions::new()
    .read(true)
    .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
    .open(path)
    .ok()?;
  if !file.metadata().ok()?.is_file() {
    return None;
  }
  let mut bytes = Vec::new();
  File::take(file, FILE_LIMIT + 1)
    .read_to_end(&mut bytes)
    .ok()?;
  if bytes.len() as u64 > FILE_LIMIT || bytes[..bytes.len().min(BINARY_PROBE)].contains(&0) {
    return None;
  }
  String::from_utf8(bytes).ok()
}

fn is_file(entry: &DirEntry) -> bool {
  entry.file_type().is_some_and(|kind| kind.is_file())
}

pub struct Grep;

impl Tool for Grep {
  fn name(&self) -> &'static str {
    "grep"
  }
  fn description(&self) -> &'static str {
    "Search project files for a regular expression. Returns path:line: text. Skips ignored and binary files."
  }
  fn parameters(&self) -> Value {
    object(
      &[("pattern", text("Regular expression"))],
      &[
        (
          "path",
          text("Directory or file to search, the project by default"),
        ),
        ("glob", text("Only files matching this glob, such as *.rs")),
        ("case_insensitive", flag("Ignore case")),
      ],
    )
  }
  fn build_only(&self) -> bool {
    false
  }
  fn access(&self, _arguments: &Value) -> Access {
    Access::Read
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    let GrepArguments { pattern, glob, .. } = parse(arguments)?;
    RegexBuilder::new(&pattern)
      .build()
      .map_err(|error| format!("invalid pattern: {error}"))?;
    if let Some(glob) = glob {
      GlobBuilder::new(&glob)
        .build()
        .map_err(|error| format!("invalid glob: {error}"))?;
    }
    Ok(())
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let GrepArguments {
      pattern,
      path,
      glob,
      case_insensitive,
    } = parse_io(arguments)?;
    let regex = RegexBuilder::new(&pattern)
      .case_insensitive(case_insensitive.unwrap_or(false))
      .build()
      .map_err(io::Error::other)?;
    let start = search_root(context.root, path.as_deref().unwrap_or(Path::new(".")))?;
    let mut walk = project_walk(&start);
    if let Some(glob) = glob {
      let mut only = OverrideBuilder::new(&start);
      only.add(&glob).map_err(io::Error::other)?;
      walk.overrides(only.build().map_err(io::Error::other)?);
    }
    let mut found = Vec::new();
    let mut more = false;
    'files: for entry in walk.build().filter_map(Result::ok).filter(is_file) {
      let Some(content) = text_file(entry.path()) else {
        continue;
      };
      let name = relative(entry.path(), context.root).display().to_string();
      for (index, line) in content.lines().enumerate() {
        if !regex.is_match(line) {
          continue;
        }
        if found.len() == GREP_LIMIT {
          more = true;
          break 'files;
        }
        let shown = cut(line.trim_end(), LINE_LIMIT);
        let ellipsis = if shown.len() < line.trim_end().len() {
          "…"
        } else {
          ""
        };
        found.push(format!("{name}:{}: {shown}{ellipsis}", index + 1));
      }
    }
    if found.is_empty() {
      return Ok("No matches".into());
    }
    if more {
      found.push(format!(
        "[truncated: more than {GREP_LIMIT} matches; narrow the pattern, path or glob]"
      ));
    }
    Ok(found.join("\n"))
  }
}

pub struct Glob;

impl Tool for Glob {
  fn name(&self) -> &'static str {
    "glob"
  }
  fn description(&self) -> &'static str {
    "Find project files by path pattern, such as src/**/*.rs. Skips ignored files."
  }
  fn parameters(&self) -> Value {
    object(&[("pattern", text("Glob relative to the project"))], &[])
  }
  fn build_only(&self) -> bool {
    false
  }
  fn access(&self, _arguments: &Value) -> Access {
    Access::Read
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    let GlobArguments { pattern } = parse(arguments)?;
    GlobBuilder::new(&pattern)
      .literal_separator(true)
      .build()
      .map(drop)
      .map_err(|error| format!("invalid glob: {error}"))
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let GlobArguments { pattern } = parse_io(arguments)?;
    let matcher = GlobBuilder::new(pattern.trim_start_matches("./"))
      .literal_separator(true)
      .build()
      .map_err(io::Error::other)?
      .compile_matcher();
    let mut found = Vec::new();
    let mut more = false;
    for entry in project_walk(context.root)
      .build()
      .filter_map(Result::ok)
      .filter(is_file)
    {
      let path = relative(entry.path(), context.root);
      if !matcher.is_match(path) {
        continue;
      }
      if found.len() == GLOB_LIMIT {
        more = true;
        break;
      }
      found.push(path.display().to_string());
    }
    if found.is_empty() {
      return Ok("No files match".into());
    }
    if more {
      found.push(format!("[truncated: more than {GLOB_LIMIT} files]"));
    }
    Ok(found.join("\n"))
  }
}

pub struct List;

impl Tool for List {
  fn name(&self) -> &'static str {
    "list"
  }
  fn description(&self) -> &'static str {
    "List a project directory as a tree. Directories end with /."
  }
  fn parameters(&self) -> Value {
    object(
      &[("path", text(""))],
      &[("depth", integer("Levels to show, 1 to 3, 2 by default"))],
    )
  }
  fn build_only(&self) -> bool {
    false
  }
  fn access(&self, _arguments: &Value) -> Access {
    Access::Read
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    let ListArguments { depth, .. } = parse(arguments)?;
    match depth {
      Some(depth) if !(1..=LIST_DEPTH).contains(&depth) => {
        Err(format!("depth must be between 1 and {LIST_DEPTH}"))
      }
      _ => Ok(()),
    }
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let ListArguments { path, depth } = parse_io(arguments)?;
    let start = directory(context.root, &path)?;
    let mut lines = Vec::new();
    let more = tree(
      &descriptor_path(&start),
      depth.unwrap_or(2).clamp(1, LIST_DEPTH),
      0,
      &mut lines,
    )?;
    if lines.is_empty() {
      return Ok("[empty directory]".into());
    }
    if more {
      lines.push(format!("[truncated: more than {LIST_LIMIT} entries]"));
    }
    Ok(lines.join("\n"))
  }
}

/// Append the entries of `directory` to `lines`, indented by `level`, and
/// descend `depth` levels. Symbolic links are listed with `@` and never
/// followed. Returns whether entries were left out.
fn tree(directory: &Path, depth: usize, level: usize, lines: &mut Vec<String>) -> io::Result<bool> {
  let mut entries = std::fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
  entries.sort_by_key(std::fs::DirEntry::file_name);
  for entry in entries {
    let name = entry.file_name().to_string_lossy().into_owned();
    if SKIPPED_DIRECTORIES.contains(&name.as_str()) {
      continue;
    }
    if lines.len() == LIST_LIMIT {
      return Ok(true);
    }
    let kind = entry.file_type()?;
    let indent = "  ".repeat(level);
    if kind.is_dir() {
      lines.push(format!("{indent}{name}/"));
      if level + 1 < depth {
        let child = OpenOptions::new()
          .read(true)
          .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
          .open(entry.path())?;
        if tree(&descriptor_path(&child), depth, level + 1, lines)? {
          return Ok(true);
        }
      }
    } else if kind.is_symlink() {
      lines.push(format!("{indent}{name}@"));
    } else {
      lines.push(format!("{indent}{name}"));
    }
  }
  Ok(false)
}
