use crate::{App, Error};
use gio::prelude::*;
use std::os::unix::process::CommandExt;
use std::{
  env, fs,
  os::unix::fs::PermissionsExt,
  path::{Path, PathBuf},
  process::{Command, Stdio},
};

#[derive(Clone, Debug)]
pub struct Browser {
  pub id: &'static str,
  pub name: &'static str,
  pub executable: PathBuf,
}

struct Known {
  id: &'static str,
  name: &'static str,
  aliases: &'static [&'static str],
  prefix: Option<&'static str>,
  config: &'static str,
}

const KNOWN: &[Known] = &[
  Known {
    id: "chromium",
    name: "Chromium",
    aliases: &["chromium", "chromium-browser"],
    prefix: Some("chromium"),
    config: "chromium",
  },
  Known {
    id: "chrome",
    name: "Google Chrome",
    aliases: &["google-chrome-stable", "google-chrome"],
    prefix: Some("chrome"),
    config: "google-chrome",
  },
  Known {
    id: "brave",
    name: "Brave",
    aliases: &["brave", "brave-browser", "brave-browser-stable"],
    prefix: Some("brave"),
    config: "BraveSoftware/Brave-Browser",
  },
  Known {
    id: "edge",
    name: "Microsoft Edge",
    aliases: &["microsoft-edge-stable", "microsoft-edge"],
    prefix: None,
    config: "microsoft-edge",
  },
  Known {
    id: "vivaldi",
    name: "Vivaldi",
    aliases: &["vivaldi-stable", "vivaldi"],
    prefix: None,
    config: "vivaldi",
  },
  Known {
    id: "opera",
    name: "Opera",
    aliases: &["opera", "opera-stable"],
    prefix: None,
    config: "opera",
  },
];

fn known_executable(known: &Known, executable: &Path) -> bool {
  executable
    .file_name()
    .and_then(|name| name.to_str())
    .is_some_and(|name| known.aliases.contains(&name))
}

fn executable(path: &Path) -> Option<PathBuf> {
  let usable = |candidate: &Path| {
    fs::metadata(candidate)
      .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
  };
  if path.is_absolute() {
    return usable(path).then(|| path.to_owned());
  }
  env::var_os("PATH")
    .into_iter()
    .flat_map(|paths| env::split_paths(&paths).collect::<Vec<_>>())
    .filter(|directory| directory.is_absolute())
    .map(|directory| directory.join(path))
    .find(|path| usable(path))
}

fn from_entry(known: &Known, entry: &gio::AppInfo) -> Option<PathBuf> {
  // DBusActivatable entries may omit Exec. GIO exposes that absence through
  // commandline(), while executable() assumes the returned pointer is non-null.
  let command_line = entry.commandline()?;
  let arguments = gio::glib::shell_parse_argv(command_line).ok()?;
  let path = Path::new(arguments.first()?);
  known_executable(known, path)
    .then(|| executable(path))
    .flatten()
}

pub fn browsers() -> Vec<Browser> {
  let entries = gio::AppInfo::all();
  KNOWN
    .iter()
    .filter_map(|known| {
      let executable = entries
        .iter()
        .find_map(|entry| from_entry(known, entry))
        .or_else(|| {
          known
            .aliases
            .iter()
            .find_map(|name| executable(Path::new(name)))
        })?;
      Some(Browser {
        id: known.id,
        name: known.name,
        executable,
      })
    })
    .collect()
}

pub(crate) fn resolve(selected: Option<&str>) -> Result<Browser, Error> {
  if let Some(id) = selected {
    return browsers()
      .into_iter()
      .find(|browser| browser.id == id)
      .ok_or(Error::SelectedBrowser);
  }
  for scheme in ["https", "http"] {
    if let Some(entry) = gio::AppInfo::default_for_uri_scheme(scheme) {
      for known in KNOWN {
        if let Some(executable) = from_entry(known, &entry) {
          return Ok(Browser {
            id: known.id,
            name: known.name,
            executable,
          });
        }
      }
    }
  }
  browsers().into_iter().next().ok_or(Error::Browser)
}

