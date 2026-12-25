//! Direct DRM/KMS transition surface used while greetd changes compositors.
//!
//! The normal ARGVUS splash is a Wayland client and therefore cannot render
//! while the greeter compositor has already exited and the user compositor has
//! not acquired the display yet. This small process owns a DRM dumb buffer for
//! that exact interval and releases it through a private handoff socket.

use std::{
  fs::{self, OpenOptions},
  io::{self, BufRead, BufReader, Write},
  os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd},
  os::unix::fs::PermissionsExt,
  os::unix::net::{UnixListener, UnixStream},
  path::{Path, PathBuf},
  thread,
  time::{Duration, Instant},
};

use argvus_loading_theme_core::{
  DEFAULT_ACCENT, DEFAULT_BACKGROUND, hex_to_rgb, spinner, theme_colors,
};
use clap::Parser;

mod control;
mod drawing;
mod drm;
mod outputs;
mod overlay;
mod surface;
mod timing;
mod wayland;

use control::{ClientPolicy, Clients, prepare_socket, send_command};
use drawing::Palette;
use drm::drmDropMaster;
use outputs::{Acquisition, acquire_card, open_observers};
use overlay::{hold_frames, prepare_overlays, show_overlays};
use surface::{Surface, prepare_surfaces, present_all};
use timing::mark;

const DEFAULT_SOCKET: &str = "/run/argvus-greeter/handoff.sock";
/// Login marks on `CLOCK_MONOTONIC`, shared with the greeter. The journal and
/// the session log use the same clock, so one login can be timed end to end.
const TIMING_LOG: &str = "/run/argvus-greeter/timing.log";
const DEFAULT_THEME: &str = "argvus-dark";
/// How often the surface redraws the spinner and checks for commands.
const POLL_DELAY: Duration = Duration::from_millis(10);
/// How long the surface owns the display without a `release`. A session that
/// fails before asking for it must not keep every other compositor out.
const RELEASE_TIMEOUT: Duration = Duration::from_secs(15);
/// How long the last frame stays on screen after a release while the user
/// compositor takes over the output.
const REPLACEMENT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the overlay stays over the user compositor once it has replaced
/// the primary plane, when the session spinner never sends `retire`.
const RETIRE_TIMEOUT: Duration = Duration::from_secs(3);
/// Interval between the attempts to become DRM master. Each attempt is one
/// `open`, and every millisecond the output spends between two masters is a
/// frame that nobody draws.
const MASTER_POLL: Duration = Duration::from_millis(1);
const ACK_TIMEOUT: Duration = Duration::from_secs(20);
/// How long a client may take to send its command line before the surface
/// disconnects it. Nothing waits for the client meanwhile.
const CLIENT_TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Debug, Parser)]
#[command(name = "argvus-greeter-handoff")]
struct Cli {
  /// Unix socket used by argvus-session to update the theme and release DRM.
  #[arg(long, default_value = DEFAULT_SOCKET)]
  socket: PathBuf,
  /// UID authenticated by the greeter; only it, the helper owner and root may control the surface.
  #[arg(long, hide = true)]
  session_uid: Option<u32>,
  /// Initial theme used before the authenticated session publishes its theme.
  #[arg(long, default_value = DEFAULT_THEME)]
  theme: String,
  /// The user's accent (`#rrggbb`), as the greeter passes it to the GTK splash.
  #[arg(long)]
  accent: Option<String>,
  /// Client mode: sends one command (`release` or `theme=NAME`) to the running
  /// surface, waits for its acknowledgement and exits. Without a running
  /// surface this does nothing and succeeds.
  #[arg(long, value_name = "COMMAND")]
  send: Option<String>,
  /// Wayland mode: draws the same spinner as a layer-shell overlay on the
  /// compositor of `WAYLAND_DISPLAY`, until SIGTERM or until the compositor
  /// goes away. Fails when it cannot connect, so the caller can retry.
  #[arg(long, conflicts_with = "send")]
  wayland: bool,
  /// Wayland mode: writes `READY` to this inherited descriptor once every
  /// output has shown its first frame.
  #[arg(long, requires = "wayland")]
  ready_fd: Option<i32>,
  /// Wayland mode: once every output has shown its first frame, sends
  /// `retire` to the DRM handoff surface, which then removes the overlay that
  /// hid the compositor's first frames.
  #[arg(long, requires = "wayland")]
  retire_handoff: bool,
}

fn main() -> io::Result<()> {
  let cli = Cli::parse();
  if let Some(command) = cli.send.as_deref() {
    return send_command(&cli.socket, command);
  }
  if cli.wayland {
    let palette = Palette::new(&cli.theme, cli.accent.as_deref().and_then(hex_to_rgb));
    return wayland::run(palette, cli.ready_fd, cli.retire_handoff);
  }
  let listener = prepare_socket(&cli.socket)?;
  let outcome = run_drm(&cli, &listener);
  let _ = fs::remove_file(&cli.socket);
  outcome
}

