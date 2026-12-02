//! Exercises launcher entry points with isolated providers and user state.
use serde_json::{Value, json};
use std::{
  fs,
  io::{self, BufRead, BufReader, Read, Write},
  os::{
    fd::FromRawFd,
    unix::{fs::PermissionsExt, process::CommandExt},
  },
  path::Path,
  process::{Command, Stdio},
  sync::mpsc,
  time::{Duration, Instant},
};

fn executable(path: &Path, source: &str) {
  fs::write(path, source).unwrap();
  fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn tui_application_survives_terminal_shutdown() -> io::Result<()> {
  let temporary = tempfile::tempdir()?;
  let root = temporary.path();
  let applications = root.join("applications");
  fs::create_dir(&applications)?;
  let application = root.join("launch-test");
  executable(
    &application,
    "#!/bin/sh\nsleep 1\nprintf ready > \"$HOME/finished\"\n",
  );
  fs::write(
    applications.join("argvus-launch-test.desktop"),
    format!(
      "[Desktop Entry]\nType=Application\nName=ARGVUS Lifetime Test\nExec=\"{}\"\n",
      application.display()
    ),
  )?;
  let modules = root.join("argvus/config");
  fs::create_dir_all(&modules)?;
  fs::write(
    modules.join("launcher.json"),
    r#"{"sources":["applications"],"recent_files":false,"index_enabled":false}"#,
  )?;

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

  let mut command = Command::new(env!("CARGO_BIN_EXE_argvus"));
  command
    .args(["launcher", "--tui"])
    .env("ARGVUS_APP_WINDOW", "argvus-launcher-tui")
    .env("ARGVUS_I18N_DIR", "../../resources/locales")
    .env("ARGVUS_CONFIG_HOME", root)
    .env("HOME", root)
    .env("XDG_CONFIG_HOME", root)
    .env("XDG_DATA_HOME", root)
    .env("XDG_DATA_DIRS", root)
    .env("XDG_CACHE_HOME", root)
    .env("XDG_STATE_HOME", root)
    .env("TERM", "xterm-256color")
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
  let result = (|| -> io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut screen = Vec::new();
    let mut buffer = [0; 4096];
    loop {
      match terminal.read(&mut buffer) {
        Ok(size) => screen.extend_from_slice(&buffer[..size]),
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
        Err(error) => return Err(error),
      }
      if String::from_utf8_lossy(&screen).contains("ARGVUS Lifetime Test") {
        break;
      }
      if Instant::now() >= deadline {
        return Err(io::Error::other(
          "launcher did not display the desktop entry",
        ));
      }
      std::thread::sleep(Duration::from_millis(10));
    }
    terminal.write_all(b"\r")?;

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
      if let Some(status) = child.try_wait()? {
        return if status.success() {
          Ok(())
        } else {
          Err(io::Error::other("launcher exited unsuccessfully"))
        };
      }
      if Instant::now() >= deadline {
        return Err(io::Error::other("launcher did not exit after Enter"));
      }
      std::thread::sleep(Duration::from_millis(10));
    }
  })();
  drop(terminal);
  if result.is_err() {
    let _ = child.kill();
    let _ = child.wait();
  }
  result?;

  let deadline = Instant::now() + Duration::from_secs(5);
  while Instant::now() < deadline {
    if fs::read_to_string(root.join("finished")).as_deref().ok() == Some("ready") {
      return Ok(());
    }
    std::thread::sleep(Duration::from_millis(10));
  }
  Err(io::Error::other(
    "the desktop application did not survive terminal shutdown",
  ))
}

