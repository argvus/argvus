//! Locale discovery and configuration of the Settings pages.
use argvus_control_center_core::process::BoundedCommand as _;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use argvus_control_center_core::capabilities::resolve_executable;
use argvus_control_center_core::process::{ProcessOutput, ProcessRequest, ProcessRunner};

use crate::error::SettingsError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Distro {
  pub id: String,
  pub pretty_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleEntry {
  pub locale: String,
  pub encoding: String,
  pub enabled: bool,
  pub line_index: usize,
}

pub fn distro() -> Distro {
  parse_os_release(&fs::read_to_string("/etc/os-release").unwrap_or_default())
}

pub fn parse_os_release(contents: &str) -> Distro {
  let mut id = String::new();
  let mut pretty_name = String::new();
  for line in contents.lines() {
    let Some((key, value)) = line.split_once('=') else {
      continue;
    };
    let value = value.trim_matches('"').to_string();
    match key {
      "ID" => id = value,
      "PRETTY_NAME" => pretty_name = value,
      _ => {}
    }
  }
  Distro { id, pretty_name }
}

pub fn current_lang() -> String {
  argvus_i18n::user_regional_locale()
}

pub fn generated_locales() -> Vec<String> {
  command_stdout("locale", &["-a"])
    .unwrap_or_default()
    .lines()
    .map(str::trim)
    .filter(|line| !line.is_empty() && *line != "C" && *line != "POSIX")
    .map(normalize_locale)
    .collect::<BTreeSet<_>>()
    .into_iter()
    .collect()
}

pub fn locale_gen_entries(path: &Path) -> Result<Vec<LocaleEntry>, SettingsError> {
  let contents = fs::read_to_string(path)
    .map_err(|error| SettingsError::System(format!("{}: {error}", path.display())))?;
  Ok(parse_locale_gen(&contents))
}

pub fn parse_locale_gen(contents: &str) -> Vec<LocaleEntry> {
  contents
    .lines()
    .enumerate()
    .filter_map(|(line_index, line)| parse_locale_gen_line(line, line_index))
    .collect()
}

fn parse_locale_gen_line(line: &str, line_index: usize) -> Option<LocaleEntry> {
  let trimmed = line.trim_start();
  let (enabled, body) = if let Some(rest) = trimmed.strip_prefix('#') {
    (false, rest.trim_start())
  } else {
    (true, trimmed)
  };
  if body.is_empty() || body.starts_with('#') {
    return None;
  }
  let mut parts = body.split_whitespace();
  let locale = parts.next()?;
  let encoding = parts.next()?;
  if parts.next().is_some() || !is_locale_name(locale) || !is_encoding_name(encoding) {
    return None;
  }
  Some(LocaleEntry {
    locale: locale.to_string(),
    encoding: encoding.to_string(),
    enabled,
    line_index,
  })
}

pub fn apply_locale_gen(contents: &str, selected: &BTreeSet<String>) -> String {
  let mut lines: Vec<String> = contents.lines().map(str::to_string).collect();
  for entry in parse_locale_gen(contents) {
    let should_enable = selected.contains(&format!("{} {}", entry.locale, entry.encoding));
    if should_enable == entry.enabled {
      continue;
    }
    let line = &mut lines[entry.line_index];
    if should_enable {
      if let Some(pos) = line.find('#') {
        let after_hash = &line[pos + 1..];
        if after_hash.trim_start().starts_with(&entry.locale) {
          let spaces = after_hash.len() - after_hash.trim_start().len();
          line.replace_range(pos..pos + 1 + spaces, "");
        }
      }
    } else if let Some(pos) = line.find(&entry.locale) {
      line.insert(pos, '#');
    }
  }
  let mut output = lines.join("\n");
  if contents.ends_with('\n') {
    output.push('\n');
  }
  output
}

#[derive(Debug, thiserror::Error)]
pub enum UserLocaleError {
  #[error("locale is invalid or not generated: {0}")]
  NotGenerated(String),
  #[error("application language is not installed: {0}")]
  NotInstalled(String),
  #[error("cannot locate user locale configuration")]
  MissingConfigPath,
  #[error("could not save user locale: {0}")]
  Write(#[from] std::io::Error),
}

pub fn set_lang(locale: &str, generated: &[String]) -> Result<(), UserLocaleError> {
  let path = argvus_i18n::config_path().ok_or(UserLocaleError::MissingConfigPath)?;
  save_user_language(&path, locale, generated)
}

pub fn set_application_language(locale: &str) -> Result<(), UserLocaleError> {
  let installed = argvus_i18n::installed_locales()
    .into_iter()
    .map(|info| info.locale)
    .collect::<Vec<_>>();
  let path = argvus_i18n::config_path().ok_or(UserLocaleError::MissingConfigPath)?;
  save_application_language(&path, locale, &installed)
}

pub fn restart_active_screen_reader() -> std::io::Result<()> {
  const UNIT: &str = "argvus-screen-reader.service";
  let active = argvus_control_center_core::process::command("systemctl")
    .args(["--user", "is-active", "--quiet", UNIT])
    .stdin(Stdio::null())
    .bounded_output()?;
  if !active.status.success() {
    return Ok(());
  }
  let output = argvus_control_center_core::process::command("systemctl")
    .args(["--user", "try-restart", UNIT])
    .stdin(Stdio::null())
    .bounded_output()?;
  if output.status.success() {
    return Ok(());
  }
  let detail = String::from_utf8_lossy(&output.stderr);
  Err(std::io::Error::other(format!(
    "systemctl {}: {}",
    output.status,
    detail.trim()
  )))
}

/// How long one helper of [`refresh_file_manager_language`] may run.
const LANGUAGE_HELPER_TIMEOUT: Duration = Duration::from_secs(5);

/// Moves Nautilus to the language just saved in `locale.conf`.
///
/// An application takes its language from the environment of the process
/// that starts it. The new gettext variables therefore go to the user's
/// D-Bus activation and systemd environment (D-Bus activation and services)
/// and to Hyprland (key bindings and `exec`). The launcher adds them itself
/// when it opens an application. A running Nautilus then quits
/// (`nautilus -q`), and its next window opens in the new language. Nothing is
/// quit when Nautilus is not installed or not running.
pub fn refresh_file_manager_language(runner: &dyn ProcessRunner) -> Result<(), String> {
  let environment = argvus_i18n::user_gettext_environment();
  update_activation_environment(runner, &environment)?;
  if let Err(error) = update_compositor_environment(runner, &environment) {
    argvus_control_center_core::diagnostics::error(&format!(
      "could not update the Hyprland environment: {error}"
    ));
  }
  if resolve_executable("nautilus").is_some() && process_running("nautilus") {
    // `nautilus -q` asks the running instance to quit and exits with 255 even
    // when it did, so only a failure to run it is reported.
    run_helper(runner, ProcessRequest::new("nautilus").arg("-q"))?;
  }
  Ok(())
}

fn update_activation_environment(
  runner: &dyn ProcessRunner,
  environment: &[(String, String)],
) -> Result<(), String> {
  let assignments = environment
    .iter()
    .map(|(name, value)| format!("{name}={value}"));
  // The D-Bus helper also updates systemd with --systemd; without it the
  // systemd manager still provides the environment to D-Bus activation.
  let request = if resolve_executable("dbus-update-activation-environment").is_some() {
    ProcessRequest::new("dbus-update-activation-environment").arg("--systemd")
  } else {
    ProcessRequest::new("systemctl")
      .arg("--user")
      .arg("set-environment")
  };
  let request = assignments.fold(request, ProcessRequest::arg);
  let program = request.program.clone();
  let output = run_helper(runner, request)?;
  if output.status != Some(0) {
    let detail = String::from_utf8_lossy(&output.stderr);
    return Err(format!(
      "{program} exited with {:?}: {}",
      output.status,
      detail.trim()
    ));
  }
  Ok(())
}

/// Sets the variables in the running Hyprland with `hl.env`, so the
/// applications it starts from now on receive them. Hyprland 0.57 has no
/// `hyprctl setenv`; `hyprctl eval` runs the Lua call. Without a Hyprland
/// session there is nothing to update.
fn update_compositor_environment(
  runner: &dyn ProcessRunner,
  environment: &[(String, String)],
) -> Result<(), String> {
  if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none()
    || resolve_executable("hyprctl").is_none()
  {
    return Ok(());
  }
  let output = run_helper(
    runner,
    ProcessRequest::new("hyprctl")
      .arg("eval")
      .arg(compositor_environment_script(environment)),
  )?;
  let reply = String::from_utf8_lossy(&output.stdout);
  if output.status != Some(0) || reply.trim() != "ok" {
    return Err(format!("hyprctl eval: {}", reply.trim()));
  }
  Ok(())
}

/// One `hl.env("NAME", "value")` call per variable, with Lua string escapes.
fn compositor_environment_script(environment: &[(String, String)]) -> String {
  let quote = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
  environment
    .iter()
    .map(|(name, value)| format!("hl.env(\"{}\", \"{}\")", quote(name), quote(value)))
    .collect::<Vec<_>>()
    .join("\n")
}

/// Runs one helper with a deadline. A helper that cannot start or does not
/// finish in time is an error; its exit status is left to the caller.
fn run_helper(
  runner: &dyn ProcessRunner,
  request: ProcessRequest,
) -> Result<ProcessOutput, String> {
  let program = request.program.clone();
  let output = runner
    .run(&request.timeout(LANGUAGE_HELPER_TIMEOUT))
    .map_err(|error| format!("{program}: {error}"))?;
  if output.timed_out {
    return Err(format!("{program} timed out"));
  }
  Ok(output)
}

/// Whether a process named `name` runs as the current user.
fn process_running(name: &str) -> bool {
  use std::os::unix::fs::MetadataExt;
  let Ok(own) = fs::metadata("/proc/self") else {
    return false;
  };
  let Ok(entries) = fs::read_dir("/proc") else {
    return false;
  };
  entries.flatten().any(|entry| {
    entry
      .file_name()
      .to_str()
      .is_some_and(|pid| pid.bytes().all(|byte| byte.is_ascii_digit()))
      && entry
        .metadata()
        .is_ok_and(|metadata| metadata.uid() == own.uid())
      && fs::read_to_string(entry.path().join("comm")).is_ok_and(|comm| comm.trim_end() == name)
  })
}

pub fn restart_control_panel() -> std::io::Result<()> {
  let active = argvus_control_center_core::process::command("systemctl")
    .args(["--user", "is-active", "--quiet", "argvus-shell.service"])
    .stdin(Stdio::null())
    .bounded_output()?;
  if !active.status.success() {
    return Ok(());
  }

  let system_config =
    std::env::var("ARGVUS_SYSTEM_CONFIG").unwrap_or_else(|_| "/usr/share/argvus".to_owned());
  let shell = format!("{system_config}/shell/qml/shell.qml");
  let output = argvus_control_center_core::process::command("qs")
    .args(["-p", &shell, "ipc", "call", "sidebar", "reloadLocale"])
    .stdin(Stdio::null())
    .bounded_output()?;
  if output.status.success() {
    return Ok(());
  }

  let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
  Err(std::io::Error::other(if message.is_empty() {
    format!("qs exited with {}", output.status)
  } else {
    message
  }))
}

fn save_user_language(
  path: &Path,
  locale: &str,
  generated: &[String],
) -> Result<(), UserLocaleError> {
  if !is_locale_name(locale) || !generated.iter().any(|candidate| candidate == locale) {
    return Err(UserLocaleError::NotGenerated(locale.to_owned()));
  }
  write_user_locale(path, locale)?;
  Ok(())
}

fn save_application_language(
  path: &Path,
  locale: &str,
  installed: &[String],
) -> Result<(), UserLocaleError> {
  if !installed.iter().any(|candidate| candidate == locale) {
    return Err(UserLocaleError::NotInstalled(locale.to_owned()));
  }
  write_user_setting(path, "ARGVUS_LANGUAGE", locale)?;
  Ok(())
}

fn write_user_locale(path: &Path, locale: &str) -> std::io::Result<()> {
  write_user_setting(path, "LANG", locale)
}

fn write_user_setting(path: &Path, key: &str, value: &str) -> std::io::Result<()> {
  use std::io::Write;
  use std::os::unix::fs::OpenOptionsExt;
  let previous = match fs::read_to_string(path) {
    Ok(value) => value,
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
    Err(error) => return Err(error),
  };
  let mut lines: Vec<&str> = previous
    .lines()
    .filter(|line| {
      line
        .trim_start()
        .split_once('=')
        .is_none_or(|(existing, _)| existing.trim() != key)
    })
    .collect();
  let setting = format!("{key}={value}");
  lines.push(&setting);
  let parent = path
    .parent()
    .ok_or_else(|| std::io::Error::other("missing parent"))?;
  fs::create_dir_all(parent)?;
  let temporary = path.with_file_name(format!(".locale.conf.{}.tmp", std::process::id()));
  let result = (|| {
    let mut file = fs::OpenOptions::new()
      .write(true)
      .create_new(true)
      .mode(0o600)
      .open(&temporary)?;
    file.write_all((lines.join("\n") + "\n").as_bytes())?;
    file.sync_all()?;
    fs::rename(&temporary, path)
  })();
  if result.is_err() {
    let _ = fs::remove_file(temporary);
  }
  result
}

pub fn set_system_locales(
  entries: &[LocaleEntry],
  selected: &BTreeSet<String>,
) -> Result<(), SettingsError> {
  let valid: BTreeSet<String> = entries
    .iter()
    .map(|entry| format!("{} {}", entry.locale, entry.encoding))
    .collect();
  if selected.iter().any(|value| !valid.contains(value)) {
    return Err(SettingsError::System(
      "selected locale is not present in /etc/locale.gen".to_string(),
    ));
  }
  let mut args = vec!["locale".to_string(), "set-generated".to_string()];
  args.extend(selected.iter().cloned());
  let refs: Vec<&str> = args.iter().map(String::as_str).collect();
  super::privileged::run(&refs).map(|_| ())
}

pub fn encoding_from_locale(locale: &str) -> String {
  locale
    .rsplit_once('.')
    .map(|(_, encoding)| encoding.to_string())
    .unwrap_or_else(|| "UTF-8".to_string())
}

fn normalize_locale(value: &str) -> String {
  if let Some((base, encoding)) = value.rsplit_once('.') {
    format!(
      "{base}.{}",
      encoding.to_ascii_uppercase().replace("UTF8", "UTF-8")
    )
  } else {
    value.to_string()
  }
}

pub fn is_locale_name(value: &str) -> bool {
  !value.is_empty()
    && value
      .bytes()
      .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'@' | b'-'))
}

