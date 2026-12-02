use argvus_launcher_core::search::{Action, Entry};
use gtk::gio::{self, prelude::*};
use serde::Deserialize;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

pub(super) fn entries() -> Vec<Entry> {
  let applications = gio::AppInfo::all().into_iter().filter_map(|app| {
    let id = app.id()?.to_string();
    if !app.should_show() {
      return None;
    }
    Some(Entry {
      id: format!("app:{id}"),
      title: app.display_name().to_string(),
      description: app.description().unwrap_or_default().to_string(),
      category: "applications".into(),
      keywords: vec![app.name().to_string()],
      action: Action::Application(id),
      icon: String::new(),
      is_active: false,
      usage_id: String::new(),
    })
  });
  applications.chain(windows()).collect()
}

#[derive(Deserialize)]
struct Window {
  address: String,
  class: String,
  title: String,
  #[serde(default, rename = "focusHistoryID")]
  focus_history_id: Option<i32>,
  #[serde(default)]
  mapped: bool,
}

fn windows() -> Vec<Entry> {
  let Some(windows) = Command::new("hyprctl")
    .args(["-j", "clients"])
    .output()
    .ok()
    .filter(|output| output.status.success())
    .and_then(|output| serde_json::from_slice::<Vec<Window>>(&output.stdout).ok())
  else {
    return Vec::new();
  };
  windows
    .into_iter()
    .filter(|window| {
      window.mapped
        && window.class != "argvus-launcher-tui"
        && window.address.strip_prefix("0x").is_some_and(|digits| {
          !digits.is_empty()
            && digits.len() <= 16
            && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
    })
    .map(|window| Entry {
      id: format!("window:{}", window.address.trim_start_matches("0x")),
      title: if window.title.is_empty() {
        window.class.clone()
      } else {
        window.title
      },
      description: window.class.clone(),
      category: "windows".into(),
      icon: String::new(),
      keywords: vec![window.class],
      is_active: window.focus_history_id == Some(0),
      usage_id: String::new(),
      action: Action::Window(window.address),
    })
    .collect()
}

pub(super) fn launch(id: &str) -> bool {
  let Ok(executable) = std::env::current_exe() else {
    return false;
  };
  let mut command = Command::new(executable);
  command
    .args(["--launcher-activate-application", id])
    .env_remove("ARGVUS_APP_WINDOW")
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
  // SAFETY: setsid is async-signal-safe and runs in the child before exec.
  // The desktop process must not inherit the picker's controlling terminal.
  unsafe {
    command.pre_exec(|| {
      if libc::setsid() < 0 {
        return Err(std::io::Error::last_os_error());
      }
      Ok(())
    });
  }
  command.status().is_ok_and(|status| status.success())
}

pub(super) fn launch_desktop_entry(id: &str) -> bool {
  gio::AppInfo::all()
    .into_iter()
    .find(|app| app.should_show() && app.id().as_deref() == Some(id))
    .is_some_and(|app| app.launch(&[], gio::AppLaunchContext::NONE).is_ok())
}
