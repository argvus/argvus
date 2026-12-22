//! Clipboard access for the terminal pickers.
use std::{
  io::{self, Write},
  process::{Command, Stdio},
};

/// Copies `text` with `wl-copy`, which keeps serving it after this process ends.
///
/// # Errors
///
/// Returns an error when `wl-copy` cannot run or refuses the text.
pub fn copy(text: &str) -> io::Result<()> {
  // A descriptor inherited from the terminal would keep its window open.
  let mut tool = Command::new("wl-copy")
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()?;
  let written = match tool.stdin.take() {
    Some(mut input) => input.write_all(text.as_bytes()),
    None => Err(io::Error::other("wl-copy has no input")),
  };
  let status = tool.wait()?;
  written?;
  if status.success() {
    Ok(())
  } else {
    Err(io::Error::other(format!("wl-copy: {status}")))
  }
}
