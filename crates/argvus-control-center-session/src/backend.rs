//! Isolated integration with system tools and APIs of the Session page.
use crate::{
  journal::{self, JournalEntry},
  model::{AutostartEntry, Component, ComponentStatus, DiagnosticsEntry, manifest},
};
use argvus_control_center_core::process::BoundedCommand as _;
use argvus_control_center_core::{
  paths::{config_home, system_config_root},
  process::{ProcessRequest, ProcessRunner, SystemProcessRunner},
  sanitize::terminal_text,
};
use argvus_i18n::{Lang, tr};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn list_components(lang: Lang) -> Vec<Component> {
  let mut components = manifest(lang);
  let units: Vec<String> = components
    .iter()
    .filter_map(|component| component.unit.clone())
    .collect();
  let states = unit_states(&units);
  let running = running_processes(Path::new("/proc"));
  for component in &mut components {
    let (unit_status, unit_pid) = component
      .unit
      .as_ref()
      .and_then(|unit| states.get(unit).copied())
      .unwrap_or_default();
    let (process_status, process_pid) = process_state(&component.process, &running);
    component.status = unit_status
      .or(process_status)
      .unwrap_or(ComponentStatus::Stopped);
    component.pid = unit_pid.or(process_pid);
  }
  components
}

type UnitState = (Option<ComponentStatus>, Option<u32>);

/// Asks systemd for all the units in one call.
fn unit_states(units: &[String]) -> HashMap<String, UnitState> {
  let request = units.iter().fold(
    ProcessRequest::new("systemctl")
      .arg("--user")
      .arg("show")
      .arg("--property=ActiveState,MainPID"),
    |request, unit| request.arg(unit.as_str()),
  );
  let Ok(out) = SystemProcessRunner.run(&request) else {
    return HashMap::new();
  };
  let states = parse_unit_states(&String::from_utf8_lossy(&out.stdout));
  units.iter().cloned().zip(states).collect()
}

/// One state for each block of the answer, which follows the order asked.
fn parse_unit_states(output: &str) -> Vec<UnitState> {
  output
    .trim()
    .split("\n\n")
    .map(|block| {
      let value = |name: &str| {
        block
          .lines()
          .filter_map(|line| line.split_once('='))
          .find_map(|(key, value)| (key == name).then_some(value.trim()))
      };
      let status = match value("ActiveState") {
        Some("active") => Some(ComponentStatus::Running),
        Some("failed") => Some(ComponentStatus::Failed),
        _ => None,
      };
      let pid = value("MainPID")
        .and_then(|pid| pid.parse().ok())
        .filter(|&pid| pid != 0);
      (status, pid)
    })
    .collect()
}

/// Lowest PID of each running program, by the name of its executable.
type ProcessNames = HashMap<String, u32>;

/// Reads `/proc` once for all components.
fn running_processes(proc: &Path) -> ProcessNames {
  let mut names = ProcessNames::new();
  let entries = fs::read_dir(proc).into_iter().flatten().flatten();
  for entry in entries {
    let file_name = entry.file_name();
    let Some(pid) = file_name
      .to_str()
      .and_then(|value| value.parse::<u32>().ok())
    else {
      continue;
    };
    let Ok(comm) = fs::read_to_string(entry.path().join("comm")) else {
      continue;
    };
    // The kernel cuts `comm` at 15 characters; the command line is complete.
    let cmdline = fs::read_to_string(entry.path().join("cmdline")).unwrap_or_default();
    let program = cmdline.split('\0').next().unwrap_or_default();
    for name in [executable_name(comm.trim()), executable_name(program)] {
      if !name.is_empty() {
        names
          .entry(name)
          .and_modify(|current| *current = pid.min(*current))
          .or_insert(pid);
      }
    }
  }
  names
}

fn process_state(
  aliases: &[String],
  running: &ProcessNames,
) -> (Option<ComponentStatus>, Option<u32>) {
  match aliases.iter().find_map(|alias| running.get(alias)) {
    Some(pid) => (Some(ComponentStatus::Running), Some(*pid)),
    None => (None, None),
  }
}

fn executable_name(value: &str) -> String {
  Path::new(value)
    .file_name()
    .map(|name| name.to_string_lossy().into_owned())
    .unwrap_or_default()
}

const AUTOSTART_SYSTEM_CANDIDATES: [&str; 2] = ["/etc/xdg/autostart", "/usr/share/autostart"];

