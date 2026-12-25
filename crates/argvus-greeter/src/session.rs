//! Discovery and validation of installed graphical login sessions.
//!
//! Session desktop files are external input. This module parses only the
//! `[Desktop Entry]` section, resolves executable names against a fixed safe
//! system path, and rejects invalid entries before they reach greetd.

use anyhow::{Context, bail};
use std::{
  collections::BTreeMap,
  fs,
  path::{Path, PathBuf},
};

/// Session directories paired with the session type they provide. Wayland
/// entries come first so a Wayland session wins over an X11 one with the same id.
const SESSION_DIRS: &[(&str, SessionKind)] = &[
  // Prefer the standard system directory while retaining the conventional
  // local administrator directory for development/custom installations.
  ("/usr/share/wayland-sessions", SessionKind::Wayland),
  ("/usr/local/share/wayland-sessions", SessionKind::Wayland),
  ("/usr/share/xsessions", SessionKind::X11),
  ("/usr/local/share/xsessions", SessionKind::X11),
];

const ARGVUS: &str = "/usr/bin/argvus";

/// Display server protocol a session expects, derived from its directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionKind {
  Wayland,
  X11,
}

impl SessionKind {
  /// Value of `XDG_SESSION_TYPE` for this kind of session.
  fn xdg_session_type(self) -> &'static str {
    match self {
      Self::Wayland => "wayland",
      Self::X11 => "x11",
    }
  }
}

/// A validated graphical session available to greetd.
#[derive(Debug, Clone)]
pub struct Session {
  /// Stable desktop-file identifier used for selection and logging.
  pub id: String,
  /// Human-readable name shown in the TUI.
  pub name: String,
  /// Executable plus arguments passed to greetd's `StartSession` request.
  pub command: Vec<String>,
  /// Whether this entry matches the configured default preference.
  pub is_default: bool,
  /// Display server protocol, used to set `XDG_SESSION_TYPE`.
  pub kind: SessionKind,
  /// `DesktopNames` metadata from the desktop entry, in declaration order.
  pub desktop_names: Vec<String>,
}

impl Session {
  /// Environment passed to greetd so the session starts with the desktop
  /// identity its own `.desktop` file declares. Desktops such as GNOME select
  /// their mode from `XDG_CURRENT_DESKTOP`, so it must not be left unset.
  pub fn launch_env(&self) -> Vec<String> {
    let primary_desktop = self.desktop_names.first().unwrap_or(&self.id);
    // XDG_CURRENT_DESKTOP is a colon-separated list: portals and `OnlyShowIn`
    // look for every name. XDG_SESSION_DESKTOP holds a single one.
    let current_desktop = if self.desktop_names.is_empty() {
      self.id.clone()
    } else {
      self.desktop_names.join(":")
    };

    let mut env = vec![
      format!("XDG_SESSION_TYPE={}", self.kind.xdg_session_type()),
      format!("XDG_CURRENT_DESKTOP={current_desktop}"),
      format!("XDG_SESSION_DESKTOP={primary_desktop}"),
    ];
    if !self.desktop_names.is_empty() {
      env.push(format!("DESKTOP_NAMES={}", self.desktop_names.join(";")));
    }
    env
  }

  /// Whether the session asks the DRM handoff surface to release the display.
  ///
  /// Only the launcher behind `argvus session` does. Any other compositor would
  /// find DRM master taken and fail to start. The command is checked rather
  /// than the desktop file name, which says nothing about what runs.
  pub fn releases_drm_handoff(&self) -> bool {
    matches!(
      self.command.as_slice(),
      [executable, subcommand, ..] if executable == ARGVUS && subcommand == "session"
    )
  }
}

/// Discovers, deduplicates, validates, and sorts installed graphical sessions.
///
/// A directory that cannot be read only hides its own sessions: an incomplete
/// list still lets somebody log in.
pub fn discover_sessions(default_id: &str) -> Vec<Session> {
  let startx = x11_launcher();
  if startx.is_none() {
    tracing::info!("startx or Xorg is not installed; X11 sessions are hidden");
  }
  discover_in(SESSION_DIRS, default_id, startx.as_deref())
}

/// `startx`, when an X server is installed for it to start.
fn x11_launcher() -> Option<PathBuf> {
  find_in_path("Xorg").and_then(|_| find_in_path("startx"))
}

