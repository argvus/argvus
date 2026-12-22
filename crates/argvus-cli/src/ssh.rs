//! ARGVUS SSH: lists the hosts of `~/.ssh/config` and opens one in an ARGVUS
//! terminal. A session is short and disposable, so it opens in the current
//! workspace instead of a dedicated one, unlike ARGVUS Projects.

mod hosts;

use crate::control_center::status_code;
use crate::dispatch::{picker_terminal, prefers_terminal};
use crate::exec::{Failure, Outcome, env_nonempty};
use argvus_i18n::{Lang, tr};
use argvus_theme_selector::picker::{self, Choice};
use argvus_tui::{
  clipboard, icons,
  search_picker::{self, Action, Entry, Labels, SearchPicker},
};
use hosts::Host;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

const USAGE: &str = "usage: argvus ssh [--gui|--tui | open HOST | list]";
/// Position of the button that connects; the other one copies the command.
const CONNECT: usize = 0;

pub fn run(arguments: &[OsString]) -> Outcome {
  let words: Vec<_> = arguments
    .iter()
    .map(|argument| argument.to_str().unwrap_or_default())
    .collect();
  match words.as_slice() {
    ["--help" | "-h"] => {
      println!("{USAGE}");
      Ok(ExitCode::SUCCESS)
    }
    ["list"] => {
      for host in load_hosts()? {
        println!("{}", host.alias);
      }
      Ok(ExitCode::SUCCESS)
    }
    ["open", alias] => {
      require_service()?;
      open_configured(alias)
    }
    // Runs inside the terminal that `open` starts.
    ["run", alias] => run_session(alias),
    [] if prefers_terminal("ssh")? => open_terminal_picker(),
    ["--tui"] => open_terminal_picker(),
    [] | ["--gui"] => {
      require_service()?;
      pick_in_window()
    }
    _ => Err(Failure::with_code(USAGE, 2)),
  }
}

fn open_terminal_picker() -> Outcome {
  require_service()?;
  picker_terminal("ssh", &[OsString::from("--tui")])
}

/// The picker on the current terminal, inside its own window.
pub fn pick_in_terminal() -> Outcome {
  let hosts = load_hosts()?;
  let locale = argvus_i18n::user_locale();
  let choice = search_picker::run(terminal_picker(&hosts, &locale))
    .map_err(|error| report_error(error.to_string()))?;
  let Some((choice, host)) = choice.and_then(|choice| Some((choice, hosts.get(choice.entry)?)))
  else {
    return Ok(ExitCode::SUCCESS);
  };
  if choice.action == CONNECT {
    return open(&host.alias);
  }
  clipboard::copy(&format!("ssh {}", host.alias))
    .map_err(|_| report_error(tr(Lang::for_domain(&locale, "clipboard"), "error.copy")))?;
  Ok(ExitCode::SUCCESS)
}

fn terminal_picker(hosts: &[Host], locale: &str) -> SearchPicker {
  let lang = Lang::for_domain(locale, "launcher");
  let text = |key| tr(lang, key).to_owned();
  let entries = hosts
    .iter()
    .map(|host| {
      let details = [
        ("ssh.address", &host.address),
        ("ssh.user", &host.user),
        ("ssh.port", &host.port),
        ("ssh.identity_file", &host.identity_file),
      ];
      Entry {
        title: host.alias.clone(),
        details: details
          .into_iter()
          .filter_map(|(key, value)| Some((text(key), value.clone()?)))
          .collect(),
      }
    })
    .collect();
  SearchPicker {
    labels: Labels::localized(
      locale,
      "SSH",
      tr(lang, "ssh.search"),
      tr(lang, "ssh.empty"),
      tr(lang, "picker.no_results"),
    ),
    icon: icons::TERMINAL,
    entries,
    actions: vec![
      Action {
        icon: "↵",
        label: text("ssh.connect"),
      },
      Action {
        icon: icons::COPY,
        label: text("ssh.copy_command"),
      },
    ],
  }
}

/// The GTK picker.
fn pick_in_window() -> Outcome {
  let hosts = load_hosts()?;
  let locale = argvus_i18n::user_locale();
  let lang = Lang::for_domain(&locale, "launcher");
  let rows: Vec<_> = hosts
    .iter()
    .map(|host| Choice {
      icon: "network-server-symbolic",
      title: &host.alias,
      detail: host.address.as_deref().unwrap_or_default(),
      shortcut: "",
    })
    .collect();
  let options = picker::SearchPicker {
    namespace: "argvus-ssh",
    title: "SSH",
    prompt: tr(lang, "ssh.search"),
    empty: tr(lang, "ssh.empty"),
    no_results: tr(lang, "picker.no_results"),
    activate: tr(lang, "ssh.connect"),
  };
  let chosen = picker::choose(&locale, lang.direction(), options, &rows)
    .map_err(|error| report_error(format!("{} {error}", tr(lang, "error.picker_open"))))?;
  match chosen.and_then(|index| hosts.get(index)) {
    Some(host) => open(&host.alias),
    None => Ok(ExitCode::SUCCESS),
  }
}

