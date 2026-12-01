use std::{
  io::Write,
  process::{Command, Stdio},
};

pub fn copy_sensitive(secret: &str) -> std::io::Result<()> {
  let mut child = Command::new("wl-copy")
    .args(["--sensitive", "--type", "text/plain;charset=utf-8"])
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()?;
  let written = child
    .stdin
    .take()
    .ok_or_else(|| std::io::Error::other("clipboard input unavailable"))
    .and_then(|mut input| input.write_all(secret.as_bytes()));
  let status = child.wait()?;
  written?;
  if status.success() {
    Ok(())
  } else {
    Err(std::io::Error::other("clipboard copy failed"))
  }
}