fn discover_in(
  directories: &[(&str, SessionKind)],
  default_id: &str,
  startx: Option<&Path>,
) -> Vec<Session> {
  // BTreeMap provides deterministic ordering and lets the first valid entry
  // win when multiple search directories contain the same session id.
  let mut sessions = BTreeMap::new();

  for (dir, kind) in directories {
    // greetd runs the session command directly, so an X11 session needs a
    // launcher that starts its X server.
    if *kind == SessionKind::X11 && startx.is_none() {
      continue;
    }
    let path = Path::new(dir);
    // Missing optional directories are normal on minimal systems.
    if !path.is_dir() {
      continue;
    }
    let entries = match fs::read_dir(path) {
      Ok(entries) => entries,
      Err(error) => {
        tracing::warn!(path = %path.display(), %error, "could not read the session directory");
        continue;
      }
    };

    for entry in entries {
      let path = match entry {
        Ok(entry) => entry.path(),
        Err(error) => {
          tracing::warn!(path = %path.display(), %error, "could not read a session entry");
          continue;
        }
      };
      // Unrelated files must never become login commands accidentally.
      if path.extension().and_then(|value| value.to_str()) != Some("desktop") {
        continue;
      }

      let parsed = parse_session_file(&path, *kind).map(|mut session| {
        if let (SessionKind::X11, Some(startx)) = (*kind, startx) {
          session
            .command
            .insert(0, startx.to_string_lossy().into_owned());
        }
        session
      });
      match parsed {
        Ok(session) => {
          sessions.entry(session.id.clone()).or_insert(session);
        }
        Err(error) => {
          // One malformed session must not hide all other usable sessions.
          tracing::warn!(path = %path.display(), %error, "ignoring invalid session file");
        }
      }
    }
  }

  let mut sessions = sessions.into_values().collect::<Vec<_>>();
  sessions.sort_by(|a, b| a.name.cmp(&b.name));
  // The default comes first, followed by a stable alphabetical presentation.
  if let Some(index) = default_session_index(&sessions, default_id) {
    let mut default = sessions.remove(index);
    default.is_default = true;
    sessions.insert(0, default);
  }
  tracing::info!(count = sessions.len(), "graphical sessions discovered");
  sessions
}

/// Parses and validates one session desktop entry.
fn parse_session_file(path: &Path, kind: SessionKind) -> anyhow::Result<Session> {
  let contents = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
  // Desktop entry keys are kept as strings because only a small subset is
  // relevant to greetd and preserving unknown keys has no security benefit.
  let values = parse_desktop_entry(&contents);

  let name = values
    .get("Name")
    .filter(|value| !value.trim().is_empty())
    .context("missing Name")?
    .to_string();
  let exec = values
    .get("Exec")
    .filter(|value| !value.trim().is_empty())
    .context("missing Exec")?;
  // The command is validated before the session is exposed to the UI.
  let mut command = parse_exec(exec)?;
  validate_command(&mut command)?;

  let id = path
    .file_stem()
    .and_then(|value| value.to_str())
    .context("session filename is not valid UTF-8")?
    .to_string();
  // The desktop filename is the stable id used by configuration and logs.

  let desktop_names = values
    .get("DesktopNames")
    .map(|value| {
      value
        .split(';')
        .filter(|item| !item.trim().is_empty())
        .map(|item| item.trim().to_string())
        .collect::<Vec<_>>()
    })
    .unwrap_or_default();

  Ok(Session {
    is_default: false,
    id,
    name,
    command,
    kind,
    desktop_names,
  })
}

/// Reads key/value pairs only while inside `[Desktop Entry]`.
///
/// This intentionally does not implement the full desktop-entry standard; the
/// Greeter needs a narrow, predictable subset and rejects missing essentials.
fn parse_desktop_entry(contents: &str) -> BTreeMap<String, String> {
  let mut in_desktop_entry = false;
  let mut values = BTreeMap::new();

  for raw_line in contents.lines() {
    let line = raw_line.trim();
    // Comments and blank lines do not carry launch metadata.
    if line.is_empty() || line.starts_with('#') {
      continue;
    }

    if line.starts_with('[') && line.ends_with(']') {
      // Stop collecting when another desktop-entry group begins.
      in_desktop_entry = line == "[Desktop Entry]";
      continue;
    }

    if !in_desktop_entry {
      continue;
    }

    if let Some((key, value)) = line.split_once('=') {
      values.insert(key.trim().to_string(), value.trim().to_string());
    }
  }

  values
}

/// Splits an `Exec` value while removing freedesktop field codes.
fn parse_exec(exec: &str) -> anyhow::Result<Vec<String>> {
  // Field codes such as `%U` describe desktop-launch context unavailable to a
  // login manager. Removing them before shell-like parsing avoids passing
  // meaningless tokens to the session process.
  let cleaned = exec
    .split_whitespace()
    .filter(|part| !part.starts_with('%'))
    .collect::<Vec<_>>()
    .join(" ");

  let command = shlex::split(&cleaned).context("could not parse Exec command")?;
  if command.is_empty() {
    bail!("Exec command is empty");
  }
  Ok(command)
}