/// Refuses to go on, with a notification, while the SSH service of this
/// computer is stopped. Its socket counts too, because it starts the service on
/// demand.
fn require_service() -> Result<(), Failure> {
  let is_active = Command::new("systemctl")
    .args(["is-active", "--quiet", "sshd.service", "sshd.socket"])
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .status()
    .is_ok_and(|status| status.success());
  if is_active {
    Ok(())
  } else {
    Err(report_error(message("ssh.service_stopped")))
  }
}

fn load_hosts() -> Result<Vec<Host>, Failure> {
  let config = env_nonempty("ARGVUS_SSH_CONFIG")
    .map(PathBuf::from)
    .or_else(|| std::env::home_dir().map(|home| home.join(".ssh/config")))
    .ok_or_else(|| Failure::new("HOME is not set"))?;
  hosts::load(&config).map_err(|error| report_error(format!("{}: {error}", config.display())))
}

fn open_configured(alias: &str) -> Outcome {
  let hosts = load_hosts()?;
  if hosts.is_empty() {
    return Err(report_error(message("ssh.empty")));
  }
  if hosts.iter().all(|host| host.alias != alias) {
    let text = message("error.ssh_host_not_found").replace("{name}", alias);
    return Err(report_error(text));
  }
  open(alias)
}

/// Starts the session in a new terminal. Hyprland starts it, so it outlives the
/// picker. The aliases of [`hosts::load`] need no quoting.
fn open(alias: &str) -> Outcome {
  let session =
    format!("hl.dsp.exec_cmd(\"argvus terminal --class argvus-ssh argvus ssh run {alias}\")");
  let output = Command::new("hyprctl")
    .args(["dispatch", &session])
    .output()
    .map_err(|error| report_error(format!("hyprctl: {error}")))?;
  if output.status.success() {
    return Ok(ExitCode::SUCCESS);
  }
  let reason = [output.stdout, output.stderr].concat();
  Err(report_error(String::from_utf8_lossy(&reason).trim()))
}

/// Runs ssh and keeps the window open afterwards, so the message of hosts
/// without a shell (GitHub, GitLab, Gitea) stays readable.
fn run_session(alias: &str) -> Outcome {
  if !hosts::is_safe_alias(alias) {
    return Err(Failure::with_code(USAGE, 2));
  }
  let status = Command::new("ssh")
    .args(["--", alias])
    .status()
    .map_err(|error| report_error(format!("ssh: {error}")))?;
  let code = status_code(status);
  println!(
    "\n{}",
    message("message.ssh_session_ended").replace("{status}", &code.to_string())
  );
  // The window closes on Enter, or at once when its input is gone.
  let _ = io::stdin().read_line(&mut String::new());
  Ok(ExitCode::from(code))
}

fn message(key: &'static str) -> &'static str {
  tr(
    Lang::for_domain(&argvus_i18n::user_locale(), "launcher"),
    key,
  )
}

/// Shows an error as a notification, because the shortcut has no visible
/// stderr, and returns the failure that ends the command.
fn report_error(text: impl AsRef<str>) -> Failure {
  let text = text.as_ref();
  let _ = Command::new("notify-send")
    .args(["-a", "ARGVUS SSH", "-i", "utilities-terminal", "--", text])
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .status();
  Failure::new(text)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_terminal_picker_shows_only_the_configured_options() {
    let hosts = [
      Host {
        alias: "server".into(),
        address: Some("10.0.0.1".into()),
        port: Some("2222".into()),
        ..Host::default()
      },
      Host {
        alias: "plain".into(),
        ..Host::default()
      },
    ];
    let picker = terminal_picker(&hosts, "en-US");
    let details = [("Address", "10.0.0.1"), ("Port", "2222")];
    let details = details.map(|(label, value)| (label.to_owned(), value.to_owned()));
    assert_eq!(picker.entries[0].details, details);
    assert!(picker.entries[1].details.is_empty());
    assert_eq!(picker.actions[CONNECT].label, "Connect");
    assert_eq!(picker.labels.empty, "No hosts found in ~/.ssh/config.");
  }
}
