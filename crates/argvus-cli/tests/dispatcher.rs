//! Integration tests of the `argvus` dispatcher. They are the Rust port of the
//! shell suite `tests/dispatcher.sh`, and they run the real binary. Fake private
//! commands are created under `/tmp/argvus` and removed when the sandbox drops.

use std::fs;
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard};

/// Prints each argument bracketed, then reads stdin and exits with `$FAKE_STATUS`.
const FAKE_COMMAND: &str = "#!/bin/sh\nfor arg do printf \"[%s]\\n\" \"$arg\"; done\nprintf \"stdin=%s\\n\" \"$(cat)\"\nexit \"${FAKE_STATUS:-0}\"\n";

static SANDBOX_COUNTER: AtomicU32 = AtomicU32::new(0);

/// A temporary tree with the commands directory, a PATH with only `cat`, and a
/// second PATH directory for fallback checks.
struct Sandbox {
  root: PathBuf,
}

impl Sandbox {
  fn new(name: &str) -> Self {
    let index = SANDBOX_COUNTER.fetch_add(1, Ordering::Relaxed);
    let root = PathBuf::from(format!(
      "/tmp/argvus/dispatcher-{name}-{}-{index}",
      std::process::id()
    ));
    for directory in ["commands", "empty-path", "path-bin", "tools"] {
      fs::create_dir_all(root.join(directory)).expect("create sandbox directory");
    }
    symlink("/usr/bin/cat", root.join("tools/cat")).expect("link cat into the tools directory");
    Self { root }
  }

  fn commands(&self) -> PathBuf {
    self.root.join("commands")
  }

  fn tools_path(&self) -> String {
    self.root.join("tools").display().to_string()
  }

  /// Writes an executable fake command into `directory`.
  fn fake(&self, directory: &Path, name: &str) {
    write_executable(&directory.join(name), FAKE_COMMAND);
  }

  /// Builds the dispatcher command with an isolated environment: PATH holds only
  /// `path`, HOME is the sandbox, and the commands directory is the sandbox's.
  fn command(&self, path: &str, arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_argvus"));
    command
      .env_clear()
      .env("PATH", path)
      .env("HOME", &self.root)
      .env("ARGVUS_COMMANDS_DIR", self.commands())
      .args(arguments);
    command
  }

  /// Runs the dispatcher with `stdin` piped in, and collects its output.
  fn run(&self, path: &str, arguments: &[&str], stdin: &str) -> Output {
    finish(self.command(path, arguments), stdin)
  }
}

impl Drop for Sandbox {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.root);
  }
}

/// Serializes the writes of fake commands and the spawns of the dispatcher. A
/// fork that happens while another thread still holds a write descriptor for a
/// script makes that script's `exec` fail with ETXTBSY, so the two never overlap.
static SPAWN_GUARD: Mutex<()> = Mutex::new(());

fn spawn_guard() -> MutexGuard<'static, ()> {
  SPAWN_GUARD
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn write_executable(path: &Path, content: &str) {
  let _guard = spawn_guard();
  let mut file = fs::File::create(path).expect("create fake command");
  file
    .write_all(content.as_bytes())
    .expect("write fake command");
  drop(file);
  fs::set_permissions(path, fs::Permissions::from_mode(0o755))
    .expect("make fake command executable");
}

fn finish(mut command: Command, stdin: &str) -> Output {
  let mut child = {
    let _guard = spawn_guard();
    command
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .spawn()
      .expect("start argvus")
  };
  child
    .stdin
    .take()
    .expect("piped stdin")
    .write_all(stdin.as_bytes())
    .expect("write stdin");
  child.wait_with_output().expect("wait for argvus")
}

/// The text a shell `$(...)` would capture: trailing newlines are removed.
fn text(output: &[u8]) -> String {
  String::from_utf8_lossy(output)
    .trim_end_matches('\n')
    .to_owned()
}

fn expected(lines: &[&str]) -> String {
  lines.join("\n")
}

#[test]
fn no_arguments_prints_usage_and_succeeds() {
  let sandbox = Sandbox::new("usage");
  let output = sandbox.run(&sandbox.tools_path(), &[], "");
  assert!(output.status.success());
  assert!(text(&output.stdout).starts_with("Usage:"));
}

