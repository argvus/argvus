//! Checkpoints of the project around a Build turn, for `/undo`.
//!
//! Inside a Git repository a checkpoint is a pair of unreferenced commits
//! of the working tree, `refs/ferret/<session>/<turn>/before` and
//! `.../after`, written through a private index: the user's index, branch
//! and stash stay as they were, and ignored files are left out. Elsewhere
//! the project files are copied under the state directory, within
//! [`COPY_FILE_LIMIT`] files and [`COPY_BYTE_LIMIT`] bytes.
//!
//! Undoing restores only the files the turn changed that still hold what
//! the turn left in them; a file changed again since then is reported and
//! kept.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// Checkpoints kept per conversation; older ones are removed.
pub const KEPT: usize = 20;
/// Files a copy checkpoint may hold.
pub const COPY_FILE_LIMIT: usize = 2000;
/// Bytes a copy checkpoint may hold.
pub const COPY_BYTE_LIMIT: u64 = 64 << 20;
/// Directories a copy checkpoint never enters.
const SKIPPED: [&str; 3] = [".git", "target", "node_modules"];
const MANIFEST: &str = "manifest.json";
const CHANGES: &str = "changes";

/// Where a checkpoint keeps its contents.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
struct Manifest {
  /// The repository top level, or the copied directory.
  root: PathBuf,
  git: bool,
}

/// What `/undo` did.
#[derive(Debug, Default, PartialEq)]
pub struct Restored {
  /// Files brought back to their content before the turn, or removed when
  /// the turn created them.
  pub restored: Vec<String>,
  /// Files the turn changed that changed again since; they were kept.
  pub kept: Vec<String>,
}

/// The checkpoints of the conversations, below a state directory.
pub struct Checkpoints {
  directory: PathBuf,
}

impl Checkpoints {
  pub fn new(directory: PathBuf) -> Self {
    Self { directory }
  }

