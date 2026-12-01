//! Private connection to the Kitty watcher in the target process.

use serde_json::{Value, json};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const TIMEOUT: Duration = Duration::from_millis(250);

pub(super) fn request(window: &Value, windows: &[Value]) -> bool {
  try_request(window, windows).unwrap_or(false)
}

fn try_request(window: &Value, windows: &[Value]) -> Option<bool> {
  let pid = window["pid"].as_u64().filter(|pid| *pid > 0)?;
  let class = window["initialClass"]
    .as_str()
    .filter(|class| !class.is_empty())?;
  let stable_id = window["stableId"].as_str().filter(|id| !id.is_empty())?;
  if window["xwayland"] != false
    || window["mapped"] != true
    || windows
      .iter()
      .filter(|other| other["pid"] == pid && other["initialClass"] == class)
      .count()
      != 1
  {
    return None;
  }

  let directory = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("argvus-kitty");
  let mut socket = UnixStream::connect(directory.join(format!("{pid}.sock"))).ok()?;
  let mut peer: libc::ucred = unsafe { std::mem::zeroed() };
  let mut size = std::mem::size_of_val(&peer) as libc::socklen_t;
  // The socket credential is supplied by the kernel, independently of its path.
  if unsafe {
    libc::getsockopt(
      std::os::fd::AsRawFd::as_raw_fd(&socket),
      libc::SOL_SOCKET,
      libc::SO_PEERCRED,
      (&raw mut peer).cast(),
      &raw mut size,
    )
  } != 0
    || u64::try_from(peer.pid).ok()? != pid
  {
    return None;
  }
  socket.set_read_timeout(Some(TIMEOUT)).ok()?;
  socket.set_write_timeout(Some(TIMEOUT)).ok()?;
  let deadline = (SystemTime::now().duration_since(UNIX_EPOCH).ok()? + TIMEOUT).as_millis();
  let request = json!({
    "class": class, "address": window["address"], "stable_id": stable_id,
    "signature": std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?, "deadline": deadline,
  });
  writeln!(socket, "{request}").ok()?;
  socket.shutdown(std::net::Shutdown::Write).ok()?;
  let mut reply = [0];
  socket.read_exact(&mut reply).ok()?;
  Some(reply == [1])
}
