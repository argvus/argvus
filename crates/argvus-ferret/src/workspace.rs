//! Bounded reads relative to a project directory.

use std::ffi::CString;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path};

pub fn read_text(root: &Path, path: &Path, limit: u64) -> io::Result<String> {
  if path.as_os_str().is_empty()
    || !path
      .components()
      .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
  {
    return Err(io::Error::new(
      io::ErrorKind::InvalidInput,
      "Expected a project-relative path",
    ));
  }
  let root = File::open(root)?;
  let path = CString::new(path.as_os_str().as_bytes())?;
  // open_how uses three consecutive u64 fields. 0x08 is RESOLVE_BENEATH
  // and 0x04 is RESOLVE_NO_SYMLINKS.
  let options = [
    (libc::O_RDONLY | libc::O_CLOEXEC | libc::O_NONBLOCK) as u64,
    0,
    0x0c,
  ];
  // SAFETY: the directory descriptor and both buffers remain live for the syscall.
  let fd = unsafe {
    libc::syscall(
      libc::SYS_openat2,
      root.as_raw_fd(),
      path.as_ptr(),
      options.as_ptr(),
      std::mem::size_of_val(&options),
    )
  };
  if fd < 0 {
    return Err(io::Error::last_os_error());
  }
  // SAFETY: the successful syscall returned a new owned file descriptor.
  let file = unsafe { File::from_raw_fd(fd as i32) };
  if !file.metadata()?.is_file() {
    return Err(io::Error::new(
      io::ErrorKind::InvalidInput,
      "Expected a regular file",
    ));
  }
  let mut text = String::new();
  file.take(limit + 1).read_to_string(&mut text)?;
  if text.len() as u64 > limit {
    return Err(io::Error::new(
      io::ErrorKind::InvalidData,
      "Project file exceeds the read limit",
    ));
  }
  Ok(text)
}

/// Read `relative` below the `.agents` directory of `root`, as skills and
/// agent profiles are read: only in a project with `AGENTS.md`, never
/// outside `root` and never through a link at the last step.
///
/// # Errors
///
/// `NotFound` when the project has no `AGENTS.md` or the file is missing;
/// any other error when the file escapes the project, is not a regular file
/// or exceeds `limit`.
pub fn agents_file(root: &Path, relative: &Path, limit: u64) -> io::Result<String> {
  let root = root.canonicalize()?;
  if !root.join("AGENTS.md").is_file() {
    return Err(io::Error::new(io::ErrorKind::NotFound, "AGENTS.md"));
  }
  let path = root.join(".agents").join(relative).canonicalize()?;
  let relative = path.strip_prefix(&root).map_err(io::Error::other)?;
  read_text(&root, relative, limit)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn scoped_reads_reject_links_traversal_and_oversize() {
    let root = Path::new("/proc/self");
    assert!(read_text(root, Path::new("status"), 32768).is_ok());
    assert!(read_text(root, Path::new("../self/status"), 32768).is_err());
    assert!(read_text(root, Path::new("exe"), 32768).is_err());
    assert!(read_text(root, Path::new("status"), 1).is_err());
  }
}