#[test]
fn help_flags_print_the_command_list() {
  let sandbox = Sandbox::new("help");
  for flag in ["help", "--help", "-h"] {
    let output = sandbox.run(&sandbox.tools_path(), &[flag], "");
    assert!(output.status.success(), "{flag} failed");
    assert!(
      String::from_utf8_lossy(&output.stdout).contains("\nCommands:\n"),
      "{flag} output"
    );
  }
}

#[test]
fn unknown_command_fails_with_a_hint() {
  let sandbox = Sandbox::new("unknown");
  let output = sandbox.run(&sandbox.tools_path(), &["does-not-exist"], "");
  assert!(!output.status.success());
  assert!(String::from_utf8_lossy(&output.stderr).contains("argvus --help"));
}

#[test]
fn welcome_if_needed_attempts_first_open_without_a_skeleton_marker() {
  let sandbox = Sandbox::new("welcome-no-marker");
  let output = sandbox.run(&sandbox.tools_path(), &["welcome", "--if-needed"], "");
  assert!(!output.status.success());
  assert!(text(&output.stderr).contains("active Hyprland graphical session"));
}

#[test]
fn welcome_if_needed_requires_a_graphical_session_when_marker_exists() {
  let sandbox = Sandbox::new("welcome-marker");
  let state_dir = sandbox.root.join(".local/state/argvus/welcome");
  fs::create_dir_all(&state_dir).expect("create onboarding state directory");
  fs::write(state_dir.join("auto-start-pending"), b"").expect("create explicit marker");
  let output = sandbox.run(&sandbox.tools_path(), &["welcome", "--if-needed"], "");
  assert!(!output.status.success());
  assert!(text(&output.stderr).contains("active Hyprland graphical session"));
}

#[test]
fn welcome_if_needed_does_not_reopen_after_the_tui_was_displayed() {
  let sandbox = Sandbox::new("welcome-already-opened");
  let state_dir = sandbox.root.join(".local/state/argvus/welcome");
  fs::create_dir_all(&state_dir).expect("create onboarding state directory");
  fs::write(state_dir.join("auto-start-pending"), b"").expect("create explicit marker");
  fs::write(
    state_dir.join("progress.json"),
    br#"{"schema_version":2,"opened":true}"#,
  )
  .expect("write opened state");
  let output = sandbox.run(&sandbox.tools_path(), &["welcome", "--if-needed"], "");
  assert!(output.status.success(), "{}", text(&output.stderr));
  assert!(text(&output.stdout).is_empty());
  assert!(!state_dir.join("auto-start-pending").exists());
}

#[test]
fn manual_welcome_is_not_suppressed_by_completed_or_dismissed_progress() {
  let sandbox = Sandbox::new("welcome-manual");
  let state_dir = sandbox.root.join(".local/state/argvus/welcome");
  fs::create_dir_all(&state_dir).expect("create onboarding state directory");
  fs::write(
    state_dir.join("progress.json"),
    br#"{"schema_version":1,"started":true,"completed":true,"auto_dismissed":true}"#,
  )
  .expect("write completed state");
  let output = sandbox.run(&sandbox.tools_path(), &["welcome"], "");
  assert!(!output.status.success());
  assert!(text(&output.stderr).contains("active Hyprland graphical session"));
}

#[test]
fn arguments_are_forwarded_exactly_and_stdin_is_inherited() {
  let sandbox = Sandbox::new("forward");
  sandbox.fake(&sandbox.commands(), "sessionctl");
  let output = sandbox.run(
    &sandbox.tools_path(),
    &["sessionctl", "a b", "", "x$y", "*", "it's"],
    "in",
  );
  let want = expected(&["[a b]", "[]", "[x$y]", "[*]", "[it's]", "stdin=in"]);
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), want);
}

#[test]
fn exit_status_of_an_in_process_command_is_preserved() {
  // `config` runs in-process; an unknown subcommand fails with status 1.
  let sandbox = Sandbox::new("status");
  let output = sandbox.run(&sandbox.tools_path(), &["config", "frobnicate"], "");
  assert_eq!(output.status.code(), Some(1));
}

