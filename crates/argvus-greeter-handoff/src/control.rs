//! Commands of the private handoff socket (retire, release, hold) and the client that sends them.

use super::drawing::Palette;
use super::*;
use std::io::Read;

/// A request a client sends to the surface, one per connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Command<'a> {
  /// Changes the theme of the frame.
  Theme(&'a str),
  /// Answered once the surface draws, so a client can wait for its first frame.
  Ping,
  /// Drops DRM master for the user compositor.
  Release,
  /// The session spinner is on screen; the overlay can go.
  Retire,
  Unknown,
}

pub(super) fn parse_command(line: &str) -> Command<'_> {
  match line.trim() {
    "ping" => Command::Ping,
    "release" => Command::Release,
    "retire" => Command::Retire,
    other => other
      .strip_prefix("theme=")
      .map_or(Command::Unknown, Command::Theme),
  }
}

#[derive(Clone, Copy)]
pub(super) struct ClientPolicy {
  pub(super) owner_uid: u32,
  pub(super) session_uid: Option<u32>,
}

impl ClientPolicy {
  pub(super) fn allows(self, uid: u32) -> bool {
    uid == 0 || uid == self.owner_uid || self.session_uid == Some(uid)
  }

  fn authorize(self, stream: &UnixStream) -> io::Result<()> {
    let mut credentials = libc::ucred {
      pid: 0,
      uid: 0,
      gid: 0,
    };
    let mut length = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: both output pointers reference writable values of the advertised
    // size, and the stream owns a valid Unix socket for the duration of the call.
    let result = unsafe {
      libc::getsockopt(
        stream.as_raw_fd(),
        libc::SOL_SOCKET,
        libc::SO_PEERCRED,
        (&mut credentials as *mut libc::ucred).cast(),
        &mut length,
      )
    };
    if result != 0 {
      return Err(io::Error::last_os_error());
    }
    if length as usize != std::mem::size_of::<libc::ucred>() || !self.allows(credentials.uid) {
      return Err(io::Error::from(io::ErrorKind::PermissionDenied));
    }
    Ok(())
  }
  pub(super) fn current(session_uid: Option<u32>) -> Self {
    // SAFETY: geteuid has no pointer arguments or preconditions.
    Self {
      owner_uid: unsafe { libc::geteuid() },
      session_uid,
    }
  }
}

const MAX_COMMAND_BYTES: usize = 4096;
/// Clients whose command line has not arrived yet. One more drops the oldest.
const MAX_PENDING: usize = 16;

/// A client that has connected and passed authorization.
struct Pending {
  stream: UnixStream,
  received: Vec<u8>,
  deadline: Instant,
}

/// What reading a pending client gave.
enum Progress {
  Line(String),
  Waiting,
  Closed,
}

impl Pending {
  /// Takes what the client has sent so far, without waiting for more.
  fn read(&mut self) -> Progress {
    let mut chunk = [0; 512];
    loop {
      match self.stream.read(&mut chunk) {
        Ok(0) => return Progress::Closed,
        Ok(length) => self.received.extend_from_slice(&chunk[..length]),
        Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
          return if Instant::now() < self.deadline {
            Progress::Waiting
          } else {
            Progress::Closed
          };
        }
        Err(_) => return Progress::Closed,
      }
      let end = self.received.iter().position(|byte| *byte == b'\n');
      if end.unwrap_or(self.received.len()) >= MAX_COMMAND_BYTES {
        return Progress::Closed;
      }
      if let Some(end) = end {
        self.received.truncate(end);
        return String::from_utf8(std::mem::take(&mut self.received))
          .map_or(Progress::Closed, Progress::Line);
      }
    }
  }
}

/// The clients of the command socket.
///
/// Nothing here waits: the surface animates and tries to become DRM master
/// between two calls, so a silent client must not hold it.
pub(super) struct Clients {
  policy: ClientPolicy,
  pending: Vec<Pending>,
  /// A ping that arrived before the first frame.
  ping: Option<UnixStream>,
  is_drawing: bool,
  accept_errno: Option<i32>,
}

impl Clients {
  pub(super) fn new(policy: ClientPolicy) -> Self {
    Self {
      policy,
      pending: Vec::new(),
      ping: None,
      is_drawing: false,
      accept_errno: None,
    }
  }

