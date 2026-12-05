//! Reading and changing project files.

use std::fs::File;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;
use similar::TextDiff;

use super::{
  FILE_LIMIT, OUTPUT_LIMIT, Prepared, Tool, ToolContext, clean, create_directories, cut,
  descriptor_path, directory, flag, integer, lenient, object, parse, parse_io, text,
};
use crate::agent::policy::Access;
use crate::workspace::read_text;

/// Lines one read returns when the model gives no limit.
const READ_LINES: usize = 400;
/// Lines of unchanged context around each change of a diff.
const DIFF_CONTEXT: usize = 3;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PathArguments {
  path: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadArguments {
  path: PathBuf,
  #[serde(default, deserialize_with = "lenient")]
  offset: Option<usize>,
  #[serde(default, deserialize_with = "lenient")]
  limit: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EditArguments {
  path: PathBuf,
  old_string: String,
  new_string: String,
  #[serde(default, deserialize_with = "lenient")]
  replace_all: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WriteArguments {
  path: PathBuf,
  content: String,
}

fn read_only_plan(context: &ToolContext<'_>) -> io::Result<()> {
  if context.build {
    Ok(())
  } else {
    Err(io::Error::other("Read-only Plan mode"))
  }
}

pub struct Read;

impl Tool for Read {
  fn name(&self) -> &'static str {
    "read"
  }
  fn description(&self) -> &'static str {
    "Read a text file as numbered lines. Long files are paged: pass offset and limit to read more."
  }
  fn parameters(&self) -> Value {
    object(
      &[("path", text(""))],
      &[
        ("offset", integer("First line to read, from 1")),
        ("limit", integer("Number of lines, 400 by default")),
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
    parse::<ReadArguments>(arguments).map(drop)
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    let ReadArguments {
      path,
      offset,
      limit,
    } = parse_io(arguments)?;
    let content = read_text(context.root, &path, FILE_LIMIT)?;
    let page = numbered_page(&content, offset.unwrap_or(1), limit.unwrap_or(READ_LINES))?;
    context.reads.insert(clean(&path), content);
    Ok(page)
  }
}

/// Lines `offset..offset + limit` of `content` (counted from 1) as
/// `  12│ text`, followed by `[lines 1-400 of 1260]`. A page stops early
/// rather than exceed the output limit.
fn numbered_page(content: &str, offset: usize, limit: usize) -> io::Result<String> {
  let lines: Vec<&str> = content.lines().collect();
  let total = lines.len();
  if total == 0 {
    return Ok("[empty file]".into());
  }
  let first = offset.max(1);
  if first > total {
    return Err(io::Error::other(format!(
      "offset {first} is past the end of the file ({total} lines)"
    )));
  }
  let width = total.to_string().len().max(4);
  let budget = OUTPUT_LIMIT - 64;
  let mut page = String::new();
  let mut last = first - 1;
  for (index, line) in lines.iter().enumerate().skip(first - 1).take(limit.max(1)) {
    let row = format!("{:>width$}│ {line}\n", index + 1);
    if page.len() + row.len() > budget {
      if page.is_empty() {
        // A single line longer than the page is cut rather than skipped.
        page.push_str(cut(&row, budget));
        page.push_str("…\n");
        last = index + 1;
      }
      break;
    }
    page.push_str(&row);
    last = index + 1;
  }
  page.push_str(&format!("[lines {first}-{last} of {total}]"));
  Ok(page)
}

/// A unified diff of `before` and `after` for `path`, with three lines of
/// context around each change.
pub fn unified_diff(path: &Path, before: &str, after: &str) -> String {
  let name = path.display();
  TextDiff::from_lines(before, after)
    .unified_diff()
    .context_radius(DIFF_CONTEXT)
    .header(&format!("a/{name}"), &format!("b/{name}"))
    .to_string()
}

pub struct Edit;

impl Edit {
  /// The current contents and the edited contents. The model must have
  /// read the file, the file must not have changed since then, and
  /// `old_string` must appear exactly once unless `replace_all` is set.
  fn apply(arguments: &EditArguments, context: &ToolContext<'_>) -> io::Result<(String, String)> {
    let key = clean(&arguments.path);
    let Some(seen) = context.reads.get(&key) else {
      return Err(io::Error::other(
        "Read the file with the read tool before editing it",
      ));
    };
    let current = read_text(context.root, &arguments.path, FILE_LIMIT)?;
    if current != *seen {
      return Err(io::Error::other(
        "The file changed since it was read; read it again",
      ));
    }
    let EditArguments {
      old_string,
      new_string,
      replace_all,
      ..
    } = arguments;
    if old_string.is_empty() {
      return Err(io::Error::other("old_string is empty"));
    }
    if old_string == new_string {
      return Err(io::Error::other("old_string and new_string are equal"));
    }
    let count = current.matches(old_string.as_str()).count();
    let edited = match count {
      0 => {
        return Err(io::Error::other(
          "old_string was not found; copy it exactly from the file, without line numbers",
        ));
      }
      1 => current.replacen(old_string.as_str(), new_string, 1),
      _ if replace_all.unwrap_or(false) => current.replace(old_string.as_str(), new_string),
      _ => {
        return Err(io::Error::other(format!(
          "old_string appears {count} times; include more surrounding lines or set replace_all"
        )));
      }
    };
    Ok((current, edited))
  }
}

impl Tool for Edit {
  fn name(&self) -> &'static str {
    "edit"
  }
  fn description(&self) -> &'static str {
    "Replace exact text in a file you have read. old_string must match once, including indentation, unless replace_all is true."
  }
  fn parameters(&self) -> Value {
    object(
      &[
        ("path", text("")),
        ("old_string", text("Exact text to replace")),
        ("new_string", text("Replacement text")),
      ],
      &[("replace_all", flag("Replace every occurrence"))],
    )
  }
  fn build_only(&self) -> bool {
    true
  }
  fn access(&self, _arguments: &Value) -> Access {
    Access::Write
  }
  fn validate(&self, arguments: &Value) -> Result<(), String> {
    parse::<EditArguments>(arguments).map(drop)
  }
  /// Check the edit before the user is asked, and show it as a diff.
  fn prepare(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<Prepared> {
    let arguments: EditArguments = parse_io(arguments)?;
    let (current, edited) = Self::apply(&arguments, context)?;
    Ok(Prepared {
      changed: false,
      preview: Some(unified_diff(&arguments.path, &current, &edited)),
    })
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    read_only_plan(context)?;
    let arguments: EditArguments = parse_io(arguments)?;
    let (current, edited) = Self::apply(&arguments, context)?;
    replace_file(context.root, &arguments.path, &edited)?;
    context.reads.insert(clean(&arguments.path), edited.clone());
    Ok(format!(
      "Edited {}\n{}",
      arguments.path.display(),
      unified_diff(&arguments.path, &current, &edited)
    ))
  }
}

/// Write `content` to an existing `path` through a temporary file renamed
/// over it, keeping its permissions, so a reader never sees a partial file.
fn replace_file(root: &Path, path: &Path, content: &str) -> io::Result<()> {
  let (parent, name) = parent_and_name(root, path, false)?;
  let parent = descriptor_path(&parent);
  let target = parent.join(name);
  let mut temporary = tempfile::NamedTempFile::new_in(&parent)?;
  temporary.write_all(content.as_bytes())?;
  temporary
    .as_file()
    .set_permissions(std::fs::metadata(&target)?.permissions())?;
  temporary.persist(&target)?;
  Ok(())
}

/// The open parent directory of `path` and the file name, refusing
/// `.git`. The directory must stay open while its descriptor path is used.
fn parent_and_name(root: &Path, path: &Path, create: bool) -> io::Result<(File, PathBuf)> {
  let name = path
    .file_name()
    .filter(|name| *name != ".git")
    .ok_or_else(|| io::Error::other("Invalid file name"))?;
  let parent = path.parent().unwrap_or(Path::new(""));
  let parent = if create {
    create_directories(root, parent)?
  } else {
    directory(root, parent)?
  };
  Ok((parent, PathBuf::from(name)))
}

pub struct WriteFile;

impl Tool for WriteFile {
  fn name(&self) -> &'static str {
    "write"
  }
  fn description(&self) -> &'static str {
    "Create a new file, creating its directories. To replace a whole existing file, read it first. Prefer edit for changes."
  }
  fn parameters(&self) -> Value {
    object(&[("path", text("")), ("content", text(""))], &[])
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
  fn prepare(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<Prepared> {
    let WriteArguments { path, content } = parse_io(arguments)?;
    let key = clean(&path);
    let Some(seen) = context.reads.get(&key) else {
      return Ok(Prepared::default());
    };
    let current = read_text(context.root, &path, FILE_LIMIT)?;
    let changed = *seen != current;
    let preview = Some(unified_diff(&path, &current, &content));
    if changed {
      context.reads.insert(key, current);
    }
    Ok(Prepared { changed, preview })
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    read_only_plan(context)?;
    let WriteArguments { path, content } = parse_io(arguments)?;
    let key = clean(&path);
    if let Some(original) = context.reads.get(&key) {
      let current = read_text(context.root, &path, FILE_LIMIT)?;
      if current != *original {
        return Err(io::Error::other("File changed since read"));
      }
      replace_file(context.root, &path, &content)?;
      let report = format!(
        "Wrote {}\n{}",
        path.display(),
        unified_diff(&path, &current, &content)
      );
      context.reads.insert(key, content);
      return Ok(report);
    }
    // A file the model never read must not exist yet.
    let (parent, name) = parent_and_name(context.root, &path, true)?;
    let parent = descriptor_path(&parent);
    let mut temporary = tempfile::NamedTempFile::new_in(&parent)?;
    temporary.write_all(content.as_bytes())?;
    temporary
      .persist_noclobber(parent.join(name))
      .map_err(|error| match error.error.kind() {
        io::ErrorKind::AlreadyExists => {
          io::Error::other("The file exists: read it, then use edit, or write to replace it whole")
        }
        _ => error.error,
      })?;
    let lines = content.lines().count();
    context.reads.insert(key, content);
    Ok(format!("Created {} ({lines} lines)", path.display()))
  }
}

pub struct Delete;

impl Tool for Delete {
  fn name(&self) -> &'static str {
    "delete"
  }
  fn description(&self) -> &'static str {
    "Delete a project file"
  }
  fn parameters(&self) -> Value {
    object(&[("path", text(""))], &[])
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
  fn prepare(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<Prepared> {
    let PathArguments { path } = parse_io(arguments)?;
    let current = read_text(context.root, &path, FILE_LIMIT)?;
    context.reads.insert(clean(&path), current);
    Ok(Prepared::default())
  }
  fn run(&self, arguments: &Value, context: &mut ToolContext<'_>) -> io::Result<String> {
    read_only_plan(context)?;
    let PathArguments { path } = parse_io(arguments)?;
    let key = clean(&path);
    let current = read_text(context.root, &path, FILE_LIMIT)?;
    if context.reads.get(&key) != Some(&current) {
      return Err(io::Error::other("File changed since approval"));
    }
    let (parent, name) = parent_and_name(context.root, &path, false)?;
    std::fs::remove_file(descriptor_path(&parent).join(name))?;
    context.reads.remove(&key);
    Ok(format!("Deleted {}", path.display()))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn pages_number_lines_and_report_the_range() {
    let content: String = (1..=12).map(|line| format!("line {line}\n")).collect();
    let page = numbered_page(&content, 10, 400).unwrap();
    assert_eq!(
      page,
      "  10│ line 10\n  11│ line 11\n  12│ line 12\n[lines 10-12 of 12]"
    );
    assert!(
      numbered_page(&content, 1, 2)
        .unwrap()
        .ends_with("   2│ line 2\n[lines 1-2 of 12]")
    );
    assert!(numbered_page(&content, 13, 1).is_err());
    assert_eq!(numbered_page("", 1, 1).unwrap(), "[empty file]");
    // A page stops before the output limit and says where.
    let long: String = (0..2000).map(|_| format!("{}\n", "x".repeat(40))).collect();
    let page = numbered_page(&long, 1, 2000).unwrap();
    assert!(page.len() <= OUTPUT_LIMIT, "{}", page.len());
    assert!(page.ends_with(" of 2000]"));
    assert!(!page.ends_with("[lines 1-2000 of 2000]"));
  }

  #[test]
  fn diffs_are_unified_with_three_lines_of_context() {
    let before: String = (1..=10).map(|line| format!("{line}\n")).collect();
    let after = before.replace("5\n", "five\n");
    assert_eq!(
      unified_diff(Path::new("n.txt"), &before, &after),
      "--- a/n.txt\n+++ b/n.txt\n@@ -2,7 +2,7 @@\n 2\n 3\n 4\n-5\n+five\n 6\n 7\n 8\n"
    );
  }
}
