//! Runs a command and forwards its output line by line, so long operations show live progress.

use super::*;

/// Package subprocesses either preserve the legacy captured output or inherit
/// the controlling PTY, including input and prompts without a trailing newline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum CommandIo {
  Captured,
  Terminal,
}

impl CommandIo {
  pub(in super::super) fn run(self, program: &str, args: &[&str]) -> Result<(), String> {
    match self {
      Self::Captured => stream_command(program, args),
      Self::Terminal => {
        let status = argvus_control_center_core::process::command(program)
          .args(args)
          .stdin(Stdio::inherit())
          .stdout(Stdio::inherit())
          .stderr(Stdio::inherit())
          .status()
          .map_err(|error| format!("{program}: {error}"))?;
        if status.success() {
          Ok(())
        } else {
          Err(format!("{program} exited with {status}"))
        }
      }
    }
  }
}

pub(super) fn locate_command(names: &[&str]) -> Option<PathBuf> {
  std::env::var_os("PATH").and_then(|path| {
    std::env::split_paths(&path)
      .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
      .find(|candidate| candidate.is_file())
  })
}

pub(in super::super) fn stream_command(command: &str, args: &[&str]) -> Result<(), String> {
  stream_command_display(command, Path::new(command), args)
}

pub(super) fn stream_command_path(command: &Path, args: &[&str]) -> Result<(), String> {
  stream_command_display(&command.display().to_string(), command, args)
}

pub(super) fn stream_command_display(
  display: &str,
  command: &Path,
  args: &[&str],
) -> Result<(), String> {
  let mut child = argvus_control_center_core::process::command(command)
    .args(args)
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .map_err(|error| format!("{display}: {error}"))?;
  let stdout = child
    .stdout
    .take()
    .ok_or_else(|| format!("{display}: stdout was not captured"))?;
  let stderr = child
    .stderr
    .take()
    .ok_or_else(|| format!("{display}: stderr was not captured"))?;
  let stdout_forwarder = std::thread::spawn(move || forward_lines(BufReader::new(stdout)));
  let stderr_forwarder = std::thread::spawn(move || forward_lines(BufReader::new(stderr)));
  let status = child
    .wait()
    .map_err(|error| format!("{display}: {error}"))?;
  let stdout_lines = stdout_forwarder.join().unwrap_or_default();
  let stderr_lines = stderr_forwarder.join().unwrap_or_default();
  let any_output = !stdout_lines.is_empty() || !stderr_lines.is_empty();
  if status.success() {
    if !any_output {
      println!("ok");
    }
    Ok(())
  } else {
    let stderr = stderr_lines.concat().trim().to_string();
    Err(if stderr.is_empty() {
      format!("{display} exited with {status}")
    } else {
      stderr
    })
  }
}

/// Forwards `pipe` until the command closes it. Lines are read as bytes: output
/// that is not UTF-8 must not end the loop, because closing the pipe early
/// breaks a command that is still writing (`mkinitcpio`, `grub-mkconfig`).
pub(super) fn forward_lines(mut pipe: impl BufRead) -> Vec<String> {
  let mut lines = Vec::new();
  let mut bytes = Vec::new();
  loop {
    bytes.clear();
    match pipe.read_until(b'\n', &mut bytes) {
      Ok(0) => break,
      Ok(_) => {
        let line = String::from_utf8_lossy(&bytes).into_owned();
        let stdout = std::io::stdout();
        let mut handle = stdout.lock();
        let _ = handle.write_all(line.as_bytes());
        let _ = handle.flush();
        lines.push(line);
      }
      Err(_) => break,
    }
  }
  lines
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn invalid_utf8_does_not_stop_the_output_of_the_command() {
    let (reader, mut writer) = std::io::pipe().unwrap();
    let command = std::thread::spawn(move || -> std::io::Result<()> {
      writer.write_all(b"caf\xe9\n")?;
      // More than a pipe buffer, so a reader that stopped breaks the command.
      for _ in 0..4096 {
        writer.write_all(b"building the boot image\n")?;
      }
      writer.write_all(b"done")
    });
    let lines = forward_lines(BufReader::new(reader));
    command
      .join()
      .unwrap()
      .expect("the command must be able to write all its output");
    assert_eq!(lines.len(), 4098);
    assert_eq!(lines[0], "caf\u{fffd}\n");
    assert_eq!(lines[4097], "done", "a last line without a newline is kept");
  }
}