#[test]
fn works_outside_the_project_directory() {
  let sandbox = Sandbox::new("cwd");
  sandbox.fake(&sandbox.commands(), "sessionctl");
  let mut command = sandbox.command(&sandbox.tools_path(), &["sessionctl", "ok"]);
  command.current_dir("/");
  let output = finish(command, "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), expected(&["[ok]", "stdin="]));
}

#[test]
fn falls_back_to_path_for_legacy_prefixed_names() {
  let sandbox = Sandbox::new("path-fallback");
  // `i18n` runs in-process now, so the fallback is checked with a command that
  // is still a private executable. Older packages installed it as argvus-snippets.
  sandbox.fake(&sandbox.root.join("path-bin"), "argvus-snippets");
  let path = format!(
    "{}:{}",
    sandbox.root.join("path-bin").display(),
    sandbox.tools_path()
  );
  let mut command = sandbox.command(&path, &["snippets", "list"]);
  command.env("ARGVUS_COMMANDS_DIR", sandbox.root.join("empty-path"));
  let output = finish(command, "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), expected(&["[list]", "stdin="]));
}

#[test]
fn never_runs_unprefixed_names_from_path() {
  let sandbox = Sandbox::new("bare-path");
  // A program named like a helper must not run: `argvus git` would otherwise
  // start whatever `git` is on PATH.
  sandbox.fake(&sandbox.root.join("path-bin"), "git");
  let path = format!(
    "{}:{}",
    sandbox.root.join("path-bin").display(),
    sandbox.tools_path()
  );
  let output = sandbox.run(&path, &["git"], "");
  assert!(!output.status.success());
  assert!(String::from_utf8_lossy(&output.stderr).contains("git is not installed"));
}

#[test]
fn commands_directory_takes_precedence_over_path() {
  let sandbox = Sandbox::new("precedence");
  sandbox.fake(&sandbox.commands(), "snippets");
  // The PATH copy answers differently, so the output shows which one ran.
  write_executable(
    &sandbox.root.join("path-bin/argvus-snippets"),
    "#!/bin/sh\necho from-path\n",
  );
  let path = format!(
    "{}:{}",
    sandbox.root.join("path-bin").display(),
    sandbox.tools_path()
  );
  let output = sandbox.run(&path, &["snippets", "list"], "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), expected(&["[list]", "stdin="]));
}

#[test]
fn missing_private_command_is_reported() {
  let sandbox = Sandbox::new("missing");
  let output = sandbox.run(&sandbox.tools_path(), &["firewall", "status"], "");
  assert!(!output.status.success());
  assert!(String::from_utf8_lossy(&output.stderr).contains("firewall is not installed"));
}

#[test]
fn itself_and_unlisted_names_are_not_dispatched() {
  let sandbox = Sandbox::new("unlisted");
  sandbox.fake(&sandbox.commands(), "argvus-evil");
  let self_output = sandbox.run(&sandbox.tools_path(), &["argvus", "status"], "");
  let evil_output = sandbox.run(&sandbox.tools_path(), &["evil"], "");
  assert!(!self_output.status.success());
  assert!(!evil_output.status.success());
  assert!(String::from_utf8_lossy(&evil_output.stderr).contains("unknown command: evil"));
}

#[test]
fn git_maps_to_argvus_git_and_forwards_its_arguments() {
  let sandbox = Sandbox::new("git");
  sandbox.fake(&sandbox.commands(), "git");
  let output = sandbox.run(&sandbox.tools_path(), &["git", "my repo"], "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), expected(&["[my repo]", "stdin="]));
}

#[test]
fn du_runs_the_private_argvus_du_executable_and_forwards_arguments() {
  let sandbox = Sandbox::new("disk-usage-analyzer");
  sandbox.fake(&sandbox.commands(), "argvus-du");
  let output = sandbox.run(
    &sandbox.tools_path(),
    &["du", "--directory", "/path with spaces"],
    "",
  );
  assert!(output.status.success());
  assert_eq!(
    text(&output.stdout),
    expected(&["[--directory]", "[/path with spaces]", "stdin="])
  );
}

#[test]
fn desktop_tools_run_their_private_executables() {
  let sandbox = Sandbox::new("time-apps");
  for name in ["focus", "clock", "calculator", "emoji-picker"] {
    sandbox.fake(&sandbox.commands(), name);
    for route in [name.to_owned(), format!("--{name}")] {
      if matches!(route.as_str(), "--calculator" | "--emoji-picker") {
        continue;
      }
      let output = sandbox.run(&sandbox.tools_path(), &[route.as_str(), "--toggle"], "");
      assert!(output.status.success(), "{route} failed");
      assert_eq!(text(&output.stdout), expected(&["[--toggle]", "stdin="]));
    }
  }
}

/// A flag in the entry would override the interface chosen in the Control Center.
#[test]
fn desktop_entries_leave_the_interface_to_the_preference() {
  let applications = Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("../../packaging/archlinux/src/usr/share/applications");
  for name in ["calculator", "clipboard", "emoji", "web-apps"] {
    let path = applications.join(format!("argvus-{name}.desktop"));
    let entry = fs::read_to_string(&path).expect("read the desktop entry");
    let commands: Vec<_> = entry
      .lines()
      .filter(|line| line.starts_with("Exec="))
      .collect();
    assert!(!commands.is_empty(), "{name} has no command");
    for command in commands {
      assert!(
        !command.contains("--gui") && !command.contains("--tui"),
        "{name}: {command}"
      );
    }
  }
}

#[test]
fn emoji_picker_follows_the_interface_preference() {
  let sandbox = Sandbox::new("emoji-interface");
  sandbox.fake(&sandbox.commands(), "emoji-picker");
  let config_home = sandbox.root.join("config");
  let config = config_home.join("argvus/config");
  fs::create_dir_all(&config).expect("create the user configuration");
  let system = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../packaging/archlinux/src/usr/share/argvus"
  );
  for (preference, arguments) in [
    (None, &["[--tui]", "stdin="][..]),
    (Some("tui"), &["[--tui]", "stdin="]),
    (Some("gui"), &["stdin="]),
  ] {
    if let Some(preference) = preference {
      let content = format!(r#"{{"application_interfaces":{{"emoji_picker":"{preference}"}}}}"#);
      fs::write(config.join("appearance.json"), content).expect("write the preference");
    }
    let mut command = sandbox.command(&sandbox.tools_path(), &["emoji-picker"]);
    command
      .env("ARGVUS_CONFIG_HOME", &config_home)
      .env("ARGVUS_SYSTEM_CONFIG", system);
    let output = finish(command, "");
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), expected(arguments), "{preference:?}");
  }
}

#[test]
fn script_route_forwards_arguments_to_the_packaged_script() {
  let sandbox = Sandbox::new("script");
  let system = sandbox.root.join("system");
  fs::create_dir_all(system.join("hyprland/sh")).expect("create packaged scripts");
  write_executable(
    &system.join("hyprland/sh/scratchpad.sh"),
    "for arg do printf \"[%s]\\n\" \"$arg\"; done\n",
  );
  let mut command = sandbox.command(&sandbox.tools_path(), &["scratchpad", "a b", ""]);
  command.env("ARGVUS_SYSTEM_CONFIG", &system);
  let output = finish(command, "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), expected(&["[a b]", "[]"]));
}

#[test]
fn recorder_follow_keeps_custom_screenshot_routes() {
  let sandbox = Sandbox::new("recorder");
  let config_home = sandbox.root.join("config");
  fs::create_dir_all(config_home.join("scripts/argvus")).expect("create user scripts");
  write_executable(
    &config_home.join("scripts/argvus/hypr-screenshot.sh"),
    "for arg do printf '[%s]\\n' \"$arg\"; done\n",
  );
  for action in [
    "--video-full-status",
    "--video-full",
    "--video-full-stop",
    "--image-window",
  ] {
    let mut command = sandbox.command(&sandbox.tools_path(), &["hypr-screenshot", action]);
    command.env("ARGVUS_CONFIG_HOME", &config_home);
    let output = finish(command, "");
    assert!(output.status.success());
    assert_eq!(text(&output.stdout), format!("[{action}]"));
  }
}

#[test]
fn previous_screenshot_options_run_argvus_capture() {
  let sandbox = Sandbox::new("previous-screenshot");
  sandbox.fake(&sandbox.commands(), "capture");
  let config_home = sandbox.root.join("config");
  for (option, scope) in [
    ("--image-region", ["[image]", "[region]"]),
    ("--image-window", ["[image]", "[window]"]),
    ("--image-full", ["[image]", "[monitor]"]),
    ("--video-full", ["[video]", "[toggle]"]),
    ("--video-full-stop", ["[video]", "[stop]"]),
    ("--video-full-status", ["[video]", "[status]"]),
  ] {
    let mut command = sandbox.command(&sandbox.tools_path(), &["hypr-screenshot", option]);
    command.env("ARGVUS_CONFIG_HOME", &config_home);
    let output = finish(command, "");
    assert!(output.status.success(), "{option}");
    assert_eq!(
      text(&output.stdout),
      expected(&[scope[0], scope[1], "stdin="])
    );
  }
  for options in [&["hypr-screenshot"][..], &["hypr-screenshot", "--other"]] {
    let mut command = sandbox.command(&sandbox.tools_path(), options);
    command.env("ARGVUS_CONFIG_HOME", &config_home);
    assert_eq!(finish(command, "").status.code(), Some(2));
  }
}

#[test]
fn capture_forwards_its_arguments() {
  let sandbox = Sandbox::new("capture");
  sandbox.fake(&sandbox.commands(), "capture");
  let output = sandbox.run(
    &sandbox.tools_path(),
    &["capture", "image", "region", "--copy"],
    "",
  );
  assert!(output.status.success());
  assert_eq!(
    text(&output.stdout),
    expected(&["[image]", "[region]", "[--copy]", "stdin="])
  );
}

#[test]
fn user_script_override_wins_over_the_packaged_script() {
  let sandbox = Sandbox::new("override");
  let system = sandbox.root.join("system");
  let config_home = sandbox.root.join("config");
  fs::create_dir_all(system.join("hyprland/sh")).expect("create packaged scripts");
  fs::create_dir_all(config_home.join("scripts/argvus")).expect("create user scripts");
  write_executable(
    &system.join("hyprland/sh/scratchpad.sh"),
    "printf 'packaged\\n'\n",
  );
  write_executable(
    &config_home.join("scripts/argvus/scratchpad.sh"),
    "printf 'override\\n'\n",
  );
  let mut command = sandbox.command(&sandbox.tools_path(), &["scratchpad"]);
  command
    .env("ARGVUS_SYSTEM_CONFIG", &system)
    .env("ARGVUS_CONFIG_HOME", &config_home);
  let output = finish(command, "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), "override");
}

#[test]
fn config_route_runs_argvus_config_in_process() {
  // A read-only key in an empty configuration home: no side effects, and the
  // answer comes from argvus-config itself rather than from a fake executable.
  let sandbox = Sandbox::new("config");
  let mut command = sandbox.command(
    &sandbox.tools_path(),
    &["config", "get", "/appearance/theme"],
  );
  command.env("ARGVUS_CONFIG_HOME", sandbox.root.join("config"));
  let output = finish(command, "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), "null");
}

#[test]
fn gpg_route_runs_argvus_keys_in_process() {
  // The sandbox PATH has no gpg, so argvus-keys reports its own missing dependency
  // (the message key is untranslated here, there is no catalog in the sandbox). The
  // `argvus-gpg:` prefix proves the route reached argvus-keys without the dispatcher
  // looking for an executable.
  let sandbox = Sandbox::new("gpg");
  let output = sandbox.run(&sandbox.tools_path(), &["gpg", "list"], "");
  assert_eq!(output.status.code(), Some(1));
  assert!(String::from_utf8_lossy(&output.stderr).starts_with("argvus-gpg:"));
}

#[test]
fn theme_selector_dispatches_to_private_helper() {
  let sandbox = Sandbox::new("theme-selector");
  sandbox.fake(&sandbox.commands(), "theme-selector");
  let output = sandbox.run(&sandbox.tools_path(), &["theme-selector", "--help"], "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), "[--help]\nstdin=");
}

#[test]
fn theme_switch_without_id_opens_selector_and_propagates_status() {
  let sandbox = Sandbox::new("theme-switch-menu");
  let argvus = sandbox.root.join("tools/argvus");
  write_executable(&argvus, "#!/bin/sh\nprintf '%s' \"$1\"\nexit 23\n");
  let output = sandbox.run(&sandbox.tools_path(), &["theme-switch"], "");
  assert_eq!(output.status.code(), Some(23));
  assert_eq!(text(&output.stdout), "theme-selector");
  assert!(
    !sandbox
      .root
      .join(".config/argvus/data/.active-theme")
      .exists()
  );
}

#[test]
fn start_desktop_starts_tty_without_forwarding_arguments() {
  let sandbox = Sandbox::new("start-desktop");
  sandbox.fake(&sandbox.commands(), "tty");
  let output = sandbox.run(&sandbox.tools_path(), &["--start-desktop", "ignored"], "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), "stdin=");
}

#[test]
fn window_mode_toggle_persists_pending_preferences_and_serializes_concurrent_calls() {
  let sandbox = Sandbox::new("window-mode-toggle");
  let command = |action: &str| {
    let mut command = sandbox.command("/usr/bin", &["config", "window-mode", action]);
    command.env("ARGVUS_CONFIG_HOME", sandbox.root.join("config"));
    command
  };
  for expected in ["floating", "tile"] {
    let output = command("toggle").output().expect("toggle command");
    assert!(
      output.status.success(),
      "{}",
      String::from_utf8_lossy(&output.stderr)
    );
    let status: serde_json::Value =
      serde_json::from_slice(&output.stdout).expect("structured status");
    assert_eq!(status["preferred"], expected);
    assert_eq!(status["pending"], true);
    assert_eq!(status["available"], false);
    assert!(status["error"].is_null());
  }
  let children: Vec<_> = (0..8)
    .map(|_| {
      command("toggle")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("concurrent toggle")
    })
    .collect();
  let mut floating = 0;
  for child in children {
    let output = child.wait_with_output().expect("completed toggle");
    assert!(
      output.status.success(),
      "{}",
      String::from_utf8_lossy(&output.stderr)
    );
    let status: serde_json::Value =
      serde_json::from_slice(&output.stdout).expect("structured status");
    floating += usize::from(status["preferred"] == "floating");
  }
  assert_eq!(
    floating, 4,
    "each toggle observes the preceding saved preference"
  );
  let output = command("get").output().expect("read persisted mode");
  assert!(output.status.success());
  assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "tile");
  let output = command("toggle")
    .arg("extra")
    .output()
    .expect("invalid toggle");
  assert!(!output.status.success());
}

#[test]
fn layout_mode_menu_dispatches_to_private_helper() {
  let sandbox = Sandbox::new("layout-mode-menu");
  sandbox.fake(&sandbox.commands(), "layout-mode-selector");
  let output = sandbox.run(&sandbox.tools_path(), &["layout-mode-menu", "--help"], "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), "[--help]\nstdin=");
}

#[test]
fn legacy_power_menu_dispatches_only_recognized_actions() {
  let sandbox = Sandbox::new("legacy-power");
  sandbox.fake(&sandbox.root.join("tools"), "argvus-lifecycle");
  sandbox.fake(&sandbox.root.join("tools"), "hyprshutdown");
  let path = sandbox.tools_path();

  assert!(
    sandbox
      .run(&path, &["hypr-power-menu"], "")
      .status
      .success()
  );
  let poweroff = sandbox.run(&path, &["hypr-power-menu", "--poweroff"], "");
  assert!(poweroff.status.success());
  assert!(String::from_utf8_lossy(&poweroff.stdout).contains("[systemctl poweroff]"));
  assert!(
    !sandbox
      .run(&path, &["hypr-power-menu", "--unknown"], "")
      .status
      .success()
  );
}

#[test]
fn legacy_suspend_does_not_run_systemctl_when_lock_fails() {
  let sandbox = Sandbox::new("suspend-lock-failure");
  let tools = sandbox.root.join("tools");
  write_executable(&tools.join("hyprctl"), "#!/bin/sh\nprintf 'false\\n'\n");
  write_executable(&tools.join("argvus"), "#!/bin/sh\nexit 1\n");
  sandbox.fake(&tools, "systemctl");

  let result = sandbox.run(&sandbox.tools_path(), &["hypr-power-menu", "--suspend"], "");
  assert!(!result.status.success());
  assert!(result.stdout.is_empty());
  assert!(String::from_utf8_lossy(&result.stderr).contains("locker exited before locking"));
}

#[test]
fn lock_and_legacy_lock_use_the_same_packaged_helper() {
  let sandbox = Sandbox::new("lock-helper");
  let directory = sandbox.root.join("lock/sh");
  fs::create_dir_all(&directory).expect("create lock script directory");
  sandbox.fake(&directory, "lock-session.sh");

  for arguments in [&["lock"][..], &["hypr-power-menu", "--lock"][..]] {
    let mut command = sandbox.command(&sandbox.tools_path(), arguments);
    command.env("ARGVUS_SYSTEM_CONFIG", &sandbox.root);
    let result = finish(command, "lock-helper");
    assert!(result.status.success());
    assert_eq!(result.stdout, b"stdin=lock-helper\n");
  }
}

#[test]
fn wallpapers_routes_to_the_private_binary() {
  let sandbox = Sandbox::new("wallpapers");
  sandbox.fake(&sandbox.commands(), "wallpapers");
  let output = sandbox.run(&sandbox.tools_path(), &["wallpapers", "--help"], "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), "[--help]\nstdin=");
  // The shared file picker depends on this form, whatever the interface.
  let output = sandbox.run(&sandbox.tools_path(), &["wallpapers", "--pick-file"], "");
  assert!(output.status.success());
  assert_eq!(text(&output.stdout), "[--pick-file]\nstdin=");
}

#[test]
fn wallpapers_open_the_window_when_it_is_selected() {
  let sandbox = Sandbox::new("wallpapers-gui");
  sandbox.fake(&sandbox.commands(), "wallpapers");
  let config_home = sandbox.root.join("config");
  let config = config_home.join("argvus/config");
  fs::create_dir_all(&config).unwrap();
  fs::write(
    config.join("appearance.json"),
    r#"{"application_interfaces":{"wallpapers":"gui"}}"#,
  )
  .unwrap();
  for arguments in [&["wallpapers"][..], &["wallpapers", "--gui"]] {
    let mut command = sandbox.command(&sandbox.tools_path(), arguments);
    command.env("ARGVUS_CONFIG_HOME", &config_home);
    let output = finish(command, "");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(text(&output.stdout), "stdin=");
  }
}

#[test]
fn password_generator_dispatches_to_gtk_when_selected() {
  let sandbox = Sandbox::new("password-generator-gtk");
  sandbox.fake(&sandbox.commands(), "password-generator");

  let saved = sandbox.run(
    &sandbox.tools_path(),
    &[
      "config",
      "set",
      "/appearance/password_generator_interface",
      "gtk",
    ],
    "",
  );
  assert!(
    saved.status.success(),
    "{}",
    String::from_utf8_lossy(&saved.stderr)
  );

  let launched = sandbox.run(&sandbox.tools_path(), &["password-generator"], "");
  assert!(
    launched.status.success(),
    "{}",
    String::from_utf8_lossy(&launched.stderr)
  );
  assert_eq!(
    String::from_utf8_lossy(&launched.stdout),
    "[--gtk]\nstdin=\n"
  );
}

#[test]
fn application_interface_is_respected_in_both_window_modes() {
  let sandbox = Sandbox::new("application-interface");
  sandbox.fake(&sandbox.commands(), "emoji-picker");
  let config_home = sandbox.root.join("config");
  let config = config_home.join("argvus/config");
  fs::create_dir_all(&config).unwrap();
  let run = |arguments: &[&str]| {
    let mut command = sandbox.command(&sandbox.tools_path(), arguments);
    command.env("ARGVUS_CONFIG_HOME", &config_home);
    let output = finish(command, "");
    assert!(output.status.success(), "{:?}", output);
    text(&output.stdout)
  };
  for layout in ["tile", "floating"] {
    fs::write(
      config.join("hyprland.json"),
      format!(r#"{{"window_mode":"{layout}"}}"#),
    )
    .unwrap();
    for interface in ["gui", "tui"] {
      fs::write(
        config.join("appearance.json"),
        format!(r#"{{"application_interfaces":{{"emoji_picker":"{interface}"}}}}"#),
      )
      .unwrap();
      let expected = if interface == "tui" {
        "[--tui]\nstdin="
      } else {
        "stdin="
      };
      assert_eq!(run(&["emoji-picker"]), expected);
      assert_eq!(run(&["emoji-picker", "--tui"]), "[--tui]\nstdin=");
      assert_eq!(run(&["emoji-picker", "--gui"]), "stdin=");
    }
  }
}