#[test]
fn universal_session_isolates_failed_providers_and_keeps_query_sequences() {
  let temporary = tempfile::tempdir().unwrap();
  let root = temporary.path();
  let config = root.join("config");
  let modules = config.join("argvus/config");
  fs::create_dir_all(&modules).unwrap();
  // The projects provider runs before SSH and can call a host-configured
  // ARGVUS_CONFIG_BIN. Only enable the providers exercised by this test.
  fs::write(
    modules.join("launcher.json"),
    json!({"sources":["settings","ssh","files"],"recent_files":false,"index_enabled":true})
      .to_string(),
  )
  .unwrap();
  let document = root.join("Relatório de férias.txt");
  fs::write(&document, "").unwrap();
  let commands = root.join("commands");
  fs::create_dir(&commands).unwrap();
  executable(
    &commands.join("control-center"),
    "#!/bin/sh\nprintf '%s\\n' '[{\"id\":\"audio.input\",\"title\":\"Microfone\",\"route\":\"audio/input\",\"keywords\":[\"microfone\"]}]'\n",
  );
  // A provider failure must not prevent other sources from answering queries.
  executable(&commands.join("ssh"), "#!/bin/sh\nexit 1\n");
  executable(
    &commands.join("xdg-open"),
    "#!/bin/sh\nprintf '%s' \"$1\" > \"$HOME/opened\"\n",
  );
  let catalogs = Path::new("../../resources/locales");
  let diagnostics = root.join("launcher.stderr");
  let mut child = Command::new(env!("CARGO_BIN_EXE_argvus"))
    .args(["launcher-engine", "serve"])
    .env("HOME", root)
    .env("ARGVUS_CONFIG_HOME", &config)
    .env("XDG_CONFIG_HOME", &config)
    .env_remove("ARGVUS_CONFIG_BIN")
    .env("XDG_CACHE_HOME", root.join("cache"))
    .env("ARGVUS_SYSTEM_CONFIG", root.join("system"))
    .env("ARGVUS_COMMANDS_DIR", &commands)
    .env("ARGVUS_I18N_DIR", catalogs)
    .env("LANG", "pt_BR.UTF-8")
    .env("PATH", &commands)
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(fs::File::create(&diagnostics).unwrap())
    .spawn()
    .unwrap();
  let mut input = child.stdin.take().unwrap();
  let output = child.stdout.take().unwrap();
  let (sender, receiver) = mpsc::channel();
  let reader = std::thread::spawn(move || {
    for line in BufReader::new(output).lines() {
      let value: Value =
        serde_json::from_str(&line.unwrap()).expect("stdout must contain JSON only");
      if sender.send(value).is_err() {
        break;
      }
    }
  });
  let result = (|| {
    let mut failed = false;
    let mut found = false;
    writeln!(
      input,
      "{}",
      json!({"op":"query","sequence":10,"query":"microfone"})
    )
    .unwrap();
    for _ in 0..25 {
      let value = receiver
        .recv_timeout(Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
      if value["event"] == "error" && value["source"] == "ssh" {
        failed = true;
      }
      if value["event"] == "results"
        && value["sequence"] == 10
        && value["entries"].as_array().is_some_and(|entries| {
          entries
            .iter()
            .any(|entry| entry["id"] == "settings:audio.input")
        })
      {
        found = true;
      }
      if failed && found {
        break;
      }
    }
    if !failed || !found {
      return Err("missing provider isolation or microphone result".into());
    }
    writeln!(
      input,
      "{}",
      json!({"op":"query","sequence":11,"query":"zzzz-no-match"})
    )
    .unwrap();
    loop {
      let value = receiver
        .recv_timeout(Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
      if value["event"] == "results" && value["sequence"] == 11 {
        if value["entries"]
          .as_array()
          .is_none_or(|entries| !entries.is_empty())
        {
          return Err("stale results survived latest query".into());
        }
        break;
      }
    }
    writeln!(
      input,
      "{}",
      json!({"op":"query","sequence":12,"query":"relatorio de ferias","category":"files"})
    )
    .unwrap();
    loop {
      let value = receiver
        .recv_timeout(Duration::from_secs(5))
        .map_err(|error| error.to_string())?;
      if value["sequence"] == 12
        && value["entries"].as_array().is_some_and(|entries| {
          entries.iter().any(|entry| {
            entry["title"] == "Relatório de férias.txt" && entry["action"]["kind"] == "file"
          })
        })
      {
        break;
      }
    }
    writeln!(
      input,
      "{}",
      json!({"op":"query","sequence":13,"query":"relatorio","category":"applications"})
    )
    .unwrap();
    loop {
      let value = receiver
        .recv_timeout(Duration::from_secs(5))
        .map_err(|error| error.to_string())?;
      if value["sequence"] == 13 {
        assert_eq!(value["entries"], json!([]));
        break;
      }
    }
    writeln!(
      input,
      "{}",
      json!({"op":"query","sequence":14,"query":"relatorio","category":""})
    )
    .unwrap();
    let file_id = loop {
      let value = receiver
        .recv_timeout(Duration::from_secs(5))
        .map_err(|error| error.to_string())?;
      if value["sequence"] == 14
        && let Some(entries) = value["entries"].as_array()
        && let Some(file) = entries
          .iter()
          .find(|entry| entry["action"]["kind"] == "file")
      {
        break file["id"].clone();
      }
    };
    writeln!(input, "{}", json!({"op":"activate","id":file_id})).unwrap();
    loop {
      let value = receiver
        .recv_timeout(Duration::from_secs(5))
        .map_err(|error| error.to_string())?;
      if value["event"] == "close" {
        break;
      }
    }
    assert_eq!(
      fs::read_to_string(root.join("opened")).unwrap(),
      document.to_string_lossy()
    );
    writeln!(input, "{}", json!({"op":"clear_index"})).unwrap();
    loop {
      let value = receiver
        .recv_timeout(Duration::from_secs(5))
        .map_err(|error| error.to_string())?;
      if value["event"] == "ready" && value["settings"]["index_paused"] == true {
        break;
      }
    }
    assert!(!root.join("cache/argvus/launcher/index.sqlite3").exists());
    writeln!(input, "{}", json!({"op":"suspend"})).unwrap();
    loop {
      match receiver.recv_timeout(Duration::from_secs(5)) {
        Ok(_) => {}
        Err(mpsc::RecvTimeoutError::Disconnected) => break,
        Err(error) => return Err(format!("launcher did not exit on suspend: {error}")),
      }
    }
    Ok::<_, String>(())
  })();
  drop(input);
  if result.is_err() {
    let _ = child.kill();
  }
  let status = child.wait().unwrap();
  reader.join().unwrap();
  let diagnostics = fs::read_to_string(diagnostics).unwrap();
  assert!(
    result.is_ok(),
    "{result:?}\nlauncher stderr:\n{diagnostics}"
  );
  assert!(
    status.success(),
    "{status}\nlauncher stderr:\n{diagnostics}"
  );
}