fn run_drm(cli: &Cli, listener: &UnixListener) -> io::Result<()> {
  let mut clients = Clients::new(ClientPolicy::current(cli.session_uid));
  let user_accent = cli.accent.as_deref().and_then(hex_to_rgb);
  let mut palette = Palette::new(&cli.theme, user_accent);
  let prepared_palette = palette;
  mark("handoff.waiting-for-master");
  let (cards, mut observers) = open_observers()?;
  // Finding the outputs and painting their first frames need no DRM master,
  // so they happen before the wait and the outputs get their frames as soon as
  // the greeter compositor lets go of them. The buffers belong to the
  // observer's descriptor, which stays open until this function returns.
  let prepared = observers.iter().find_map(|observer| {
    let fd = observer.file.as_raw_fd();
    prepare_surfaces(fd, &palette)
      .ok()
      .map(|surfaces| (fd, surfaces))
  });
  if let Some((fd, surfaces)) = &prepared {
    for surface in surfaces {
      mark(&format!(
        "handoff.prepared fd={fd} crtc={}",
        surface.output.crtc_id
      ));
    }
  }
  let preferred_fd = prepared.as_ref().map(|(fd, _)| *fd);
  let acquisition = acquire_card(
    &cards,
    &mut observers,
    preferred_fd,
    listener,
    &mut clients,
    &mut palette,
  );
  // Declared before the surfaces, so it closes after their buffers are gone.
  let card = match acquisition {
    Ok(Acquisition::Acquired(card)) => card,
    Ok(Acquisition::Released(mut stream)) => {
      // Closing every descriptor also relinquishes master if a card became
      // master implicitly when opened. Never acknowledge before that cleanup.
      drop(prepared);
      drop(observers);
      return stream.write_all(b"released\n");
    }
    Err(error) => {
      mark(&format!("handoff.acquisition-failed error={error}"));
      return Err(error);
    }
  };
  let fd = card.as_raw_fd();
  mark(&format!("handoff.master-acquired fd={fd}"));

  let mut surfaces = match prepared {
    Some((source, surfaces)) => surfaces_on(fd, source, surfaces, &palette)?,
    None => prepare_surfaces(fd, &palette)?,
  };
  // Theme commands can arrive during acquisition. Avoid repainting the whole
  // background on the normal path, where it was already prepared off-screen.
  if palette != prepared_palette {
    for surface in &mut surfaces {
      surface.repaint(&palette);
    }
  }
  present_all(fd, &mut surfaces, &palette)?;
  mark("handoff.first-frame");
  clients.first_frame();
  prepare_overlays(fd, &mut surfaces, &palette);
  let mut stream = wait_for_release(
    listener,
    &mut clients,
    &mut palette,
    RELEASE_TIMEOUT,
    |palette, theme_changed| {
      for surface in &mut surfaces {
        if theme_changed {
          surface.repaint(palette);
        } else {
          surface.draw(palette);
        }
      }
    },
  )?;
  show_overlays(fd, &mut surfaces, &palette);
  unsafe {
    drmDropMaster(fd);
  }
  mark("handoff.master-dropped");
  // The release is acknowledged only after DRM master has been dropped, so
  // the caller can start the user compositor without racing this process.
  let _ = stream.write_all(b"released\n");
  hold_frames(fd, listener, &mut clients, &mut surfaces, &palette);
  Ok(())
}

/// The surfaces prepared on `source`, ready to be shown through `fd`. Fails
/// only when none of them can move.
fn surfaces_on(
  fd: RawFd,
  source: RawFd,
  surfaces: Vec<Surface>,
  palette: &Palette,
) -> io::Result<Vec<Surface>> {
  if source == fd {
    return Ok(surfaces);
  }
  let mut failure = None;
  let moved: Vec<_> = surfaces
    .into_iter()
    .filter_map(|surface| {
      surface
        .move_to(fd, palette)
        .map_err(|error| failure = Some(error))
        .ok()
    })
    .collect();
  match failure {
    Some(error) if moved.is_empty() => Err(error),
    _ => Ok(moved),
  }
}

/// Serves clients until one asks for the display and returns its connection,
/// still to be answered. Fails with `TimedOut` when nobody asks in `timeout`.
///
/// `draw` runs once per poll, the last one included, with the palette and
/// whether a client changed it.
fn wait_for_release(
  listener: &UnixListener,
  clients: &mut Clients,
  palette: &mut Palette,
  timeout: Duration,
  mut draw: impl FnMut(&Palette, bool),
) -> io::Result<UnixStream> {
  let deadline = Instant::now() + timeout;
  loop {
    let previous = *palette;
    if let Some(stream) = clients.poll_release(listener, palette) {
      mark("handoff.release-received");
      draw(palette, *palette != previous);
      return Ok(stream);
    }
    if Instant::now() >= deadline {
      mark("handoff.release-timeout");
      return Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "no session asked for the display",
      ));
    }
    draw(palette, *palette != previous);
    thread::sleep(POLL_DELAY);
  }
}

#[cfg(test)]
mod tests;