  /// `$XDG_STATE_HOME/argvus/ferret/checkpoints`, or the same below
  /// `~/.local/state`.
  pub fn from_environment() -> Option<Self> {
    let state = std::env::var_os("XDG_STATE_HOME")
      .map(PathBuf::from)
      .filter(|path| path.is_absolute())
      .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))?;
    Some(Self::new(state.join("argvus/ferret/checkpoints")))
  }

  fn turn_directory(&self, session: i64, turn: usize) -> PathBuf {
    self
      .directory
      .join(session.to_string())
      .join(turn.to_string())
  }

  /// Record the project at `root` before turn `turn` of `session`, and
  /// remove the oldest checkpoints beyond [`KEPT`].
  ///
  /// # Errors
  ///
  /// Returns an error when the project cannot be read or is too large to
  /// copy; the turn may still run without a checkpoint.
  pub fn begin(&self, root: &Path, session: i64, turn: usize) -> io::Result<()> {
    let directory = self.turn_directory(session, turn);
    if directory.exists() {
      self.remove(session, turn)?;
    }
    fs::create_dir_all(&directory)?;
    let top = git::top_level(root);
    let saved = match &top {
      Some(top) => git::snapshot(top, &git::reference(session, turn, "before")),
      None => copy::save(root, &directory.join("before")),
    };
    if let Err(error) = saved {
      let _ = fs::remove_dir_all(&directory);
      return Err(error);
    }
    let manifest = Manifest {
      git: top.is_some(),
      root: top.unwrap_or_else(|| root.to_path_buf()),
    };
    fs::write(
      directory.join(MANIFEST),
      serde_json::to_vec(&manifest).map_err(io::Error::other)?,
    )?;
    self.prune(session)
  }

  /// Record what the turn left, so `/undo` can tell later changes apart.
  ///
  /// # Errors
  ///
  /// Returns an error when the project cannot be read.
  pub fn finish(&self, session: i64, turn: usize) -> io::Result<()> {
    let directory = self.turn_directory(session, turn);
    let manifest = read_manifest(&directory)?;
    if manifest.git {
      git::snapshot(&manifest.root, &git::reference(session, turn, "after"))
    } else {
      copy::finish(&manifest.root, &directory)
    }
  }

  /// The turns of `session` that have a checkpoint, newest first.
  pub fn turns(&self, session: i64) -> Vec<usize> {
    let mut turns: Vec<usize> = fs::read_dir(self.directory.join(session.to_string()))
      .into_iter()
      .flatten()
      .flatten()
      .filter(|entry| entry.path().join(MANIFEST).is_file())
      .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
      .collect();
    turns.sort_unstable_by(|left, right| right.cmp(left));
    turns
  }

  /// Bring back the files turn `turn` of `session` changed, then remove its
  /// checkpoint.
  ///
  /// # Errors
  ///
  /// Returns an error when the checkpoint is missing or incomplete, or a
  /// file cannot be restored.
  pub fn undo(&self, session: i64, turn: usize) -> io::Result<Restored> {
    let directory = self.turn_directory(session, turn);
    let manifest = read_manifest(&directory)?;
    let restored = if manifest.git {
      git::restore(
        &manifest.root,
        &git::reference(session, turn, "before"),
        &git::reference(session, turn, "after"),
      )?
    } else {
      copy::restore(&manifest.root, &directory)?
    };
    self.remove(session, turn)?;
    Ok(restored)
  }

  /// Remove one checkpoint.
  fn remove(&self, session: i64, turn: usize) -> io::Result<()> {
    let directory = self.turn_directory(session, turn);
    if let Ok(manifest) = read_manifest(&directory)
      && manifest.git
    {
      for side in ["before", "after"] {
        git::delete_reference(&manifest.root, &git::reference(session, turn, side));
      }
    }
    match fs::remove_dir_all(&directory) {
      Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
      _ => Ok(()),
    }
  }

  fn prune(&self, session: i64) -> io::Result<()> {
    for turn in self.turns(session).into_iter().skip(KEPT) {
      self.remove(session, turn)?;
    }
    Ok(())
  }
}

fn read_manifest(directory: &Path) -> io::Result<Manifest> {
  let text = fs::read(directory.join(MANIFEST))?;
  serde_json::from_slice(&text).map_err(io::Error::other)
}

/// `path` as a relative path without `..`, the form both stores record.
fn relative(path: &str) -> Option<&Path> {
  let path = Path::new(path);
  path
    .components()
    .all(|part| matches!(part, Component::Normal(_)))
    .then_some(path)
}

mod git {
  use super::*;

  /// The name of one side of a checkpoint.
  pub(super) fn reference(session: i64, turn: usize, side: &str) -> String {
    format!("refs/ferret/{session}/{turn}/{side}")
  }

  /// The top level of the repository that contains `root`, if any.
  pub(super) fn top_level(root: &Path) -> Option<PathBuf> {
    let output = run(root, &["rev-parse", "--show-toplevel"], None, None).ok()?;
    let top = String::from_utf8(output).ok()?;
    Some(PathBuf::from(top.trim_end_matches('\n')))
  }

  /// Commit the working tree, ignored files left out, as `reference`.
  pub(super) fn snapshot(top: &Path, reference: &str) -> io::Result<()> {
    let index = PrivateIndex::new(top, true)?;
    run(top, &["add", "--all"], Some(&index.path), None)?;
    let tree = text(run(top, &["write-tree"], Some(&index.path), None)?)?;
    let commit = text(run(
      top,
      &["commit-tree", &tree, "-m", "ARGVUS Ferret checkpoint"],
      None,
      None,
    )?)?;
    run(top, &["update-ref", reference, &commit], None, None)?;
    Ok(())
  }