pub fn autostart_dir() -> PathBuf {
  config_home().join("autostart")
}

fn desktop_files(dir: &Path) -> Vec<PathBuf> {
  let Ok(entries) = fs::read_dir(dir) else {
    return Vec::new();
  };
  entries
    .flatten()
    .map(|entry| entry.path())
    .filter(|path| {
      path
        .extension()
        .is_some_and(|extension| extension == "desktop")
    })
    .collect()
}

pub fn autostart_entries() -> Vec<AutostartEntry> {
  let user_dir = autostart_dir();
  let mut entries: Vec<AutostartEntry> = Vec::new();
  let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
  for path in desktop_files(&user_dir) {
    let id = file_stem(&path);
    if let Some(entry) = parse_desktop(&id, &path, false) {
      entries.push(entry);
      seen.insert(id);
    }
  }
  for candidate in AUTOSTART_SYSTEM_CANDIDATES {
    let dir = system_config_root().join("applications/autostart");
    let _ = dir;
    let system_dir = PathBuf::from(candidate);
    for path in desktop_files(&system_dir) {
      let id = file_stem(&path);
      if seen.contains(&id) {
        continue;
      }
      if let Some(entry) = parse_desktop(&id, &path, true) {
        entries.push(entry);
        seen.insert(id);
      }
    }
  }
  entries.sort_by_key(|left| left.name.to_lowercase());
  entries
}

fn file_stem(path: &Path) -> String {
  path
    .file_stem()
    .map(|name| name.to_string_lossy().into_owned())
    .unwrap_or_default()
}

fn parse_desktop(id: &str, path: &Path, from_system: bool) -> Option<AutostartEntry> {
  let content = fs::read_to_string(path).ok()?;
  let mut name = id.to_string();
  let mut command = String::new();
  let mut hidden = false;
  let mut gtk_enabled: Option<bool> = None;
  let mut in_entry = false;
  for line in content.lines() {
    let line = line.trim();
    if line.starts_with('[') {
      in_entry = line == "[Desktop Entry]";
      continue;
    }
    if !in_entry {
      continue;
    }
    if line.starts_with('#') || line.is_empty() {
      continue;
    }
    let Some((key, value)) = line.split_once('=') else {
      continue;
    };
    match key {
      "Name" => name = value.to_string(),
      "Exec" => command = value.to_string(),
      "Hidden" => hidden = value.eq_ignore_ascii_case("true"),
      key if is_gnome_enabled_key(key) => gtk_enabled = Some(value.eq_ignore_ascii_case("true")),
      _ => {}
    }
  }
  // The session starts only the entries of the user's own directory, so a
  // system entry is off until the user turns it on, which copies it there.
  let enabled = !from_system && !hidden && gtk_enabled.unwrap_or(true);
  Some(AutostartEntry {
    id: id.into(),
    name,
    command,
    from_system,
    enabled,
    path: path.to_string_lossy().into_owned(),
  })
}

/// The key is `X-GNOME-Autostart-enabled`. Older ARGVUS versions wrote it with
/// a capital `E`, so both spellings are read.
fn is_gnome_enabled_key(key: &str) -> bool {
  key.eq_ignore_ascii_case("X-GNOME-Autostart-enabled")
}

/// Toggles an autostart entry. User entries are edited in place; system
/// entries are shadowed by a user copy (the XDG shadowing rule), so disabling
/// an entry from `/etc/xdg/autostart` never edits system files.
pub fn set_autostart(entry_id: &str, enabled: bool) -> Result<(), String> {
  let system_dirs: Vec<PathBuf> = AUTOSTART_SYSTEM_CANDIDATES
    .iter()
    .map(PathBuf::from)
    .collect();
  set_autostart_at(entry_id, enabled, &autostart_dir(), &system_dirs)
}