pub fn is_encoding_name(value: &str) -> bool {
  !value.is_empty()
    && value
      .bytes()
      .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn command_stdout(command: &str, args: &[&str]) -> Option<String> {
  let output = argvus_control_center_core::process::command(command)
    .args(args)
    .stdin(Stdio::null())
    .bounded_output()
    .ok()?;
  output
    .status
    .success()
    .then(|| String::from_utf8_lossy(&output.stdout).to_string())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_os_release() {
    let distro = parse_os_release("ID=arch\nPRETTY_NAME=\"Arch Linux\"\n");
    assert_eq!(distro.id, "arch");
    assert_eq!(distro.pretty_name, "Arch Linux");
  }

  #[test]
  fn parses_locale_gen_and_preserves_comments() {
    let entries = parse_locale_gen("# comment\n#en_US.UTF-8 UTF-8\nde_DE.UTF-8 UTF-8\n\n");
    assert_eq!(entries.len(), 2);
    assert!(!entries[0].enabled);
    assert!(entries[1].enabled);
  }

  #[test]
  fn toggles_only_locale_lines() {
    let input = "# Header\n#en_US.UTF-8 UTF-8\nde_DE.UTF-8 UTF-8\n";
    let selected = BTreeSet::from(["en_US.UTF-8 UTF-8".to_string()]);
    let output = apply_locale_gen(input, &selected);
    assert!(output.contains("# Header"));
    assert!(output.contains("en_US.UTF-8 UTF-8"));
    assert!(output.contains("#de_DE.UTF-8 UTF-8"));
  }
}

#[cfg(test)]
mod user_locale_tests {
  use super::*;
  #[test]
  fn changing_one_profile_preserves_other_profiles_and_regional_settings() {
    let directory = tempfile::tempdir().unwrap();
    let first = directory.path().join("first/locale.conf");
    let second = directory.path().join("second/locale.conf");
    write_user_locale(&first, "en_US.UTF-8").unwrap();
    write_user_locale(&second, "en_US.UTF-8").unwrap();
    fs::write(
      &first,
      "# user preference\nLANG=en_US.UTF-8\nLC_TIME=en_GB.UTF-8\n",
    )
    .unwrap();
    write_user_locale(&first, "pt_BR.UTF-8").unwrap();
    let value = fs::read_to_string(first).unwrap();
    assert!(value.contains("LANG=pt_BR.UTF-8"));
    assert!(value.contains("LC_TIME=en_GB.UTF-8"));
    assert!(value.contains("# user preference"));
    assert_eq!(fs::read_to_string(second).unwrap(), "LANG=en_US.UTF-8\n");
  }

  #[test]
  fn language_selection_writes_exact_lang() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("config/locale.conf");
    let locales = [
      "en_US.UTF-8",
      "pt_BR.UTF-8",
      "es_ES.UTF-8",
      "fr_FR.UTF-8",
      "it_IT.UTF-8",
      "de_DE.UTF-8",
      "ru_RU.UTF-8",
      "zh_CN.UTF-8",
      "ja_JP.UTF-8",
      "ko_KR.UTF-8",
    ];
    let generated = locales
      .iter()
      .map(|locale| (*locale).to_owned())
      .collect::<Vec<_>>();
    for locale in locales {
      save_user_language(&path, locale, &generated).unwrap();
      assert_eq!(
        fs::read_to_string(&path).unwrap(),
        format!("LANG={locale}\n")
      );
    }
  }

  #[test]
  fn invalid_or_unavailable_locale_does_not_write() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("locale.conf");
    for locale in ["xx_XX.UTF-8", "en_US.UTF-8\nLC_ALL=C"] {
      assert!(matches!(
        save_user_language(&path, locale, &["en_US.UTF-8".into()]),
        Err(UserLocaleError::NotGenerated(_))
      ));
      assert!(!path.exists());
    }
  }

  #[test]
  fn application_language_does_not_require_a_generated_system_locale() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("locale.conf");
    fs::write(&path, "LANG=pt_BR.UTF-8\nLC_TIME=de_DE.UTF-8\n").unwrap();
    save_application_language(&path, "ar", &["ar".into()]).unwrap();
    assert_eq!(
      fs::read_to_string(path).unwrap(),
      "LANG=pt_BR.UTF-8\nLC_TIME=de_DE.UTF-8\nARGVUS_LANGUAGE=ar\n"
    );
  }

  #[test]
  fn write_failure_preserves_other_files() {
    let directory = tempfile::tempdir().unwrap();
    let parent = directory.path().join("not-a-directory");
    fs::write(&parent, "keep me").unwrap();
    assert!(matches!(
      save_user_language(
        &parent.join("locale.conf"),
        "en_US.UTF-8",
        &["en_US.UTF-8".into()]
      ),
      Err(UserLocaleError::Write(_))
    ));
    assert_eq!(fs::read_to_string(parent).unwrap(), "keep me");
  }
}

