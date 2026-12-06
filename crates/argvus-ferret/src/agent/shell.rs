//! Shell commands run for `!command` input and for the Build `shell` tool.

use std::ffi::{OsStr, OsString};
use std::io::{self, Read};
use std::os::fd::OwnedFd;
use std::os::unix::{net::UnixStream, process::CommandExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Bytes of combined stdout and stderr kept from one command.
const OUTPUT_LIMIT: usize = 32768;

/// The command whose output this is exited with status 0.
pub fn succeeded(output: &str) -> bool {
  output.ends_with("\n[exit status: 0]")
}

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

/// What a sandboxed command may reach.
#[derive(Clone, Copy, Debug)]
pub struct Sandbox<'a> {
  /// The project is mounted writable.
  pub writable: bool,
  /// The network is shared.
  pub network: bool,
  /// Host directories mounted read-only at the same path, such as
  /// toolchains. `~/` stands for the home directory. Entries that are
  /// relative, contain `..`, or name `/` or the home directory itself are
  /// left out; missing directories are skipped.
  pub ro_binds: &'a [String],
}

/// Writable Cargo home inside the sandbox, so Cargo runs without touching
/// the user's.
const CARGO_HOME: &str = "/tmp/cargo";

/// Run `command` inside a Bubblewrap sandbox with `cwd` mounted at
/// `/project`.
///
/// # Errors
///
/// Returns an error when `bwrap` cannot be started or its output cannot be
/// read.
pub fn isolated(
  cwd: &Path,
  command: &str,
  sandbox: &Sandbox<'_>,
  canceled: &AtomicBool,
) -> io::Result<String> {
  let home = std::env::var_os("HOME").map(PathBuf::from);
  let mut process = Command::new("/usr/bin/bwrap");
  process
    .args(sandbox_arguments(cwd, sandbox, home.as_deref()))
    .args(["--", "/bin/sh", "-c", command]);
  execute(cwd, process, canceled)
}

/// The `bwrap` arguments before the command. The home directory is an
/// empty tmpfs that holds only the read-only binds, so tools find them at
/// their usual paths; the `bin` directories among them lead `PATH`.
fn sandbox_arguments(cwd: &Path, sandbox: &Sandbox<'_>, home: Option<&Path>) -> Vec<OsString> {
  let home = home.filter(|home| valid_home(home));
  let binds = bind_paths(sandbox.ro_binds, home);
  let mut path: Vec<OsString> = binds
    .iter()
    .filter(|bind| bind.file_name().is_some_and(|name| name == "bin"))
    .map(|bind| bind.as_os_str().to_owned())
    .collect();
  path.push("/usr/bin".into());
  let mut arguments: Vec<OsString> = [
    "--die-with-parent",
    "--new-session",
    "--unshare-all",
    "--clearenv",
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
    "--ro-bind-try",
    "/etc/ld.so.cache",
    "/etc/ld.so.cache",
    "--ro-bind-try",
    "/etc/ssl",
    "/etc/ssl",
    "--dev",
    "/dev",
    "--proc",
    "/proc",
    "--tmpfs",
    "/tmp",
    "--setenv",
    "CARGO_HOME",
    CARGO_HOME,
  ]
  .into_iter()
  .map(OsString::from)
  .collect();
  let word = OsStr::new;
  let mut push = |words: &[&OsStr]| arguments.extend(words.iter().map(|word| word.to_os_string()));
  push(&[word("--setenv"), word("PATH"), &join_paths(&path)]);
  match home {
    Some(home) => push(&[
      word("--tmpfs"),
      home.as_os_str(),
      word("--setenv"),
      word("HOME"),
      home.as_os_str(),
    ]),
    None => push(&[word("--setenv"), word("HOME"), word("/tmp")]),
  }
  for bind in &binds {
    push(&[word("--ro-bind-try"), bind.as_os_str(), bind.as_os_str()]);
  }
  if sandbox.network {
    push(&[
      word("--share-net"),
      word("--ro-bind"),
      word("/etc/resolv.conf"),
      word("/etc/resolv.conf"),
    ]);
  }
  push(&[
    word(if sandbox.writable {
      "--bind"
    } else {
      "--ro-bind"
    }),
    cwd.as_os_str(),
    word("/project"),
    word("--chdir"),
    word("/project"),
  ]);
  arguments
}

/// A home directory that can hold the binds: absolute and not `/`.
fn valid_home(home: &Path) -> bool {
  home.is_absolute() && home.parent().is_some() && !has_parent_part(home)
}