  /// Authenticates a client before any of its bytes is read. Filesystem
  /// access permits the greeter and a different session UID to connect;
  /// SO_PEERCRED is the authorization boundary.
  pub(super) fn admit(&mut self, stream: UnixStream) -> io::Result<()> {
    self.policy.authorize(&stream)?;
    stream.set_nonblocking(true)?;
    if self.pending.len() == MAX_PENDING {
      self.pending.remove(0);
    }
    self.pending.push(Pending {
      stream,
      received: Vec::new(),
      deadline: Instant::now() + CLIENT_TIMEOUT,
    });
    Ok(())
  }

  /// The next complete command line and its connection, still to be answered.
  pub(super) fn next_command(&mut self, listener: &UnixListener) -> Option<(UnixStream, String)> {
    self.accept(listener);
    let mut index = 0;
    while let Some(client) = self.pending.get_mut(index) {
      match client.read() {
        Progress::Waiting => index += 1,
        Progress::Closed => {
          self.pending.remove(index);
        }
        Progress::Line(line) => return Some((self.pending.remove(index).stream, line)),
      }
    }
    None
  }

  fn accept(&mut self, listener: &UnixListener) {
    // Bounded, so a client that keeps connecting cannot hold the surface.
    for _ in 0..MAX_PENDING {
      match listener.accept() {
        // An unauthorized client is only disconnected.
        Ok((stream, _)) => {
          let _ = self.admit(stream);
        }
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => return,
        // Running out of descriptors or a client that gave up passes; the
        // next call tries again. The log gets each error once.
        Err(error) => {
          let errno = error.raw_os_error();
          if self.accept_errno != errno {
            self.accept_errno = errno;
            mark(&format!("handoff.accept-failed error={error}"));
          }
          return;
        }
      }
    }
  }

  /// Serves clients until one asks for the display. Its connection comes back
  /// still open, so the acknowledgement can follow the end of DRM master.
  pub(super) fn poll_release(
    &mut self,
    listener: &UnixListener,
    palette: &mut Palette,
  ) -> Option<UnixStream> {
    while let Some((mut stream, line)) = self.next_command(listener) {
      let answer: &[u8] = match parse_command(&line) {
        Command::Release => return Some(stream),
        // A ping must not acknowledge a frame that is not on screen yet. Only
        // one is kept, even when a client pings again and again.
        Command::Ping if !self.is_drawing => {
          self.ping = Some(stream);
          continue;
        }
        Command::Theme(theme) => {
          *palette = palette.with_theme(theme);
          b"ok\n"
        }
        // Nothing is on an overlay before the release.
        Command::Ping | Command::Retire => b"ok\n",
        Command::Unknown => b"error\n",
      };
      let _ = stream.write_all(answer);
    }
    None
  }

  /// Answers the waiting ping: the first frame is on screen.
  pub(super) fn first_frame(&mut self) {
    self.is_drawing = true;
    if let Some(mut ping) = self.ping.take() {
      let _ = ping.write_all(b"ok\n");
    }
  }
}

/// Sends one command to the running surface and waits for its acknowledgement.
/// A missing socket means no surface is running, which is not an error.
pub(super) fn send_command(socket: &Path, command: &str) -> io::Result<()> {
  let mut stream = match UnixStream::connect(socket) {
    Ok(stream) => stream,
    Err(error)
      if matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
      ) =>
    {
      return Ok(());
    }
    Err(error) => return Err(error),
  };
  stream.set_read_timeout(Some(ACK_TIMEOUT))?;
  writeln!(stream, "{command}")?;
  let mut acknowledgement = String::new();
  BufReader::new(&mut stream).read_line(&mut acknowledgement)?;
  if acknowledgement.trim().is_empty() {
    return Err(io::Error::new(
      io::ErrorKind::UnexpectedEof,
      "handoff surface closed without acknowledging the command",
    ));
  }
  if !matches!(acknowledgement.trim(), "ok" | "released") {
    return Err(io::Error::from(io::ErrorKind::PermissionDenied));
  }
  Ok(())
}

pub(super) fn prepare_socket(path: &Path) -> io::Result<UnixListener> {
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent)?;
  }
  let _ = fs::remove_file(path);
  let listener = UnixListener::bind(path)?;
  fs::set_permissions(path, fs::Permissions::from_mode(0o666))?;
  listener.set_nonblocking(true)?;
  Ok(listener)
}
