//! Local project operations requested by the active model.
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};

#[derive(serde::Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Action {
  Delete {
    path: PathBuf,
  },
  Search {
    path: PathBuf,
    query: String,
  },
  Shell {
    command: String,
    #[serde(default)]
    network: bool,
    #[serde(default)]
    unrestricted: bool,
  },
  List {
    path: PathBuf,
  },
  Read {
    path: PathBuf,
  },
  Write {
    path: PathBuf,
    content: String,
  },
}

pub(super) fn tools(build: bool) -> serde_json::Value {
  use serde_json::{Value, json};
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
    let mut props: serde_json::Map<String, Value> = fields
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

pub(super) fn action_schema(tools: &serde_json::Value) -> serde_json::Value {
  use serde_json::json;
  let names: Vec<_> = tools
    .as_array()
    .into_iter()
    .flatten()
    .map(|t| t["function"]["name"].clone())
    .collect();
  json!({"type":"object","properties":{"tool":{"type":"string","enum":names},"arguments":{"type":"object","properties":{"path":{"type":"string","description":"Relative to the working directory. For a file in the directory use its bare filename."},"content":{"type":"string"},"query":{"type":"string"},"command":{"type":"string"},"network":{"type":"boolean"},"unrestricted":{"type":"boolean"}},"additionalProperties":false}},"required":["tool","arguments"],"additionalProperties":false})
}

fn directory(root: &Path, relative: &Path) -> io::Result<File> {
  let mut dir = File::open(root)?;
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
    dir = OpenOptions::new()
      .read(true)
      .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
      .open(PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd())).join(name))?;
  }
  Ok(dir)
}

impl Action {
  pub(super) fn path_mut(&mut self) -> Option<&mut PathBuf> {
    match self {
      Self::Shell { .. } => None,
      Self::Read { path }
      | Self::Delete { path }
      | Self::List { path }
      | Self::Search { path, .. }
      | Self::Write { path, .. } => Some(path),
    }
  }

  pub(super) fn run(
    self,
    root: &Path,
    build: bool,
    reads: &mut HashMap<PathBuf, String>,
  ) -> io::Result<String> {
    match self {
      Self::Delete { path } => {
        if !build {
          return Err(io::Error::other("Read-only Plan mode"));
        }
        let current = argvus_ferret::workspace::read_text(root, &path, 65536)?;
        if reads.get(&path) != Some(&current) {
          return Err(io::Error::other("File changed since approval"));
        }
        let parent = directory(
          root,
          path
            .parent()
            .ok_or_else(|| io::Error::other("Invalid path"))?,
        )?;
        let name = path
          .file_name()
          .filter(|n| *n != ".git")
          .ok_or_else(|| io::Error::other("Invalid name"))?;
        std::fs::remove_file(
          PathBuf::from(format!("/proc/self/fd/{}", parent.as_raw_fd())).join(name),
        )?;
        reads.remove(&path);
        Ok(format!("Deleted {}", path.display()))
      }
      Self::Shell { .. } => Err(io::Error::other("Shell requires approval")),
      Self::List { path } => {
        let dir = directory(root, &path)?;
        let mut names = std::fs::read_dir(format!("/proc/self/fd/{}", dir.as_raw_fd()))?
          .take(256)
          .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
          .collect::<Result<Vec<_>, _>>()?;
        names.sort();
        Ok(names.join("\n"))
      }
      Self::Search { path, query } => {
        let text = argvus_ferret::workspace::read_text(root, &path, 65536)?;
        Ok(
          text
            .lines()
            .enumerate()
            .filter(|(_, line)| line.contains(&query))
            .take(100)
            .map(|(i, line)| format!("{}: {line}", i + 1))
            .collect::<Vec<_>>()
            .join("\n"),
        )
      }
      Self::Read { path } => {
        let content = argvus_ferret::workspace::read_text(root, &path, 65536)?;
        reads.insert(path, content.clone());
        Ok(content)
      }
      Self::Write { path, content } => {
        if !build {
          return Err(io::Error::other("Read-only Plan mode"));
        }
        let name = path
          .file_name()
          .filter(|s| *s != ".git")
          .ok_or_else(|| io::Error::other("Invalid file name"))?;
        let dir = directory(root, path.parent().unwrap_or(Path::new("")))?;
        let parent = PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd()));
        let target = parent.join(name);
        let mut temp = tempfile::NamedTempFile::new_in(&parent)?;
        temp.write_all(content.as_bytes())?;
        if let Some(original) = reads.get(&path) {
          if argvus_ferret::workspace::read_text(root, &path, 65536)? != *original {
            return Err(io::Error::other("File changed since read"));
          }
          temp
            .as_file()
            .set_permissions(std::fs::metadata(&target)?.permissions())?;
          temp.persist(&target)?;
        } else {
          temp.persist_noclobber(&target)?;
        }
        let before = reads
          .insert(path.clone(), content.clone())
          .unwrap_or_default();
        let mut report = format!("Wrote {}", path.display());
        let old: Vec<_> = before.lines().collect();
        let new: Vec<_> = content.lines().collect();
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
        Ok(report)
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn deletion_checks_mode_and_approved_contents() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let target = root.join("sample");
    std::fs::write(&target, "original").unwrap();
    let mut reads = HashMap::from([(PathBuf::from("sample"), String::from("original"))]);
    let delete = || Action::Delete {
      path: "sample".into(),
    };
    assert!(delete().run(root, false, &mut reads).is_err());
    std::fs::write(&target, "updated").unwrap();
    assert!(delete().run(root, true, &mut reads).is_err());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "updated");
    reads.insert("sample".into(), "updated".into());
    delete().run(root, true, &mut reads).unwrap();
    assert!(!target.exists());
  }

  #[test]
  fn plan_cannot_write_and_build_preserves_external_changes() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let mut reads = HashMap::new();
    let write = || Action::Write {
      path: "file".into(),
      content: "hello".into(),
    };
    assert!(write().run(root, false, &mut reads).is_err());
    assert!(!root.join("file").exists());
    write().run(root, true, &mut reads).unwrap();
    std::fs::write(root.join("file"), "external").unwrap();
    assert!(write().run(root, true, &mut reads).is_err());
    assert_eq!(
      std::fs::read_to_string(root.join("file")).unwrap(),
      "external"
    );
    assert!(directory(root, Path::new("..")).is_err());
  }
}