  /// Restore the files that differ between `before` and `after` and still
  /// hold their content in `after`.
  pub(super) fn restore(top: &Path, before: &str, after: &str) -> io::Result<Restored> {
    let current = "refs/ferret/undo/current";
    snapshot(top, current)?;
    let changed = paths(top, before, after);
    let later = paths(top, after, current);
    delete_reference(top, current);
    let (changed, later) = (changed?, later?);
    let mut result = Restored::default();
    let mut checkout = Vec::new();
    for path in changed {
      let Some(file) = relative(&path) else {
        continue;
      };
      if later.contains(&path) {
        result.kept.push(path);
        continue;
      }
      if exists(top, before, &path) {
        checkout.extend_from_slice(path.as_bytes());
        checkout.push(0);
      } else {
        match fs::remove_file(top.join(file)) {
          Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
          _ => {}
        }
      }
      result.restored.push(path);
    }
    if !checkout.is_empty() {
      let index = PrivateIndex::new(top, false)?;
      run(top, &["read-tree", before], Some(&index.path), None)?;
      run(
        top,
        &["checkout-index", "--force", "-z", "--stdin"],
        Some(&index.path),
        Some(&checkout),
      )?;
    }
    Ok(result)
  }

  pub(super) fn delete_reference(top: &Path, reference: &str) {
    let _ = run(top, &["update-ref", "-d", reference], None, None);
  }

  /// Paths that differ between two commits.
  fn paths(top: &Path, from: &str, to: &str) -> io::Result<BTreeSet<String>> {
    let output = run(
      top,
      &[
        "diff-tree",
        "-r",
        "-z",
        "--no-renames",
        "--name-only",
        from,
        to,
      ],
      None,
      None,
    )?;
    Ok(
      output
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect(),
    )
  }

  fn exists(top: &Path, commit: &str, path: &str) -> bool {
    run(
      top,
      &["cat-file", "-e", &format!("{commit}:{path}")],
      None,
      None,
    )
    .is_ok()
  }

  fn text(output: Vec<u8>) -> io::Result<String> {
    String::from_utf8(output)
      .map(|text| text.trim().to_owned())
      .map_err(io::Error::other)
  }

  /// An index file of Ferret's own in the Git directory, removed on drop.
  struct PrivateIndex {
    path: PathBuf,
  }

  impl PrivateIndex {
    /// A new private index, starting from a copy of the user's index when
    /// `copy` is set so unchanged files need not be hashed again.
    fn new(top: &Path, copy: bool) -> io::Result<Self> {
      let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
      let name = format!("ferret-index-{}-{nanos}", std::process::id());
      let path = PathBuf::from(text(run(
        top,
        &["rev-parse", "--path-format=absolute", "--git-path", &name],
        None,
        None,
      )?)?);
      if copy {
        let user = PathBuf::from(text(run(
          top,
          &["rev-parse", "--path-format=absolute", "--git-path", "index"],
          None,
          None,
        )?)?);
        if user.is_file() {
          fs::copy(&user, &path)?;
        }
      }
      Ok(Self { path })
    }
  }

  impl Drop for PrivateIndex {
    fn drop(&mut self) {
      let _ = fs::remove_file(&self.path);
    }
  }

  /// Run Git in `top` and return its output. Checkpoint commits carry a
  /// fixed identity, so a repository without one configured still works.
  fn run(
    top: &Path,
    arguments: &[&str],
    index: Option<&Path>,
    input: Option<&[u8]>,
  ) -> io::Result<Vec<u8>> {
    let mut command = Command::new("git");
    command
      .arg("-C")
      .arg(top)
      .args(arguments)
      .env("GIT_AUTHOR_NAME", "ARGVUS Ferret")
      .env("GIT_AUTHOR_EMAIL", "ferret@localhost")
      .env("GIT_COMMITTER_NAME", "ARGVUS Ferret")
      .env("GIT_COMMITTER_EMAIL", "ferret@localhost")
      .env("GIT_TERMINAL_PROMPT", "0")
      .stdin(if input.is_some() {
        Stdio::piped()
      } else {
        Stdio::null()
      })
      .stdout(Stdio::piped())
      .stderr(Stdio::piped());
    if let Some(index) = index {
      command.env("GIT_INDEX_FILE", index);
    }
    let mut child = command.spawn()?;
    if let (Some(input), Some(mut stdin)) = (input, child.stdin.take()) {
      stdin.write_all(input)?;
    }
    let output = child.wait_with_output()?;
    if output.status.success() {
      Ok(output.stdout)
    } else {
      Err(io::Error::other(format!(
        "git {}: {}",
        arguments.first().copied().unwrap_or_default(),
        String::from_utf8_lossy(&output.stderr).trim()
      )))
    }
  }
}

