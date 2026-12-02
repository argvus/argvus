//! Exercises Web Apps with real desktop-entry discovery in a disposable XDG tree.

use std::{env, fs, io, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn creates_and_launches_with_dbus_only_entries_in_the_index() -> io::Result<()> {
  let temporary = tempfile::tempdir()?;
  let root = temporary.path();
  let applications = root.join("data/applications");
  fs::create_dir_all(&applications)?;
  fs::write(
    applications.join("org.example.DBusOnly.desktop"),
    "[Desktop Entry]\nType=Application\nName=DBus Only\nDBusActivatable=true\n",
  )?;
  let browser_dir = root.join("bin with spaces");
  fs::create_dir(&browser_dir)?;
  let browser = browser_dir.join("chromium");
  fs::write(
    &browser,
    "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$WEB_APP_TEST_LOG\"\n",
  )?;
  fs::set_permissions(&browser, fs::Permissions::from_mode(0o700))?;
  fs::write(
    applications.join("chromium.desktop"),
    format!(
      "[Desktop Entry]\nType=Application\nName=Chromium\nExec=\"{}\" %U\n",
      browser.display()
    ),
  )?;
  let log = root.join("browser-argv");
  let web_apps = || {
    let mut command = Command::new(env!("CARGO_BIN_EXE_argvus"));
    command
      .arg("web-apps")
      .env("XDG_DATA_HOME", root.join("data"))
      .env("XDG_DATA_DIRS", root.join("empty"))
      .env("XDG_CONFIG_HOME", root.join("config"))
      .env(
        "ARGVUS_I18N_DIR",
        env::current_dir()?.join("../../resources/locales"),
      )
      .env("WEB_APP_TEST_LOG", &log);
    Ok::<_, io::Error>(command)
  };

  let url = "https://example.org/path?a=%20&b=--no-sandbox";
  let created = web_apps()?
    .args([
      "create",
      "--name",
      "Example",
      "--url",
      url,
      "--browser",
      "chromium",
      "--icon-generic",
      "--profile",
      "isolated",
    ])
    .output()?;
  assert!(
    created.status.success(),
    "{}",
    String::from_utf8_lossy(&created.stderr)
  );
  let id = String::from_utf8_lossy(&created.stdout);
  let launched = web_apps()?.args(["launch", id.trim()]).output()?;
  assert!(
    launched.status.success(),
    "{}",
    String::from_utf8_lossy(&launched.stderr)
  );
  let arguments = fs::read_to_string(log)?;
  assert!(
    arguments
      .lines()
      .any(|argument| argument == format!("--app={url}"))
  );
  assert!(
    arguments
      .lines()
      .any(|argument| argument.starts_with("--user-data-dir="))
  );
  assert!(!arguments.lines().any(|argument| argument == "--no-sandbox"));
  Ok(())
}