/// Verifies the executable and canonicalizes PATH lookups to absolute paths.
fn validate_command(command: &mut [String]) -> anyhow::Result<()> {
  let executable = command.first().context("empty command")?.clone();
  if executable.contains('/') {
    // Absolute paths are accepted only when they are real files.
    let path = PathBuf::from(executable);
    if path.is_file() {
      return Ok(());
    }
    bail!("session executable does not exist: {}", path.display());
  }

  if let Some(path) = find_in_path(&executable) {
    // Bare names are intentionally resolved against fixed system directories,
    // not the potentially manipulated greeter user's PATH.
    command[0] = path.to_string_lossy().into_owned();
    Ok(())
  } else {
    bail!("session executable not found in PATH: {executable}");
  }
}

/// Searches the fixed executable directories used for session launch.
fn find_in_path(executable: &str) -> Option<PathBuf> {
  ["/usr/local/bin", "/usr/bin", "/bin"]
    .into_iter()
    .map(PathBuf::from)
    .map(|dir| dir.join(executable))
    .find(|candidate| candidate.is_file())
}

/// The one session the configured preference names: by id, then by name, then
/// by `DesktopNames`, which several sessions can share.
///
/// Matching ignores case but always compares whole fields.
fn default_session_index(sessions: &[Session], configured: &str) -> Option<usize> {
  let has_desktop = |session: &Session, wanted: &str| {
    session
      .desktop_names
      .iter()
      .any(|name| name.eq_ignore_ascii_case(wanted))
  };
  let find = |matches: &dyn Fn(&Session) -> bool| sessions.iter().position(matches);

  find(&|session| session.id.eq_ignore_ascii_case(configured))
    .or_else(|| find(&|session| session.name.eq_ignore_ascii_case(configured)))
    .or_else(|| find(&|session| has_desktop(session, configured)))
    .or_else(|| {
      // Without the ARGVUS session, another Hyprland one is the closest.
      configured
        .eq_ignore_ascii_case("argvus")
        .then(|| find(&|session| has_desktop(session, "hyprland")))
        .flatten()
    })
}

#[cfg(test)]
mod tests {
  use super::*;

  fn session(kind: SessionKind, desktop_names: &[&str]) -> Session {
    Session {
      id: "gnome".into(),
      name: "GNOME".into(),
      command: vec!["/usr/bin/gnome-session".into()],
      is_default: false,
      kind,
      desktop_names: desktop_names
        .iter()
        .map(|value| value.to_string())
        .collect(),
    }
  }

  #[test]
  fn launch_env_uses_desktop_names_and_wayland_type() {
    let env = session(SessionKind::Wayland, &["GNOME"]).launch_env();

    assert!(env.contains(&"XDG_SESSION_TYPE=wayland".to_string()));
    assert!(env.contains(&"XDG_CURRENT_DESKTOP=GNOME".to_string()));
    assert!(env.contains(&"XDG_SESSION_DESKTOP=GNOME".to_string()));
    assert!(env.contains(&"DESKTOP_NAMES=GNOME".to_string()));
  }

  #[test]
  fn launch_env_marks_x11_sessions_and_falls_back_to_id() {
    let env = session(SessionKind::X11, &[]).launch_env();

    assert!(env.contains(&"XDG_SESSION_TYPE=x11".to_string()));
    assert!(env.contains(&"XDG_CURRENT_DESKTOP=gnome".to_string()));
    assert!(!env.iter().any(|value| value.starts_with("DESKTOP_NAMES=")));
  }

  #[test]
  fn bug_009_every_desktop_name_reaches_the_session() {
    let env = session(SessionKind::Wayland, &["GNOME-Classic", "GNOME"]).launch_env();

    assert!(env.contains(&"XDG_CURRENT_DESKTOP=GNOME-Classic:GNOME".to_string()));
    assert!(env.contains(&"XDG_SESSION_DESKTOP=GNOME-Classic".to_string()));
    assert!(env.contains(&"DESKTOP_NAMES=GNOME-Classic;GNOME".to_string()));
  }

