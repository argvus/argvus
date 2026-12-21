use argvus_launcher_core::search::{Action, Entry};
use gtk::gio::{self, prelude::*};
use gtk::glib;
use serde::Deserialize;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::SystemTime;

/// Application entries with the state of the `applications/` directories they
/// were read from.
struct ApplicationCache {
  directories: Vec<(PathBuf, Option<SystemTime>)>,
  entries: Vec<Entry>,
}

/// The launcher refreshes its clients every two seconds. Listing every
/// application again each time rebuilds all `AppInfo` objects, so the list is
/// reused until a desktop file is added, removed or replaced.
pub(super) fn entries() -> Vec<Entry> {
  static CACHE: Mutex<Option<ApplicationCache>> = Mutex::new(None);
  let directories = application_directories();
  let mut cache = CACHE
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner);
  let applications = match cache.as_ref() {
    Some(cached) if cached.directories == directories => cached.entries.clone(),
    _ => {
      let entries = applications();
      *cache = Some(ApplicationCache {
        directories,
        entries: entries.clone(),
      });
      entries
    }
  };
  drop(cache);
  applications.into_iter().chain(windows()).collect()
}

/// The modification time of every `applications/` directory in the XDG data
/// path. Installing, removing or atomically rewriting a desktop file changes it.
fn application_directories() -> Vec<(PathBuf, Option<SystemTime>)> {
  std::iter::once(glib::user_data_dir())
    .chain(glib::system_data_dirs())
    .map(|root| {
      let directory = root.join("applications");
      let modified = std::fs::metadata(&directory)
        .and_then(|metadata| metadata.modified())
        .ok();
      (directory, modified)
    })
    .collect()
}

fn applications() -> Vec<Entry> {
  gio::AppInfo::all()
    .into_iter()
    .filter_map(|app| {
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
        icon: app
          .icon()
          .and_then(|icon| IconExt::to_string(&icon))
          .map(String::from)
          .unwrap_or_default(),
        is_active: false,
        usage_id: String::new(),
      })
    })
    .collect()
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
  // The language saved now, which the terminal of the launcher may not have
  // inherited when the language changed during the session.
  let context = gio::AppLaunchContext::new();
  for (name, value) in argvus_i18n::user_gettext_environment() {
    context.setenv(name, value);
  }
  desktop_application(id)
    .filter(|app| app.should_show())
    .is_some_and(|app| app.launch(&[], Some(&context)).is_ok())
}

/// Finds one application by its desktop ID. `AppInfo::all` would parse every
/// desktop file first (about 120 ms in a new process); this reads only the
/// file of that ID, with the same ID resolution and data directory priority.
fn desktop_application(id: &str) -> Option<gio::AppInfo> {
  // The gio bindings moved GDesktopAppInfo to a separate crate; the symbol
  // stays in libgio, which this binary already links.
  unsafe extern "C" {
    fn g_desktop_app_info_new(desktop_id: *const std::ffi::c_char) -> *mut gio::ffi::GAppInfo;
  }
  let desktop_id = std::ffi::CString::new(id).ok()?;
  // SAFETY: `desktop_id` is NUL-terminated and outlives the call. The function
  // returns NULL or a new reference to a GDesktopAppInfo, which implements
  // GAppInfo, so the wrapper takes ownership of that reference.
  unsafe { glib::translate::from_glib_full(g_desktop_app_info_new(desktop_id.as_ptr())) }
}