fn set_autostart_at(
  entry_id: &str,
  enabled: bool,
  user_dir: &Path,
  system_dirs: &[PathBuf],
) -> Result<(), String> {
  let entry_id = entry_id.strip_suffix(".desktop").unwrap_or(entry_id);
  validate_autostart_id(entry_id)?;
  fs::create_dir_all(user_dir).map_err(|error| error.to_string())?;
  let user_path = user_dir.join(format!("{entry_id}.desktop"));
  let source = if user_path.exists() {
    user_path.clone()
  } else {
    find_system_autostart(entry_id, system_dirs).ok_or_else(|| {
      argvus_control_center_core::i18n::label_with(
        "control_center.session_autostart_missing",
        "name",
        entry_id,
      )
    })?
  };
  let original = fs::read_to_string(&source).map_err(|error| error.to_string())?;
  let updated = rewrite_desktop_flags(&original, enabled);
  let tmp = user_path.with_extension("tmp");
  fs::write(&tmp, updated).map_err(|error| error.to_string())?;
  fs::rename(&tmp, &user_path).map_err(|error| error.to_string())?;
  Ok(())
}

fn find_system_autostart(entry_id: &str, system_dirs: &[PathBuf]) -> Option<PathBuf> {
  let target = format!("{entry_id}.desktop");
  system_dirs.iter().find_map(|dir| {
    let path = dir.join(&target);
    path.exists().then_some(path)
  })
}

fn validate_autostart_id(entry_id: &str) -> Result<(), String> {
  if !entry_id.is_empty()
    && !entry_id.contains(['/', '\\'])
    && !matches!(entry_id, "." | "..")
    && entry_id.len() <= 128
    && entry_id
      .chars()
      .all(|character| !character.is_control() && !character.is_whitespace())
  {
    Ok(())
  } else {
    Err("invalid autostart id".into())
  }
}

fn rewrite_desktop_flags(content: &str, enabled: bool) -> String {
  let hidden = if enabled { "false" } else { "true" };
  let mut in_entry = false;
  let mut has_hidden = false;
  let mut rewritten = String::new();
  for line in content.lines() {
    let trimmed = line.trim();
    if trimmed.starts_with('[') {
      if in_entry && !has_hidden {
        rewritten.push_str(&format!("Hidden={hidden}\n"));
      }
      in_entry = trimmed == "[Desktop Entry]";
      has_hidden = false;
    }
    if in_entry && trimmed.starts_with("Hidden=") {
      rewritten.push_str(&format!("Hidden={hidden}\n"));
      has_hidden = true;
    } else if in_entry
      && trimmed
        .split_once('=')
        .is_some_and(|(key, _)| is_gnome_enabled_key(key))
    {
      rewritten.push_str(&format!("X-GNOME-Autostart-enabled={enabled}\n"));
    } else {
      rewritten.push_str(line);
      rewritten.push('\n');
    }
  }
  if in_entry && !has_hidden {
    rewritten.push_str(&format!("Hidden={hidden}\n"));
  }
  rewritten
}

pub fn diagnostics(components: &[Component], lang: Lang) -> Vec<DiagnosticsEntry> {
  let mut entries = Vec::new();
  let session_running = components
    .iter()
    .filter(|component| component.id == "argvus-session")
    .any(|component| component.status == ComponentStatus::Running);
  if session_running {
    entries.push(DiagnosticsEntry::good(
      tr(lang, "control_center.session_argvus"),
      tr(lang, "control_center.session_manager_running"),
    ));
  } else {
    entries.push(DiagnosticsEntry::bad(
      tr(lang, "control_center.session_argvus"),
      tr(lang, "control_center.session_manager_stopped"),
    ));
  }
  let systemd_user = user_manager_state(lang);
  entries.push(systemd_user);
  let essential = components.iter().filter(|component| component.essential);
  let missing_essential = essential
    .clone()
    .filter(|component| !component.status.running())
    .count();
  if missing_essential == 0 {
    entries.push(DiagnosticsEntry::good(
      tr(lang, "control_center.session_essential_components"),
      tr(lang, "control_center.session_essential_active"),
    ));
  } else {
    entries.push(DiagnosticsEntry::bad(
      tr(lang, "control_center.session_essential_components"),
      lang.tr_args(
        "control_center.session_essential_inactive",
        [("count", missing_essential.to_string())],
      ),
    ));
  }
  let failed = components
    .iter()
    .filter(|component| component.status == ComponentStatus::Failed);
  for component in failed {
    entries.push(DiagnosticsEntry::warning(
      lang.tr_args(
        "control_center.session_component_failed",
        [("name", &component.display_name)],
      ),
      lang.tr_args(
        "control_center.session_component_failed_detail",
        [(
          "pid",
          component
            .pid
            .map(|pid| pid.to_string())
            .unwrap_or_else(|| "—".into()),
        )],
      ),
    ));
  }
  if entries.len() < 4 {
    entries.push(DiagnosticsEntry::good(
      tr(lang, "control_center.session_environment"),
      tr(lang, "control_center.session_graphical_detected"),
    ));
  }
  entries
}