  #[test]
  fn bug_002_only_the_argvus_launcher_releases_the_drm_handoff() {
    for (command, releases) in [
      (vec!["/usr/bin/argvus", "session"], true),
      (vec!["/usr/bin/argvus", "session", "--debug"], true),
      (vec!["/usr/bin/argvus"], false),
      (vec!["/usr/bin/argvus", "tty"], false),
      (vec!["/usr/bin/start-hyprland"], false),
      (vec!["/usr/bin/gnome-session"], false),
    ] {
      let mut candidate = session(SessionKind::Wayland, &["Hyprland"]);
      candidate.command = command.iter().map(|part| part.to_string()).collect();
      assert_eq!(candidate.releases_drm_handoff(), releases, "{command:?}");
    }
  }

  /// Session directories with the entries `(id, name, desktop names)`.
  struct SessionFiles(PathBuf);

  impl SessionFiles {
    fn new(test: &str) -> Self {
      let root = std::env::temp_dir().join(format!("argvus-greeter-{test}-{}", std::process::id()));
      fs::create_dir_all(root.join("wayland")).unwrap();
      fs::create_dir_all(root.join("x11")).unwrap();
      Self(root)
    }

    fn add(&self, kind: &str, id: &str, name: &str, desktops: &str) {
      fs::write(
        self.0.join(kind).join(format!("{id}.desktop")),
        format!("[Desktop Entry]\nName={name}\nExec=/bin/sh -c true\nDesktopNames={desktops}\n"),
      )
      .unwrap();
    }

    fn discover(&self, default_id: &str, startx: Option<&Path>) -> Vec<Session> {
      let wayland = self.0.join("wayland");
      let x11 = self.0.join("x11");
      let directories = [
        (wayland.to_str().unwrap(), SessionKind::Wayland),
        (x11.to_str().unwrap(), SessionKind::X11),
      ];
      discover_in(&directories, default_id, startx)
    }
  }

  impl Drop for SessionFiles {
    fn drop(&mut self) {
      let _ = fs::remove_dir_all(&self.0);
    }
  }

  #[test]
  fn bug_010_exactly_one_session_is_the_default() {
    let files = SessionFiles::new("default");
    files.add("wayland", "argvus", "ARGVUS", "Hyprland;");
    files.add("wayland", "hyprland", "Hyprland", "Hyprland;");
    files.add(
      "wayland",
      "hyprland-uwsm",
      "Hyprland (uwsm-managed)",
      "Hyprland;",
    );
    files.add("wayland", "gnome", "Desktop", "GNOME-Classic;GNOME;");

    for (configured, expected) in [
      ("argvus", "argvus"),
      ("hyprland", "hyprland"),
      ("Hyprland (UWSM-managed)", "hyprland-uwsm"),
      ("GNOME", "gnome"),
      ("gnome-classic", "gnome"),
    ] {
      let sessions = files.discover(configured, None);
      let defaults: Vec<_> = sessions
        .iter()
        .filter(|session| session.is_default)
        .map(|session| session.id.as_str())
        .collect();
      assert_eq!(defaults, [expected], "default = {configured}");
      assert_eq!(sessions[0].id, expected);
    }
    assert!(
      files
        .discover("missing", None)
        .iter()
        .all(|session| !session.is_default)
    );
  }

  #[test]
  fn another_hyprland_session_stands_in_for_a_missing_argvus() {
    let files = SessionFiles::new("fallback");
    files.add("wayland", "gnome", "GNOME", "GNOME;");
    files.add("wayland", "hyprland", "Hyprland", "Hyprland;");
    assert_eq!(files.discover("argvus", None)[0].id, "hyprland");
  }

  #[test]
  fn bug_008_x11_sessions_start_through_startx_or_stay_hidden() {
    let files = SessionFiles::new("x11");
    files.add("wayland", "gnome", "GNOME", "GNOME;");
    files.add("x11", "i3", "i3", "i3;");

    let hidden = files.discover("argvus", None);
    assert_eq!(hidden.len(), 1);
    assert_eq!(hidden[0].id, "gnome");

    let offered = files.discover("i3", Some(Path::new("/usr/bin/startx")));
    assert_eq!(offered.len(), 2);
    assert_eq!(
      offered[0].command,
      ["/usr/bin/startx", "/bin/sh", "-c", "true"]
    );
    assert_eq!(offered[1].command, ["/bin/sh", "-c", "true"]);
  }

  #[test]
  fn bug_003_an_unusable_entry_does_not_hide_the_others() {
    let files = SessionFiles::new("partial");
    files.add("wayland", "gnome", "GNOME", "GNOME;");
    fs::write(files.0.join("wayland/broken.desktop"), [0xff, 0xfe]).unwrap();
    fs::create_dir(files.0.join("wayland/folder.desktop")).unwrap();
    assert_eq!(files.discover("argvus", None).len(), 1);
  }
}