#[cfg(test)]
mod language_environment_tests {
  use super::*;
  use argvus_control_center_core::process::ProcessError;
  use std::sync::Mutex;

  struct RecordingRunner {
    requests: Mutex<Vec<ProcessRequest>>,
    status: Option<i32>,
  }

  impl ProcessRunner for RecordingRunner {
    fn run(&self, request: &ProcessRequest) -> Result<ProcessOutput, ProcessError> {
      self.requests.lock().unwrap().push(request.clone());
      Ok(ProcessOutput {
        stdout: Vec::new(),
        stderr: b"failed".to_vec(),
        status: self.status,
        timed_out: false,
        cancelled: false,
      })
    }
  }

  fn session_language_environment(regional: &str, language: &str) -> Vec<(String, String)> {
    argvus_i18n::gettext_environment(regional, language)
  }

  #[test]
  fn hyprland_receives_one_escaped_env_call_per_variable() {
    let environment = vec![
      ("LANGUAGE".to_owned(), "pt_BR".to_owned()),
      ("ODD".to_owned(), "a\"b\\c".to_owned()),
    ];
    assert_eq!(
      compositor_environment_script(&environment),
      "hl.env(\"LANGUAGE\", \"pt_BR\")\nhl.env(\"ODD\", \"a\\\"b\\\\c\")"
    );
  }

