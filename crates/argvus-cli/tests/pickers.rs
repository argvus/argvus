//! `argvus ssh` and `argvus projects` with fake desktop tools: no test reaches
//! the real service manager, compositor or terminal.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

const CONFIG: &str = "Host server\n  HostName 10.0.0.1\nHost *\n  User me\n";
const PROJECT: &str = "/work/my project";

struct Desktop {
  root: tempfile::TempDir,
}

impl Desktop {
  /// `service` is the exit status of `systemctl is-active`.
  fn new(service: u8) -> Self {
    let desktop = Self {
      root: tempfile::tempdir().unwrap(),
    };
    let tools = desktop.path().join("tools");
    fs::create_dir(&tools).unwrap();
    fs::create_dir(desktop.path().join("run")).unwrap();
    fs::create_dir(desktop.path().join("home")).unwrap();
    desktop.write("ssh_config", CONFIG);
    let log = r#"printf '%s\n' "${0##*/} $*" >> "$TEST_LOG""#;
    desktop.tool("systemctl", &format!("{log}\nexit {service}"));
    desktop.tool("notify-send", log);
    desktop.tool(
      "hyprctl",
      &format!("{log}\n[ \"$1\" = dispatch ] || printf '[]'"),
    );
    desktop
  }

  fn path(&self) -> &Path {
    self.root.path()
  }

  fn write(&self, name: &str, content: &str) {
    let path = self.path().join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
  }

  fn tool(&self, name: &str, body: &str) {
    let path = self.path().join("tools").join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
  }

  fn argvus(&self, arguments: &[&str]) -> Output {
    let root = self.path();
    Command::new(env!("CARGO_BIN_EXE_argvus"))
      .args(arguments)
      .env_clear()
      .env("PATH", root.join("tools"))
      .env("HOME", root.join("home"))
      .env("XDG_RUNTIME_DIR", root.join("run"))
      .env("XDG_CONFIG_HOME", root.join("config"))
      .env("ARGVUS_CONFIG_HOME", root.join("config"))
      .env("ARGVUS_SYSTEM_CONFIG", root.join("system"))
      .env("ARGVUS_SSH_CONFIG", root.join("ssh_config"))
      .env(
        "ARGVUS_I18N_DIR",
        env!("CARGO_MANIFEST_DIR").to_owned() + "/../../resources/locales",
      )
      .env("LANG", "en_US.UTF-8")
      .env("TEST_LOG", root.join("log"))
      .output()
      .unwrap()
  }

  fn log(&self) -> String {
    fs::read_to_string(self.path().join("log")).unwrap_or_default()
  }
}

#[test]
fn ssh_list_prints_the_hosts_without_asking_for_the_service() {
  let desktop = Desktop::new(3);
  let output = desktop.argvus(&["ssh", "list"]);
  assert!(output.status.success());
  assert_eq!(String::from_utf8_lossy(&output.stdout), "server\n");
  assert_eq!(desktop.log(), "");
}

#[test]
fn a_stopped_service_notifies_and_opens_nothing() {
  for arguments in [
    &["ssh"][..],
    &["ssh", "--gui"],
    &["ssh", "--tui"],
    &["ssh", "open", "server"],
  ] {
    let desktop = Desktop::new(3);
    // Would fail the log comparison if a window were opened.
    desktop.tool("kitty", r#"echo kitty >> "$TEST_LOG""#);
    let output = desktop.argvus(arguments);
    assert_eq!(output.status.code(), Some(1), "{arguments:?}");
    let log = desktop.log();
    let calls: Vec<_> = log.lines().collect();
    let [service, notification] = calls.as_slice() else {
      panic!("{arguments:?}: {log}");
    };
    assert_eq!(
      *service,
      "systemctl is-active --quiet sshd.service sshd.socket"
    );
    assert!(notification.starts_with("notify-send -a ARGVUS SSH"));
    assert!(notification.contains("The SSH service is disabled."));
  }
}

#[test]
fn ssh_open_starts_the_session_through_hyprland() {
  let desktop = Desktop::new(0);
  assert!(desktop.argvus(&["ssh", "open", "server"]).status.success());
  let expected = "hyprctl dispatch hl.dsp.exec_cmd(\"argvus terminal --class argvus-ssh argvus ssh run server\")";
  assert!(desktop.log().contains(expected), "{}", desktop.log());
}

#[test]
fn ssh_open_refuses_hosts_that_are_not_configured() {
  let desktop = Desktop::new(0);
  let output = desktop.argvus(&["ssh", "open", "x\"); evil"]);
  assert_eq!(output.status.code(), Some(1));
  let log = desktop.log();
  assert!(!log.contains("hyprctl"), "{log}");
  assert!(log.contains("no host matches"), "{log}");
}

#[test]
fn ssh_run_keeps_the_message_and_the_status_of_the_session() {
  let desktop = Desktop::new(3);
  desktop.tool("ssh", r#"[ "$*" = "-- server" ] && exit 7"#);
  let output = desktop.argvus(&["ssh", "run", "server"]);
  assert_eq!(output.status.code(), Some(7));
  let text = String::from_utf8_lossy(&output.stdout);
  assert!(text.contains("ssh exited with status 7."), "{text}");
}

/// A desktop that prefers the terminal interface, whose terminal is a script.
fn projects_desktop(terminal: &str) -> Desktop {
  let desktop = Desktop::new(0);
  let interfaces = r#"{"application_interfaces":{"projects":"tui"}}"#;
  desktop.write("config/argvus/config/appearance.json", interfaces);
  desktop.write("system/terminal/config/kitty-tui/kitty.conf", "");
  desktop.write("system/terminal/config/kitty.conf", "");
  desktop.tool("kitty", terminal);
  desktop
}

#[test]
fn projects_pick_prints_the_path_chosen_in_the_terminal_window() {
  let desktop = projects_desktop(&format!(
    r#"echo "terminal noise"
printf '%s\n' "$*" >> "$TEST_LOG"
while [ "$1" != --result ]; do shift; done
printf '%s' '{PROJECT}' > "$2""#
  ));
  let output = desktop.argvus(&["projects", "pick", "Choose one"]);
  let errors = String::from_utf8_lossy(&output.stderr);
  assert!(output.status.success(), "{errors}");
  assert_eq!(
    String::from_utf8_lossy(&output.stdout),
    format!("{PROJECT}\n")
  );
  let log = desktop.log();
  assert!(log.contains("--class argvus-projects-tui"), "{log}");
  assert!(log.contains("projects --tui --result"), "{log}");
  assert!(log.contains("Choose one"), "{log}");
}

#[test]
fn projects_pick_prints_nothing_when_the_window_is_closed() {
  let desktop = projects_desktop("exit 0");
  let output = desktop.argvus(&["projects", "pick"]);
  assert!(output.status.success());
  assert!(output.stdout.is_empty());
  // The private result file is gone; only the lock stays.
  let left = fs::read_dir(desktop.path().join("run")).unwrap().count();
  assert_eq!(left, 1);
}