fn user_manager_state(lang: Lang) -> DiagnosticsEntry {
  let out = SystemProcessRunner.run(
    &ProcessRequest::new("systemctl")
      .arg("--user")
      .arg("is-system-running"),
  );
  let state = out
    .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
    .unwrap_or_default();
  user_manager_entry(&state, lang)
}

/// Describes the state printed by `systemctl is-system-running`. Its exit code
/// is not used: it is 0 only for `running`, although a `degraded` manager (one
/// failed unit) works.
fn user_manager_entry(state: &str, lang: Lang) -> DiagnosticsEntry {
  match state {
    "running" => DiagnosticsEntry::good(
      "systemd --user",
      tr(lang, "control_center.session_systemd_running"),
    ),
    "" | "offline" | "unknown" => DiagnosticsEntry::bad(
      "systemd --user",
      tr(lang, "control_center.session_systemd_unavailable"),
    ),
    _ => DiagnosticsEntry::warning(
      "systemd --user",
      lang.tr_args(
        "control_center.session_systemd_state",
        [("state", terminal_text(state))],
      ),
    ),
  }
}

/// Restarts a component through ARGVUS's session manager, falling back to the
/// systemd user unit when `argvus sessionctl` is unavailable or errors.
pub fn restart_component(id: &str) -> Result<(), String> {
  if !Component::valid_id(id) {
    return Err("invalid component id".into());
  }
  let commands = manifest(Lang::detect())
    .iter()
    .find(|component| component.id == id)
    .map(restart_commands)
    .unwrap_or_default();
  if commands
    .iter()
    .any(|command| run_user_command(command).is_ok())
  {
    return Ok(());
  }
  Err(argvus_control_center_core::i18n::label_with(
    "control_center.session_restart_failed",
    "name",
    id,
  ))
}

/// Commands that restart a component, in the order to try them.
fn restart_commands(component: &Component) -> Vec<Vec<String>> {
  let Some(name) = component.restart_name() else {
    return Vec::new();
  };
  let mut commands = vec![vec!["argvus", "sessionctl", "restart", name]];
  if let Some(unit) = &component.unit {
    commands.push(vec!["systemctl", "--user", "restart", unit]);
  }
  commands
    .into_iter()
    .map(|command| command.into_iter().map(String::from).collect())
    .collect()
}

fn run_user_command(command: &[String]) -> Result<(), String> {
  let status = argvus_control_center_core::process::command(&command[0])
    .args(&command[1..])
    .bounded_status()
    .map_err(|error| error.to_string())?;
  if status.success() {
    Ok(())
  } else {
    Err(format!("command exited with {status}"))
  }
}