mod copy {
  use super::*;

  /// Copy the project files below `root` into `target`.
  pub(super) fn save(root: &Path, target: &Path) -> io::Result<()> {
    for file in files(root)? {
      copy_file(&root.join(&file), &target.join(&file))?;
    }
    fs::create_dir_all(target)
  }

  /// Record the files that differ from the copy made before the turn, and
  /// their content now.
  pub(super) fn finish(root: &Path, directory: &Path) -> io::Result<()> {
    let before = directory.join("before");
    let after = directory.join("after");
    let mut all: BTreeSet<PathBuf> = files(root)?.into_iter().collect();
    all.extend(files(&before)?);
    let mut changes = Vec::new();
    for file in all {
      let now = fs::read(root.join(&file)).ok();
      if now != fs::read(before.join(&file)).ok() {
        if now.is_some() {
          copy_file(&root.join(&file), &after.join(&file))?;
        }
        changes.extend_from_slice(file.to_string_lossy().as_bytes());
        changes.push(0);
      }
    }
    fs::write(directory.join(CHANGES), changes)
  }

  pub(super) fn restore(root: &Path, directory: &Path) -> io::Result<Restored> {
    let changes = fs::read(directory.join(CHANGES))
      .map_err(|_| io::Error::other("The checkpoint was not completed"))?;
    let mut result = Restored::default();
    for path in changes
      .split(|byte| *byte == 0)
      .filter(|path| !path.is_empty())
    {
      let path = String::from_utf8_lossy(path).into_owned();
      let Some(file) = relative(&path) else {
        continue;
      };
      let now = fs::read(root.join(file)).ok();
      if now != fs::read(directory.join("after").join(file)).ok() {
        result.kept.push(path);
        continue;
      }
      let before = directory.join("before").join(file);
      if before.is_file() {
        copy_file(&before, &root.join(file))?;
      } else {
        fs::remove_file(root.join(file))?;
      }
      result.restored.push(path);
    }
    Ok(result)
  }

