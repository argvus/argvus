//! Reading and replacing files without losing what they already hold.
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Reads a file that is about to be edited. Only a missing file is empty: any
/// other failure is an error, so the caller never writes over content that it
/// could not see.
pub fn read_or_empty(path: &Path) -> io::Result<String> {
  match fs::read_to_string(path) {
    Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
    result => result,
  }
}

/// Replaces `path` in one step: a crash leaves the old or the new content,
/// never a truncated file. Keeps the permissions of an existing file, creates
/// the missing directories and writes through a symbolic link.
pub fn write_atomic(path: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent)?;
  }
  let target = match fs::canonicalize(path) {
    Ok(target) => target,
    Err(error) if error.kind() == ErrorKind::NotFound => {
      if fs::symlink_metadata(path).is_ok() {
        // A link to a missing file: there is no content to protect.
        return fs::write(path, contents);
      }
      path.to_path_buf()
    }
    Err(error) => return Err(error),
  };
  let permissions = match fs::metadata(&target) {
    Ok(metadata) => Some(metadata.permissions()),
    Err(error) if error.kind() == ErrorKind::NotFound => None,
    Err(error) => return Err(error),
  };
  // Existing files may be private, so only a new one starts with the default
  // mode of the process.
  let mode = if permissions.is_some() { 0o600 } else { 0o666 };
  let (temporary, mut file) = create_temporary(&target, mode)?;
  let result = (|| {
    if let Some(permissions) = permissions {
      file.set_permissions(permissions)?;
    }
    file.write_all(contents.as_ref())?;
    file.sync_all()?;
    fs::rename(&temporary, &target)
  })();
  if result.is_err() {
    let _ = fs::remove_file(&temporary);
  } else {
    sync_parent(&target);
  }
  result
}

/// Creates a new file beside `path`, to be renamed over it. The name is unique
/// to this write, so what an interrupted one left behind never blocks it, and
/// an existing file or link is never opened.
pub fn create_temporary(path: &Path, mode: u32) -> io::Result<(PathBuf, File)> {
  static SEQUENCE: AtomicU64 = AtomicU64::new(0);
  let name = path
    .file_name()
    .ok_or_else(|| io::Error::new(ErrorKind::InvalidInput, "missing file name"))?;
  loop {
    let mut temporary = OsString::from(".");
    temporary.push(name);
    temporary.push(format!(
      ".{}-{}.argvus-control-center.tmp",
      std::process::id(),
      SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let temporary = path.with_file_name(temporary);
    match OpenOptions::new()
      .write(true)
      .create_new(true)
      .mode(mode)
      .open(&temporary)
    {
      Ok(file) => return Ok((temporary, file)),
      // Left by an earlier process that had the same id.
      Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
      Err(error) => return Err(error),
    }
  }
}

/// Makes a rename in the directory of `path` survive a power loss. Best
/// effort: the file is already replaced, and some file systems cannot do it.
pub fn sync_parent(path: &Path) {
  if let Some(parent) = path.parent() {
    let _ = File::open(parent).and_then(|directory| directory.sync_all());
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::fs::{PermissionsExt as _, symlink};

  fn in_scratch(name: &str, test: impl FnOnce(&Path)) {
    let directory =
      std::env::temp_dir().join(format!("argvus-core-files-{name}-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    test(&directory);
    let _ = fs::remove_dir_all(&directory);
  }

  fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
  }

  #[test]
  fn only_a_missing_file_reads_as_empty() {
    in_scratch("read", |directory| {
      let path = directory.join("file");
      assert_eq!(read_or_empty(&path).unwrap(), "");
      fs::write(&path, b"caf\xe9").unwrap();
      assert!(read_or_empty(&path).is_err());
    });
  }

  #[test]
  fn replacing_keeps_the_mode_and_leaves_no_temporary() {
    in_scratch("mode", |directory| {
      let path = directory.join("file");
      fs::write(&path, "old").unwrap();
      fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
      write_atomic(&path, "new").unwrap();
      assert_eq!(fs::read_to_string(&path).unwrap(), "new");
      assert_eq!(mode(&path), 0o640);
      assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
    });
  }

  #[test]
  fn a_new_file_gets_the_same_mode_as_a_plain_write() {
    in_scratch("new", |directory| {
      let path = directory.join("missing/file");
      write_atomic(&path, "new").unwrap();
      let plain = directory.join("plain");
      fs::write(&plain, "").unwrap();
      assert_eq!(mode(&path), mode(&plain));
    });
  }

  #[test]
  fn a_symbolic_link_stays_a_link() {
    in_scratch("link", |directory| {
      let target = directory.join("dotfiles");
      let link = directory.join("link");
      symlink(&target, &link).unwrap();
      // First while the target is missing, then over the existing one.
      for contents in ["first", "second"] {
        write_atomic(&link, contents).unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&target).unwrap(), contents);
      }
    });
  }

  #[test]
  fn a_failed_write_keeps_the_destination_and_cleans_up() {
    in_scratch("fail", |directory| {
      let path = directory.join("directory");
      fs::create_dir(&path).unwrap();
      assert!(write_atomic(&path, "new").is_err());
      assert!(path.is_dir());
      assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
    });
  }
}
