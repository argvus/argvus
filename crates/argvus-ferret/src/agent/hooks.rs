//! Commands a project runs around tool calls, read from
//! `.agents/hooks.json` in a project with `AGENTS.md`:
//!
//! ```json
//! { "post_edit": ["cargo fmt -- {path}"], "pre_shell": ["./check-command {command}"] }
//! ```
//!
//! `post_edit` commands run after `edit`, `write` or `delete` changes a
//! project file; `{path}` is the file. `pre_shell` commands run before a
//! `shell` call, and a failing one blocks it; `{command}` is the command.
//! Values are quoted for the shell. Hooks run as `shell` calls do: in the
//! sandbox, under the same permission and approvals.

use std::io;
use std::path::Path;

use serde::Deserialize;

/// The hooks file, below `.agents`.
pub const FILE: &str = "hooks.json";
/// Largest hooks file read.
const FILE_LIMIT: u64 = 16 * 1024;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hooks {
  #[serde(default)]
  pub post_edit: Vec<String>,
  #[serde(default)]
  pub pre_shell: Vec<String>,
}

impl Hooks {
  /// The hooks of the project at `root`; none when it has no hooks file.
  ///
  /// # Errors
  ///
  /// Returns why the file cannot be read or parsed.
  pub fn load(root: &Path) -> Result<Self, String> {
    match crate::workspace::agents_file(root, Path::new(FILE), FILE_LIMIT) {
      Ok(text) => serde_json::from_str(&text).map_err(|error| format!("{FILE}: {error}")),
      Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
      Err(error) => Err(format!("{FILE}: {error}")),
    }
  }

  pub fn is_empty(&self) -> bool {
    self.post_edit.is_empty() && self.pre_shell.is_empty()
  }
}

/// `template` with every `placeholder` replaced by `value` quoted for a
/// POSIX shell.
pub fn expand(template: &str, placeholder: &str, value: &str) -> String {
  template.replace(placeholder, &quote(value))
}

fn quote(value: &str) -> String {
  format!("'{}'", value.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn values_are_quoted_for_the_shell() {
    assert_eq!(
      expand("cargo fmt -- {path}", "{path}", "src/it's.rs"),
      r"cargo fmt -- 'src/it'\''s.rs'"
    );
    assert_eq!(expand("true", "{path}", "a"), "true");
  }

  #[test]
  fn hooks_are_read_only_in_projects_with_guidance() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join(".agents")).unwrap();
    std::fs::write(
      root.path().join(".agents/hooks.json"),
      r#"{"post_edit": ["cargo fmt"]}"#,
    )
    .unwrap();
    assert_eq!(Hooks::load(root.path()), Ok(Hooks::default()));
    std::fs::write(root.path().join("AGENTS.md"), "Guidance").unwrap();
    let hooks = Hooks::load(root.path()).unwrap();
    assert_eq!(hooks.post_edit, ["cargo fmt"]);
    assert!(hooks.pre_shell.is_empty());
    std::fs::write(
      root.path().join(".agents/hooks.json"),
      r#"{"post_edits": []}"#,
    )
    .unwrap();
    assert!(Hooks::load(root.path()).is_err());
  }
}
