//! The launcher that keeps the login screen open (BUG-003), run with a stand-in
//! for `argvus` that records each call and without real pauses.

use std::{
  fs,
  os::unix::fs::PermissionsExt,
  path::{Path, PathBuf},
  process::{Command, ExitStatus},
};

const LAUNCHER: &str = concat!(
  env!("CARGO_MANIFEST_DIR"),
  "/packaging/greetd/argvus-greeter-tui"
);

struct Sandbox(PathBuf);

impl Sandbox {
  /// `tui` is the shell code that stands in for the login screen.
  fn new(test: &str, tui: &str) -> Self {
    let root =
      std::env::temp_dir().join(format!("argvus-greeter-tui-{test}-{}", std::process::id()));
    fs::create_dir_all(root.join("bin")).unwrap();
    let sandbox = Self(root);
    sandbox.program(
      "argvus",
      &format!("printf '%s\\n' \"$1\" >> \"$CALLS\"\n[ \"$1\" = tui-terminal ] || exit 0\n{tui}"),
    );
    sandbox.program("sleep", "exit 0");
    sandbox
  }

  fn program(&self, name: &str, body: &str) {
    let path = self.0.join("bin").join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
  }

  fn run(&self, under_greetd: bool) -> (ExitStatus, Vec<String>) {
    let calls = self.0.join("calls");
    let mut launcher = Command::new("/bin/sh");
    launcher
      .arg(LAUNCHER)
      .env_clear()
      .env("PATH", format!("{}:/usr/bin", self.0.join("bin").display()))
      .env("HOME", &self.0)
      .env("XDG_RUNTIME_DIR", &self.0)
      .env("ARGVUS_BIN", self.0.join("bin/argvus"))
      .env("CALLS", &calls);
    if under_greetd {
      launcher.env("GREETD_SOCK", "/nonexistent");
    }
    let status = launcher.output().unwrap().status;
    let calls = fs::read_to_string(calls).unwrap_or_default();
    (status, calls.lines().map(str::to_owned).collect())
  }

  fn marker(&self) -> PathBuf {
    self.0.join("argvus-greeter/session-started")
  }
}

impl Drop for Sandbox {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.0);
  }
}

fn exists(path: &Path) -> bool {
  path.try_exists().unwrap()
}

#[test]
fn a_login_screen_that_keeps_failing_ends_the_compositor() {
  let sandbox = Sandbox::new("failing", "exit 1");
  let (status, calls) = sandbox.run(true);
  assert!(status.success());
  assert_eq!(calls, [vec!["tui-terminal"; 5], vec!["config"]].concat());
}

#[test]
fn a_clean_end_without_a_session_reopens_the_login_screen() {
  // Kitty reports success whatever the greeter inside it returned.
  let sandbox = Sandbox::new("clean", "exit 0");
  let (_, calls) = sandbox.run(true);
  assert_eq!(calls, [vec!["tui-terminal"; 5], vec!["config"]].concat());
}

#[test]
fn the_end_of_the_greeter_after_a_login_is_left_alone() {
  let sandbox = Sandbox::new(
    "handoff",
    "[ \"$(wc -l < \"$CALLS\")\" -ge 2 ] && : > \"$ARGVUS_GREETER_STARTED_MARKER\"\nexit 1",
  );
  // The marker of an earlier login does not count.
  fs::create_dir_all(sandbox.0.join("argvus-greeter")).unwrap();
  fs::write(sandbox.marker(), "").unwrap();
  let (status, calls) = sandbox.run(true);
  assert!(status.success());
  assert_eq!(calls, ["tui-terminal"; 2]);
  assert!(exists(&sandbox.marker()));
}

#[test]
fn outside_greetd_the_compositor_is_never_ended() {
  let sandbox = Sandbox::new("desktop", "exit 3");
  let (status, calls) = sandbox.run(false);
  assert_eq!(status.code(), Some(3));
  assert_eq!(calls, ["tui-terminal"]);
}