  /// Regular files below `root`, relative to it, without following
  /// symbolic links or entering [`SKIPPED`] directories.
  fn files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut bytes = 0;
    let mut pending = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
      let entries = match fs::read_dir(root.join(&relative)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
        Err(error) => return Err(error),
      };
      for entry in entries {
        let entry = entry?;
        let kind = entry.file_type()?;
        let path = relative.join(entry.file_name());
        if kind.is_dir() {
          if !SKIPPED.iter().any(|skipped| entry.file_name() == *skipped) {
            pending.push(path);
          }
        } else if kind.is_file() {
          bytes += entry.metadata()?.len();
          found.push(path);
          if found.len() > COPY_FILE_LIMIT || bytes > COPY_BYTE_LIMIT {
            return Err(io::Error::other(format!(
              "The project exceeds {COPY_FILE_LIMIT} files or {} MiB outside Git",
              COPY_BYTE_LIMIT >> 20
            )));
          }
        }
      }
    }
    Ok(found)
  }

  fn copy_file(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(parent) = to.parent() {
      fs::create_dir_all(parent)?;
    }
    fs::copy(from, to).map(drop)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
  }

  fn read(root: &Path, path: &str) -> Option<String> {
    fs::read_to_string(root.join(path)).ok()
  }

  /// A turn that edits `a`, deletes `b` and creates `c`, then a later
  /// change of `a` by someone else when `edit_again` is set.
  fn undo_a_turn(root: &Path, edit_again: bool) -> Restored {
    let state = tempfile::tempdir().unwrap();
    let checkpoints = Checkpoints::new(state.path().to_path_buf());
    checkpoints.begin(root, 7, 2).unwrap();
    write(root, "a.txt", "turn");
    fs::remove_file(root.join("dir/b.txt")).unwrap();
    write(root, "c.txt", "new");
    checkpoints.finish(7, 2).unwrap();
    assert_eq!(checkpoints.turns(7), [2]);
    if edit_again {
      write(root, "a.txt", "user");
    }
    let restored = checkpoints.undo(7, 2).unwrap();
    assert!(checkpoints.turns(7).is_empty());
    restored
  }

  fn project() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    write(root.path(), "a.txt", "original");
    write(root.path(), "dir/b.txt", "kept");
    root
  }

  fn git(root: &Path, arguments: &[&str]) {
    let status = Command::new("git")
      .arg("-C")
      .arg(root)
      .args(arguments)
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .status()
      .unwrap();
    assert!(status.success(), "git {arguments:?}");
  }

  #[test]
  fn undo_restores_a_copied_project() {
    let root = project();
    let restored = undo_a_turn(root.path(), false);
    assert_eq!(read(root.path(), "a.txt").as_deref(), Some("original"));
    assert_eq!(read(root.path(), "dir/b.txt").as_deref(), Some("kept"));
    assert_eq!(read(root.path(), "c.txt"), None);
    assert_eq!(restored.restored.len(), 3);
  }

  #[test]
  fn undo_keeps_files_changed_after_the_turn() {
    let root = project();
    let restored = undo_a_turn(root.path(), true);
    assert_eq!(read(root.path(), "a.txt").as_deref(), Some("user"));
    assert_eq!(restored.kept, ["a.txt"]);
    assert_eq!(read(root.path(), "c.txt"), None);
  }

  #[test]
  fn undo_restores_a_git_working_tree_and_leaves_the_index_alone() {
    let root = project();
    git(root.path(), &["init", "-q"]);
    write(root.path(), ".gitignore", "build/\n");
    write(root.path(), "build/out", "ignored");
    git(root.path(), &["add", "a.txt"]);
    let restored = undo_a_turn(root.path(), true);
    assert_eq!(read(root.path(), "a.txt").as_deref(), Some("user"));
    assert_eq!(read(root.path(), "dir/b.txt").as_deref(), Some("kept"));
    assert_eq!(read(root.path(), "c.txt"), None);
    assert_eq!(read(root.path(), "build/out").as_deref(), Some("ignored"));
    assert_eq!(restored.kept, ["a.txt"]);
    let staged = Command::new("git")
      .arg("-C")
      .arg(root.path())
      .args(["diff", "--cached", "--name-only"])
      .output()
      .unwrap();
    assert_eq!(String::from_utf8_lossy(&staged.stdout), "a.txt\n");
    let references = Command::new("git")
      .arg("-C")
      .arg(root.path())
      .args(["for-each-ref", "refs/ferret"])
      .output()
      .unwrap();
    assert!(references.stdout.is_empty());
  }

  #[test]
  fn only_the_latest_checkpoints_are_kept() {
    let root = project();
    let state = tempfile::tempdir().unwrap();
    let checkpoints = Checkpoints::new(state.path().to_path_buf());
    for turn in 0..KEPT + 2 {
      checkpoints.begin(root.path(), 1, turn).unwrap();
    }
    let turns = checkpoints.turns(1);
    assert_eq!(turns.len(), KEPT);
    assert_eq!(turns[0], KEPT + 1);
  }
}