pub fn logs(filter: Option<&str>, limit: u32) -> Result<Vec<JournalEntry>, String> {
  let mut request = ProcessRequest::new("journalctl")
    .arg("--user")
    .arg("--no-pager")
    .arg("--output=json")
    .arg("-n")
    .arg(limit.to_string());
  if let Some(unit) = filter {
    request = request.arg("-u").arg(unit);
  }
  let out = SystemProcessRunner
    .run(&request)
    .map_err(|error| error.to_string())?;
  if out.status.is_none_or(|status| status != 0) {
    return Err(
      terminal_text(&String::from_utf8_lossy(&out.stderr))
        .trim()
        .into(),
    );
  }
  Ok(
    String::from_utf8_lossy(&out.stdout)
      .lines()
      .filter_map(|line| journal::parse_line(line).ok())
      .collect(),
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_degraded_user_manager_is_a_warning_and_not_unavailable() {
    let kind = |state| {
      let entry = user_manager_entry(state, Lang::for_locale("en-US"));
      (entry.ok, entry.warn)
    };
    let warning = DiagnosticsEntry::warning("", "");
    let bad = DiagnosticsEntry::bad("", "");
    assert_eq!(kind("running"), (true, false));
    assert_eq!(kind("degraded"), (warning.ok, warning.warn));
    assert_ne!(kind("degraded"), (bad.ok, bad.warn));
    assert!(
      user_manager_entry("degraded", Lang::for_locale("en-US"))
        .detail
        .contains("degraded")
    );
    for state in ["", "offline", "unknown"] {
      assert_eq!(kind(state), (bad.ok, bad.warn), "{state}");
    }
  }

  #[test]
  fn unit_states_follow_the_order_asked() {
    let output = "MainPID=42\nActiveState=active\n\nActiveState=active\n\n\
      MainPID=0\nActiveState=inactive\n\nMainPID=0\nActiveState=failed\n";
    assert_eq!(
      parse_unit_states(output),
      [
        (Some(ComponentStatus::Running), Some(42)),
        (Some(ComponentStatus::Running), None),
        (None, None),
        (Some(ComponentStatus::Failed), None),
      ]
    );
  }

  #[test]
  fn a_restart_uses_the_names_of_the_session_manager() {
    let commands = |id: &str| {
      let components = manifest(Lang::for_locale("en-US"));
      let component = components.iter().find(|component| component.id == id);
      restart_commands(component.unwrap())
    };
    assert_eq!(
      commands("notification"),
      [
        vec!["argvus", "sessionctl", "restart", "dunst"],
        vec!["systemctl", "--user", "restart", "argvus-dunst.service"],
      ]
    );
    assert_eq!(commands("hyprpaper").len(), 1);
    // Restarting the session would close the window that asked for it.
    assert!(commands("argvus-session").is_empty());
  }

  #[test]
  fn processes_are_found_by_executable_name_with_the_lowest_pid() {
    let proc = tempfile::tempdir().unwrap();
    for (pid, comm, cmdline) in [
      ("30", "dunst\n", "/usr/bin/dunst\0-conf\0"),
      ("12", "dunst\n", "dunst\0"),
      (
        "40",
        "polkit-kde-auth\n",
        "/usr/lib/polkit-kde-authentication-agent\0",
      ),
      ("50", "taskbar-cmd\n", "/usr/bin/taskbar-cmd\0"),
      ("60", "kthreadd\n", ""),
      ("self", "dunst\n", "dunst\0"),
    ] {
      let directory = proc.path().join(pid);
      fs::create_dir(&directory).unwrap();
      fs::write(directory.join("comm"), comm).unwrap();
      fs::write(directory.join("cmdline"), cmdline).unwrap();
    }
    let running = running_processes(proc.path());
    let pid = |aliases: &[&str]| {
      let aliases: Vec<String> = aliases.iter().map(|alias| alias.to_string()).collect();
      process_state(&aliases, &running).1
    };
    assert_eq!(pid(&["dunst"]), Some(12));
    assert_eq!(pid(&["mako", "dunst"]), Some(12));
    assert_eq!(pid(&["polkit-kde-authentication-agent"]), Some(40));
    assert_eq!(pid(&["taskbar"]), None);
    assert_eq!(pid(&[]), None);
  }

  #[test]
  fn rewrites_desktop_hidden_flag() {
    let content = "[Desktop Entry]\nName=Foo\nExec=foo --bar\nHidden=false\n";
    let disabled = rewrite_desktop_flags(content, false);
    assert!(disabled.contains("Hidden=true"), "{disabled}");
    let enabled = rewrite_desktop_flags(content, true);
    assert!(enabled.contains("Hidden=false"), "{enabled}");
  }

  #[test]
  fn appends_hidden_when_absent() {
    let content = "[Desktop Entry]\nName=Foo\nExec=foo\ndefault=True\n";
    assert!(rewrite_desktop_flags(content, false).contains("Hidden=true"));
  }

  #[test]
  fn autostart_ids_are_validated() {
    assert!(validate_autostart_id("foo-bar").is_ok());
    assert!(validate_autostart_id("").is_err());
    assert!(validate_autostart_id("bad id").is_err());
  }

  #[test]
  fn parses_desktop_entries() {
    let dir = std::env::temp_dir().join(format!("argvus-autostart-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("demo.desktop");
    fs::write(
      &path,
      "[Desktop Entry]\nName=Demo\nExec=demo --hidden\nHidden=false\n",
    )
    .unwrap();
    let entry = parse_desktop("demo", &path, false).unwrap();
    assert_eq!(entry.name, "Demo");
    assert!(entry.enabled);
    // The session never starts an entry straight from the system directory.
    assert!(!parse_desktop("demo", &path, true).unwrap().enabled);
    let _ = fs::remove_dir_all(&dir);
  }

  #[test]
  fn desktops_hidden_true_disables() {
    let dir = std::env::temp_dir().join(format!("argvus-autostart-2-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("demo.desktop");
    fs::write(&path, "[Desktop Entry]\nHidden=true\n").unwrap();
    let entry = parse_desktop("demo", &path, true).unwrap();
    assert!(!entry.enabled);
    let _ = fs::remove_dir_all(&dir);
  }

  #[test]
  fn the_gnome_key_is_read_in_both_spellings_and_written_in_the_right_one() {
    let dir = std::env::temp_dir().join(format!("argvus-autostart-4-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("demo.desktop");
    for key in ["X-GNOME-Autostart-enabled", "X-GNOME-Autostart-Enabled"] {
      let content = format!("[Desktop Entry]\nExec=demo\n{key}=false\n");
      fs::write(&path, &content).unwrap();
      assert!(!parse_desktop("demo", &path, false).unwrap().enabled);
      assert_eq!(
        rewrite_desktop_flags(&content, true),
        "[Desktop Entry]\nExec=demo\nX-GNOME-Autostart-enabled=true\nHidden=false\n"
      );
    }
    fs::remove_dir_all(&dir).unwrap();
  }

  #[test]
  fn git_shadowing_prefers_user_entry() {
    let dir = std::env::temp_dir().join(format!("argvus-autostart-3-{}", std::process::id()));
    fs::create_dir_all(dir.join("user")).unwrap();
    fs::write(dir.join("user/a.desktop"), "Name=User\nHidden=false\n").unwrap();
    let entries = [parse_desktop("a", &dir.join("user/a.desktop"), false).unwrap()];
    assert_eq!(entries.len(), 1);
    assert!(!entries[0].from_system);
    let _ = fs::remove_dir_all(&dir);
  }
  #[test]
  fn desktop_actions_do_not_override_main_entry_or_receive_hidden() {
    let dir = PathBuf::from("/tmp/argvus").join(format!("desktop-groups-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("foo.desktop");
    let content = "[Desktop Entry]\nName=Main\nExec=main\n[Desktop Action Extra]\nName=Extra\nExec=extra\nHidden=false\n";
    fs::write(&path, content).unwrap();
    let entry = parse_desktop("foo.desktop", &path, false).unwrap();
    assert_eq!(entry.name, "Main");
    assert_eq!(entry.command, "main");
    assert_eq!(
      rewrite_desktop_flags(content, false),
      "[Desktop Entry]\nName=Main\nExec=main\nHidden=true\n[Desktop Action Extra]\nName=Extra\nExec=extra\nHidden=false\n"
    );
    fs::remove_dir_all(dir).unwrap();
  }

  #[test]
  fn autostart_filename_produces_single_desktop_suffix() {
    assert_eq!(file_stem(Path::new("foo.desktop")), "foo");
  }
  #[test]
  fn toggles_real_desktop_ids_for_user_and_system_entries() {
    let dir = PathBuf::from("/tmp/argvus").join(format!("desktop-toggle-{}", std::process::id()));
    let user = dir.join("user");
    let system = dir.join("system");
    fs::create_dir_all(&user).unwrap();
    fs::create_dir_all(&system).unwrap();
    let original = "[Desktop Entry]\nName=Main\nExec=main\nX-GNOME-Autostart-Enabled=true\n[Desktop Action Extra]\nName=Extra\nExec=extra\nHidden=false\n";
    for from_system in [false, true] {
      let name = if from_system {
        "system.desktop"
      } else {
        "user.desktop"
      };
      let source = if from_system { &system } else { &user }.join(name);
      fs::write(&source, original).unwrap();
      let id = file_stem(&source);
      for requested in [name, id.as_str()] {
        set_autostart_at(requested, false, &user, std::slice::from_ref(&system)).unwrap();
        let entry = parse_desktop(&id, &user.join(name), false).unwrap();
        assert!(!entry.enabled);
        assert_eq!(entry.name, "Main");
        assert_eq!(entry.command, "main");
        set_autostart_at(requested, true, &user, std::slice::from_ref(&system)).unwrap();
        assert!(parse_desktop(&id, &user.join(name), false).unwrap().enabled);
        assert!(!user.join(format!("{name}.desktop")).exists());
      }
      if from_system {
        assert_eq!(fs::read_to_string(source).unwrap(), original);
      }
    }
    fs::remove_dir_all(dir).unwrap();
  }
}
