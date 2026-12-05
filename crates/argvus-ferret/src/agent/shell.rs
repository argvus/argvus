//! Shell commands run for `!command` input and for the Build `shell` tool.

use std::io::{self, Read};
use std::os::fd::OwnedFd;
use std::os::unix::{net::UnixStream, process::CommandExt};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Bytes of combined stdout and stderr kept from one command.
const OUTPUT_LIMIT: usize = 32768;

/// Run `command` with the user's shell in `cwd`, without a sandbox.
///
/// # Errors
///
/// Returns an error when the shell cannot be started or its output cannot
/// be read.
pub fn run(cwd: &Path, command: &str, canceled: &AtomicBool) -> io::Result<String> {
  let mut process = Command::new(std::env::var_os("SHELL").unwrap_or_else(|| "/bin/sh".into()));
  process.args(["-c", command]);
  execute(cwd, process, canceled)
}

/// Run `command` inside a Bubblewrap sandbox with `cwd` mounted at
/// `/project`. The project is writable only when `writable` is set, and the
/// network is shared only when `network` is set.
///
/// # Errors
///
/// Returns an error when `bwrap` cannot be started or its output cannot be
/// read.
pub fn isolated(
  cwd: &Path,
  command: &str,
  writable: bool,
  network: bool,
  canceled: &AtomicBool,
) -> io::Result<String> {
  let mut process = Command::new("/usr/bin/bwrap");
  process.args([
    "--die-with-parent",
    "--new-session",
    "--unshare-all",
    "--clearenv",
    "--setenv",
    "PATH",
    "/usr/bin",
    "--setenv",
    "HOME",
    "/tmp",
    "--ro-bind",
    "/usr",
    "/usr",
    "--symlink",
    "usr/bin",
    "/bin",
    "--symlink",
    "usr/lib",
    "/lib",
    "--symlink",
    "usr/lib",
    "/lib64",
    "--dev",
    "/dev",
    "--proc",
    "/proc",
    "--tmpfs",
    "/tmp",
  ]);
  if network {
    process.args([
      "--share-net",
      "--ro-bind",
      "/etc/resolv.conf",
      "/etc/resolv.conf",
      "--ro-bind",
      "/etc/ssl",
      "/etc/ssl",
    ]);
  }
  process
    .arg(if writable { "--bind" } else { "--ro-bind" })
    .arg(cwd)
    .args([
      "/project", "--chdir", "/project", "--", "/bin/sh", "-c", command,
    ]);
  execute(cwd, process, canceled)
}

/// Run the process in its own group, collect bounded output and kill the
/// whole group when `canceled` is set.
fn execute(cwd: &Path, mut process: Command, canceled: &AtomicBool) -> io::Result<String> {
  let (mut output, writer) = UnixStream::pair()?;
  output.set_nonblocking(true)?;
  let mut child = process
    .current_dir(cwd)
    .process_group(0)
    .stdin(Stdio::null())
    .stdout(OwnedFd::from(writer.try_clone()?))
    .stderr(OwnedFd::from(writer))
    .spawn()?;
  let mut bytes = Vec::new();
  let mut truncated = false;
  let mut buffer = [0; 8192];
  let mut status = None;
  loop {
    if canceled.load(Ordering::Relaxed) && status.is_none() {
      // SAFETY: the child leads its own process group and has not been reaped.
      unsafe {
        libc::kill(-(child.id() as i32), libc::SIGKILL);
      }
    }
    if status.is_none() {
      status = child.try_wait()?;
    }
    let count = match output.read(&mut buffer) {
      Ok(size) => size,
      Err(error) if error.kind() == io::ErrorKind::WouldBlock => 0,
      Err(error) => return Err(error),
    };
    let keep = count.min(OUTPUT_LIMIT - bytes.len());
    bytes.extend_from_slice(&buffer[..keep]);
    truncated |= keep < count;
    if let Some(status) = status
      && (count == 0 || truncated)
    {
      let text = String::from_utf8_lossy(&bytes);
      return Ok(format!(
        "{text}{}\n[{status}]",
        if truncated { "\n[…]" } else { "" }
      ));
    }
    if count == 0 {
      std::thread::sleep(Duration::from_millis(15));
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn bounds_combined_output() {
    let output = run(
      Path::new("/tmp"),
      "head -c 40000 /dev/zero | tr '\\0' x",
      &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(output.chars().take_while(|c| *c == 'x').count(), 32768);
    assert!(output.contains("[…]"));
  }

  #[test]
  fn cancels_process_group() {
    let result = run(Path::new("/tmp"), "sleep 60 | cat", &AtomicBool::new(true)).unwrap();
    assert!(result.contains("signal"));
  }

  #[test]
  fn captures_stderr_and_status() {
    let text = run(
      Path::new("/tmp"),
      "pwd; echo diagnostic >&2; exit 3",
      &AtomicBool::new(false),
    )
    .unwrap();
    assert!(text.contains("/tmp\ndiagnostic"));
    assert!(text.contains("3"));
  }
}