  #[test]
  fn the_activation_environment_receives_every_variable_with_a_deadline() {
    let runner = RecordingRunner {
      requests: Mutex::new(Vec::new()),
      status: Some(0),
    };
    let environment = session_language_environment("en_US.UTF-8", "pt-BR");
    update_activation_environment(&runner, &environment).unwrap();
    let requests = runner.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert!(request.timeout.is_some());
    for assignment in [
      "LANG=en_US.UTF-8",
      "LC_MESSAGES=en_US.UTF-8",
      "LANGUAGE=pt_BR",
    ] {
      assert!(request.args.iter().any(|argument| argument == assignment));
    }
  }

  #[test]
  fn a_failing_environment_update_is_reported() {
    let runner = RecordingRunner {
      requests: Mutex::new(Vec::new()),
      status: Some(1),
    };
    let environment = session_language_environment("en_US.UTF-8", "pt-BR");
    let error = update_activation_environment(&runner, &environment).unwrap_err();
    assert!(error.contains("exited with Some(1)") && error.contains("failed"));
  }

  #[test]
  fn a_helper_exit_status_is_left_to_the_caller() {
    // `nautilus -q` exits with 255 after a successful quit.
    let runner = RecordingRunner {
      requests: Mutex::new(Vec::new()),
      status: Some(255),
    };
    let output = run_helper(&runner, ProcessRequest::new("nautilus").arg("-q")).unwrap();
    assert_eq!(output.status, Some(255));
  }
}