fn has_parent_part(path: &Path) -> bool {
  path
    .components()
    .any(|part| matches!(part, Component::ParentDir))
}

/// The read-only binds that can be mounted, with `~/` expanded.
fn bind_paths(entries: &[String], home: Option<&Path>) -> Vec<PathBuf> {
  entries
    .iter()
    .filter_map(|entry| {
      let entry = entry.trim();
      let path = match entry.strip_prefix("~/") {
        Some(rest) => home?.join(rest),
        None => PathBuf::from(entry),
      };
      let path: PathBuf = path.components().collect();
      let usable = path.is_absolute()
        && path.parent().is_some()
        && !has_parent_part(&path)
        && Some(path.as_path()) != home;
      usable.then_some(path)
    })
    .collect()
}

fn join_paths(paths: &[OsString]) -> OsString {
  let mut joined = OsString::new();
  for (index, path) in paths.iter().enumerate() {
    if index > 0 {
      joined.push(":");
    }
    joined.push(path);
  }
  joined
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
  fn read_only_binds_expand_home_and_skip_unsafe_entries() {
    let home = Path::new("/home/user");
    let entries: Vec<String> = [
      "~/.cargo/bin",
      "~/.rustup/",
      "/opt/tool/./bin",
      "~",
      "~/",
      "/",
      "relative/bin",
      "/opt/../etc",
      "~/../other",
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(
      bind_paths(&entries, Some(home)),
      [
        PathBuf::from("/home/user/.cargo/bin"),
        PathBuf::from("/home/user/.rustup"),
        PathBuf::from("/opt/tool/bin"),
      ]
    );
    assert_eq!(bind_paths(&entries, None), [PathBuf::from("/opt/tool/bin")]);
    let sandbox = Sandbox {
      writable: false,
      network: false,
      ro_binds: &entries[..2],
    };
    let arguments: Vec<String> = sandbox_arguments(Path::new("/work/p"), &sandbox, Some(home))
      .into_iter()
      .map(|word| word.into_string().unwrap())
      .collect();
    let text = arguments.join(" ");
    assert!(text.contains("--setenv PATH /home/user/.cargo/bin:/usr/bin"));
    assert!(text.contains("--tmpfs /home/user --setenv HOME /home/user"));
    assert!(text.contains("--ro-bind-try /home/user/.rustup /home/user/.rustup"));
    assert!(text.contains("--setenv CARGO_HOME /tmp/cargo"));
    assert!(text.contains("--ro-bind-try /etc/ld.so.cache /etc/ld.so.cache"));
    assert!(text.contains("--ro-bind-try /etc/ssl /etc/ssl"));
    assert!(text.ends_with("--ro-bind /work/p /project --chdir /project"));
    assert!(!text.contains("--share-net"));
    // The home tmpfs comes before the binds it holds.
    let position = |needle: &str| arguments.iter().position(|word| word == needle).unwrap();
    assert!(position("/home/user") < position("/home/user/.cargo/bin"));
  }

  #[test]
  fn cargo_runs_in_the_sandbox_with_the_user_toolchain() {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
      return;
    };
    // Rustup proxies live in ~/.cargo/bin or, packaged, in /usr/bin; the
    // toolchains live in ~/.rustup.
    let cargo = home.join(".cargo/bin/cargo").exists() || Path::new("/usr/bin/cargo").exists();
    if !Path::new("/usr/bin/bwrap").exists() || !cargo {
      eprintln!("skipped: needs bwrap and cargo");
      return;
    }
    let project = tempfile::tempdir().unwrap();
    let binds = ["~/.cargo/bin".to_owned(), "~/.rustup".to_owned()];
    let output = isolated(
      project.path(),
      "cargo --version && mkdir -p $CARGO_HOME && touch $CARGO_HOME/probe && ls -A $HOME",
      &Sandbox {
        writable: false,
        network: false,
        ro_binds: &binds,
      },
      &AtomicBool::new(false),
    )
    .unwrap();
    assert!(output.starts_with("cargo "), "{output}");
    assert!(output.ends_with("[exit status: 0]"), "{output}");
    // Only the binds are visible in the home directory.
    let listed: Vec<&str> = output
      .lines()
      .skip(1)
      .take_while(|line| !line.starts_with('['))
      .filter(|line| !line.is_empty())
      .collect();
    assert!(
      listed
        .iter()
        .all(|name| [".cargo", ".rustup"].contains(name)),
      "{output}"
    );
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
