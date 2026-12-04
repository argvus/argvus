use std::{
  fs,
  io::{self, Read, Write},
  os::{
    fd::FromRawFd,
    unix::{fs::PermissionsExt, process::CommandExt},
  },
  process::Command,
  time::{Duration, Instant},
};

#[test]
fn picker_exits_while_agent_is_running() -> io::Result<()> {
  let temporary = tempfile::tempdir()?;
  let root = temporary.path();
  fs::create_dir(root.join("en-US"))?;
  fs::write(
    root.join("en-US/ai.json"),
    r#"{"title":"AI lifetime test"}"#,
  )?;
  for domain in ["clipboard", "control-center"] {
    fs::write(root.join("en-US").join(format!("{domain}.json")), "{}")?;
  }
  let launcher = root.join("argvus-ai");
  fs::write(
    &launcher,
    r#"#!/bin/sh
[ "$*" = "launch codex" ] && [ -z "${ARGVUS_APP_WINDOW+x}" ] || exit 1
printf started > "$TEST_DIRECTORY/started"
for attempt in 1 2 3 4 5 6 7 8 9 10; do
  if [ -f "$TEST_DIRECTORY/release" ]; then
    printf alive > "$TEST_DIRECTORY/alive"
    exit 0
  fi
  /usr/bin/sleep 0.5
done
exit 1
"#,
  )?;
  fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755))?;

  let (mut master_fd, mut slave_fd) = (-1, -1);
  let size = libc::winsize {
    ws_row: 25,
    ws_col: 100,
    ws_xpixel: 0,
    ws_ypixel: 0,
  };
  // SAFETY: openpty receives valid output pointers and a valid window size.
  if unsafe {
    libc::openpty(
      &mut master_fd,
      &mut slave_fd,
      std::ptr::null_mut(),
      std::ptr::null(),
      &size,
    )
  } == -1
  {
    return Err(io::Error::last_os_error());
  }
  // SAFETY: openpty returned two distinct owned file descriptors.
  let (mut terminal, slave) = unsafe {
    (
      fs::File::from_raw_fd(master_fd),
      fs::File::from_raw_fd(slave_fd),
    )
  };
  // SAFETY: Both descriptors remain open and owned by their File values.
  if unsafe {
    libc::fcntl(master_fd, libc::F_SETFD, libc::FD_CLOEXEC) == -1
      || libc::fcntl(slave_fd, libc::F_SETFD, libc::FD_CLOEXEC) == -1
      || libc::fcntl(master_fd, libc::F_SETFL, libc::O_NONBLOCK) == -1
  } {
    return Err(io::Error::last_os_error());
  }

  let mut command = Command::new(env!("CARGO_BIN_EXE_argvus-ai-agents"));
  command
    .args(["--tui", "--selector", "codex"])
    .env("ARGVUS_APP_WINDOW", "argvus-ai-agents-tui")
    .env("ARGVUS_AI_I18N_DIR", root)
    .env("ARGVUS_I18N_DIR", root)
    .env("NO_COLOR", "1")
    .env("ARGVUS_CONFIG_HOME", root)
    .env("XDG_CONFIG_HOME", root)
    .env("XDG_CACHE_HOME", root)
    .env("TEST_DIRECTORY", root)
    .env("TERM", "xterm-256color")
    .env("PATH", root)
    .stdin(slave.try_clone()?)
    .stdout(slave.try_clone()?)
    .stderr(slave);
  // SAFETY: The child only creates a session and claims its configured PTY.
  unsafe {
    command.pre_exec(|| {
      if libc::setsid() == -1 || libc::ioctl(libc::STDIN_FILENO, libc::TIOCSCTTY, 0) == -1 {
        return Err(io::Error::last_os_error());
      }
      Ok(())
    });
  }
  let mut child = command.spawn()?;
  drop(command);
  let result = (|| {
    let mut screen = Vec::new();
    let mut buffer = [0; 4096];
    wait_for("picker to render", || {
      match terminal.read(&mut buffer) {
        Ok(size) => screen.extend_from_slice(&buffer[..size]),
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
        Err(error) => return Err(error),
      }
      Ok(String::from_utf8_lossy(&screen).contains("OpenAI Codex"))
    })
    .map_err(|error| {
      io::Error::other(format!(
        "{error}; PTY output: {:?}",
        String::from_utf8_lossy(&screen)
      ))
    })?;
    terminal.write_all(b"\r")?;
    wait_for("picker to exit before the agent", || {
      match child.try_wait()? {
        Some(status) if status.success() => Ok(true),
        Some(status) => Err(io::Error::other(format!("picker exited with {status}"))),
        None => Ok(false),
      }
    })
  })();
  drop(terminal);
  if result.is_err() {
    let _ = child.kill();
    let _ = child.wait();
  }
  result?;
  wait_for("agent to start", || Ok(root.join("started").exists()))?;
  fs::write(root.join("release"), "")?;
  wait_for("agent to survive PTY closure", || {
    Ok(root.join("alive").exists())
  })
}

fn wait_for(description: &str, mut ready: impl FnMut() -> io::Result<bool>) -> io::Result<()> {
  let deadline = Instant::now() + Duration::from_secs(3);
  while Instant::now() < deadline {
    if ready()? {
      return Ok(());
    }
    std::thread::sleep(Duration::from_millis(10));
  }
  Err(io::Error::other(format!(
    "timed out waiting for {description}"
  )))
}