pub(crate) fn app_name(url: &url::Url) -> String {
  sanitize(&format!(
    "{}_{}",
    url.host_str().unwrap_or_default(),
    url.path()
  ))
}

fn sanitize(value: &str) -> String {
  value
    .chars()
    .map(|c| {
      if c.is_control() || "/\\:*?\"<>| ".contains(c) {
        '_'
      } else {
        c
      }
    })
    .collect()
}

impl Browser {
  fn known(&self) -> Option<&'static Known> {
    KNOWN.iter().find(|known| known.id == self.id)
  }

  pub(crate) fn profile(&self, app: &App, config: &Path) -> String {
    if app.isolated {
      return format!("argvus-web-app-{}", app.id);
    }
    self
      .known()
      .and_then(|known| fs::read(config.join(known.config).join("Local State")).ok())
      .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
      .and_then(|state| {
        state
          .pointer("/profile/last_used")?
          .as_str()
          .map(str::to_owned)
      })
      .filter(|name| {
        !name.is_empty()
          && name.len() < 128
          && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b" _-".contains(&c))
      })
      .unwrap_or_else(|| "Default".into())
  }

  pub(crate) fn window_class(&self, url: &url::Url, profile: &str) -> Option<String> {
    Some(format!(
      "{}-{}-{}",
      self.known()?.prefix?,
      app_name(url),
      sanitize(profile)
    ))
  }

  pub(crate) fn command(&self, app: &App, profile: &str, directory: Option<&Path>) -> Command {
    let mut command = Command::new(&self.executable);
    if env::var_os("WAYLAND_DISPLAY").is_some() {
      command.arg("--ozone-platform=wayland");
    }
    if let Some(directory) = directory {
      let mut argument = std::ffi::OsString::from("--user-data-dir=");
      argument.push(directory);
      command.arg(argument).arg("--no-first-run");
    }
    command
      .arg(format!("--profile-directory={profile}"))
      .arg(format!("--app={}", app.url));
    command
  }
}

pub(crate) fn spawn(mut command: Command) -> Result<std::process::Child, Error> {
  command
    .env_remove("ARGVUS_APP_WINDOW")
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
  // setsid is async-signal-safe and detaches the child from a TUI's terminal.
  unsafe {
    command.pre_exec(|| {
      if libc::setsid() < 0 {
        return Err(std::io::Error::last_os_error());
      }
      Ok(())
    });
  }
  Ok(command.spawn()?)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::Icon;

  #[test]
  fn browser_arguments_preserve_url_and_profile_as_single_values() {
    let app = App {
      version: 1,
      id: "test".into(),
      name: "Example".into(),
      url: "https://example.org/?a=%20&b=--no-sandbox".into(),
      browser: None,
      isolated: true,
      icon: Icon::Generic,
      installed_icon: "web-browser".into(),
      window_class: None,
    };
    let browser = Browser {
      id: "chrome",
      name: "Google Chrome",
      executable: "/bin/true".into(),
    };
    let command = browser.command(&app, "test", Some(Path::new("/tmp/a b")));
    let args: Vec<_> = command.get_args().collect();
    assert!(args.contains(&std::ffi::OsStr::new("--user-data-dir=/tmp/a b")));
    assert!(args.contains(&std::ffi::OsStr::new(
      "--app=https://example.org/?a=%20&b=--no-sandbox"
    )));
    assert_eq!(
      browser
        .window_class(&crate::normalize_url(&app.url).unwrap(), "Profile 1")
        .as_deref(),
      Some("chrome-example.org__-Profile_1")
    );
  }

  #[test]
  fn unavailable_explicit_browser_cannot_fall_back() {
    assert!(matches!(
      resolve(Some("unavailable-test-browser")),
      Err(Error::SelectedBrowser)
    ));
  }
}
