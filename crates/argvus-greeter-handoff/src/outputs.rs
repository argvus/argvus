//! DRM card, connector and CRTC discovery, and the wait for DRM master.

use super::control::Clients;
use super::drawing::Palette;
use super::drm::{Connector, ModeInfo};
use super::drm::{
  drmModeFreeConnector, drmModeFreeCrtc, drmModeFreeEncoder, drmModeFreeResources,
  drmModeGetConnector, drmModeGetConnectorCurrent, drmModeGetCrtc, drmModeGetEncoder,
  drmModeGetResources, drmSetMaster,
};
use super::timing::mark;
use super::*;

/// The mode the CRTC drives, when it has one.
pub(super) fn crtc_mode(fd: RawFd, crtc_id: u32) -> Option<ModeInfo> {
  let crtc = unsafe { drmModeGetCrtc(fd, crtc_id) };
  if crtc.is_null() {
    return None;
  }
  let mode = unsafe { ((*crtc).mode_valid != 0).then_some((*crtc).mode) };
  unsafe { drmModeFreeCrtc(crtc) };
  mode
}

/// The framebuffer the CRTC scans out and whether it has a mode set.
pub(super) fn crtc_state(fd: RawFd, crtc_id: u32) -> Option<(u32, bool)> {
  let crtc = unsafe { drmModeGetCrtc(fd, crtc_id) };
  if crtc.is_null() {
    return None;
  }
  let state = unsafe { ((*crtc).buffer_id, (*crtc).mode_valid != 0) };
  unsafe { drmModeFreeCrtc(crtc) };
  Some(state)
}

/// One CRTC as the handoff sees it while it waits for DRM master.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CrtcSample {
  pub(super) crtc_id: u32,
  pub(super) framebuffer: u32,
  pub(super) mode_valid: bool,
}

/// Remembers the last state of every CRTC, so the wait logs only the changes.
#[derive(Debug, Default)]
pub(super) struct CrtcWatch {
  pub(super) last: Vec<CrtcSample>,
}

impl CrtcWatch {
  /// The samples of `current` that differ from the previous call.
  pub(super) fn changes(&mut self, current: Vec<CrtcSample>) -> Vec<CrtcSample> {
    let changed = current
      .iter()
      .filter(|sample| !self.last.contains(sample))
      .copied()
      .collect();
    self.last = current;
    changed
  }
}

/// The framebuffer and mode state of every CRTC of `fd`. Reading it needs no
/// DRM master.
pub(super) fn crtc_samples(fd: RawFd) -> Vec<CrtcSample> {
  let resources = unsafe { drmModeGetResources(fd) };
  if resources.is_null() {
    return Vec::new();
  }
  let resources_ref = unsafe { &*resources };
  let samples = (0..resources_ref.count_crtcs)
    .filter_map(|index| {
      let crtc_id = unsafe { *resources_ref.crtcs.add(index as usize) };
      crtc_state(fd, crtc_id).map(|(framebuffer, mode_valid)| CrtcSample {
        crtc_id,
        framebuffer,
        mode_valid,
      })
    })
    .collect();
  unsafe { drmModeFreeResources(resources) };
  samples
}

/// A descriptor on one DRM card, held open for the whole wait for DRM master.
pub(super) struct Observer {
  pub(super) name: String,
  pub(super) file: fs::File,
  pub(super) watch: CrtcWatch,
}

/// The DRM cards, in name order, and one observer on each.
///
/// When the greeter compositor's descriptor is the last one to close, the
/// kernel restores the fbdev console mode, which blanks the output before this
/// process can draw. The observers keep the device open, and they read the
/// CRTCs, so the timing log shows whether the output stayed on between the two
/// masters.
pub(super) fn open_observers() -> io::Result<(Vec<PathBuf>, Vec<Observer>)> {
  let mut cards = fs::read_dir("/dev/dri")?
    .filter_map(Result::ok)
    .map(|entry| entry.path())
    .filter(|path| {
      path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("card"))
    })
    .collect::<Vec<_>>();
  cards.sort();
  let observers = cards
    .iter()
    .filter_map(|card| {
      let file = OpenOptions::new().read(true).write(true).open(card).ok()?;
      let name = card.file_name()?.to_string_lossy().into_owned();
      Some(Observer {
        name,
        file,
        watch: CrtcWatch::default(),
      })
    })
    .collect();
  Ok((cards, observers))
}

/// Waits until a descriptor on one of `cards` becomes DRM master and returns
/// it. An observer that becomes master is taken out of `observers`; its
/// descriptor is returned without being closed.
pub(super) fn acquire_card(
  cards: &[PathBuf],
  observers: &mut Vec<Observer>,
  preferred_fd: Option<RawFd>,
  listener: &UnixListener,
  clients: &mut Clients,
  palette: &mut Palette,
) -> io::Result<Acquisition> {
  acquire_card_with(
    cards,
    observers,
    preferred_fd,
    listener,
    clients,
    palette,
    |fd| {
      // SAFETY: the acquisition loop owns each descriptor until this call returns.
      if unsafe { drmSetMaster(fd) } == 0 {
        Ok(())
      } else {
        Err(io::Error::last_os_error())
      }
    },
  )
}

/// Keep the ioctl boundary injectable so tests can reproduce an unprivileged
/// descriptor that can never become master without switching a real VT.
pub(super) fn acquire_card_with(
  cards: &[PathBuf],
  observers: &mut Vec<Observer>,
  preferred_fd: Option<RawFd>,
  listener: &UnixListener,
  clients: &mut Clients,
  palette: &mut Palette,
  mut set_master: impl FnMut(RawFd) -> io::Result<()>,
) -> io::Result<Acquisition> {
  let deadline = Instant::now() + Duration::from_secs(15);
  let mut last_errors = std::collections::BTreeMap::new();
  let preferred_card = preferred_fd.and_then(|fd| {
    observers
      .iter()
      .find(|observer| observer.file.as_raw_fd() == fd)
      .map(|observer| observer.name.clone())
  });
  let reopen_cards: Vec<_> = cards
    .iter()
    .filter(|card| {
      preferred_card
        .as_deref()
        .is_none_or(|name| card.file_name() == Some(std::ffi::OsStr::new(name)))
    })
    .collect();
  loop {
    if let Some(stream) = clients.poll_release(listener, palette) {
      mark("handoff.release-before-master");
      return Ok(Acquisition::Released(stream));
    }
    for observer in observers.iter_mut() {
      for sample in observer
        .watch
        .changes(crtc_samples(observer.file.as_raw_fd()))
      {
        mark(&format!(
          "handoff.crtc card={} crtc={} fb={} mode_valid={}",
          observer.name, sample.crtc_id, sample.framebuffer, sample.mode_valid
        ));
      }
    }
    // An observer opened while no process held DRM master became master
    // itself, and then no new descriptor can.
    if let Some(index) = observers.iter().position(|observer| {
      if preferred_fd.is_some_and(|fd| fd != observer.file.as_raw_fd()) {
        return false;
      }
      let Err(error) = set_master(observer.file.as_raw_fd()) else {
        return true;
      };
      let errno = error.raw_os_error().unwrap_or_default();
      if last_errors.get(&observer.name) != Some(&errno) {
        last_errors.insert(observer.name.clone(), errno);
        mark(&format!(
          "handoff.master-unavailable card={} errno={errno}",
          observer.name
        ));
      }
      false
    }) {
      return Ok(Acquisition::Acquired(observers.swap_remove(index).file));
    }
    // An unprivileged observer opened while the compositor was master has
    // never been master itself: SET_MASTER returns EACCES even after a VT
    // switch. A fresh open becomes master implicitly once the compositor lets
    // go. Keep the observers open to preserve scanout, and reopen only the
    // GPU of the prepared outputs, whose buffers then move to the new
    // descriptor (`Surface::move_to`).
    for card in &reopen_cards {
      let Ok(file) = OpenOptions::new().read(true).write(true).open(card) else {
        continue;
      };
      let fd = file.as_raw_fd();
      if set_master(fd).is_ok() {
        mark(&format!(
          "handoff.master-reopened card={} fd={fd}",
          card.display()
        ));
        return Ok(Acquisition::Acquired(file));
      }
    }
    if Instant::now() >= deadline {
      return Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "DRM device did not become available",
      ));
    }
    thread::sleep(MASTER_POLL);
  }
}

pub(super) enum Acquisition {
  Acquired(fs::File),
  /// No descriptor was promoted to master; close observers before replying.
  Released(UnixStream),
}

/// An active CRTC, the mode it drives and the connectors it feeds. Mirrored
/// monitors share one CRTC.
#[derive(Clone)]
pub(super) struct Output {
  pub(super) crtc_id: u32,
  pub(super) connectors: Vec<u32>,
  pub(super) mode: ModeInfo,
}

impl Output {
  /// Width and height of a full-screen buffer.
  pub(super) fn size(&self) -> (u32, u32) {
    (self.mode.hdisplay.into(), self.mode.vdisplay.into())
  }
}

/// A connected monitor as libdrm reports it.
pub(super) struct ConnectedMonitor {
  pub(super) connector_id: u32,
  /// Zero while no CRTC feeds the connector.
  pub(super) crtc_id: u32,
  /// The first mode of the monitor's own list.
  pub(super) first_mode: Option<ModeInfo>,
}

/// The outputs that are on. The cached connector state comes first: the
/// compositor that just left has probed the connectors, and probing again
/// takes tens of milliseconds while the outputs wait for a frame.
pub(super) fn active_outputs(fd: RawFd) -> io::Result<Vec<Output>> {
  for get_connector in [drmModeGetConnectorCurrent, drmModeGetConnector] {
    let monitors = connected_monitors(fd, get_connector)?;
    let outputs = group_by_crtc(&monitors, |crtc_id| crtc_mode(fd, crtc_id));
    if !outputs.is_empty() {
      return Ok(outputs);
    }
  }
  Err(io::Error::new(
    io::ErrorKind::NotFound,
    "no active KMS output found",
  ))
}

/// One output per CRTC, in the mode the CRTC drives. The monitor's first mode
/// is only a fallback: when the greeter uses another one, it would cost a
/// modeset and a black screen. Monitors without a CRTC are off and stay off.
pub(super) fn group_by_crtc(
  monitors: &[ConnectedMonitor],
  current_mode: impl Fn(u32) -> Option<ModeInfo>,
) -> Vec<Output> {
  let mut outputs: Vec<Output> = Vec::new();
  for monitor in monitors.iter().filter(|monitor| monitor.crtc_id != 0) {
    if let Some(output) = outputs
      .iter_mut()
      .find(|output| output.crtc_id == monitor.crtc_id)
    {
      output.connectors.push(monitor.connector_id);
    } else if let Some(mode) = current_mode(monitor.crtc_id).or(monitor.first_mode) {
      outputs.push(Output {
        crtc_id: monitor.crtc_id,
        connectors: vec![monitor.connector_id],
        mode,
      });
    }
  }
  outputs
}

fn connected_monitors(
  fd: RawFd,
  get_connector: unsafe extern "C" fn(libc::c_int, u32) -> *mut Connector,
) -> io::Result<Vec<ConnectedMonitor>> {
  /// `DRM_MODE_CONNECTED`.
  const CONNECTED: libc::c_int = 1;
  let resources = unsafe { drmModeGetResources(fd) };
  if resources.is_null() {
    return Err(io::Error::last_os_error());
  }
  let resources_ref = unsafe { &*resources };
  let monitors = (0..resources_ref.count_connectors as usize)
    .filter_map(|index| unsafe {
      let connector_id = *resources_ref.connectors.add(index);
      let connector = get_connector(fd, connector_id);
      if connector.is_null() {
        return None;
      }
      let connector_ref = &*connector;
      let monitor = (connector_ref.connection == CONNECTED).then(|| ConnectedMonitor {
        connector_id,
        crtc_id: encoder_crtc(fd, connector_ref.encoder_id),
        first_mode: (connector_ref.count_modes > 0).then(|| *connector_ref.modes),
      });
      drmModeFreeConnector(connector);
      monitor
    })
    .collect();
  unsafe { drmModeFreeResources(resources) };
  Ok(monitors)
}

/// The CRTC that feeds an encoder, or zero.
fn encoder_crtc(fd: RawFd, encoder_id: u32) -> u32 {
  if encoder_id == 0 {
    return 0;
  }
  let encoder = unsafe { drmModeGetEncoder(fd, encoder_id) };
  if encoder.is_null() {
    return 0;
  }
  let crtc_id = unsafe { (*encoder).crtc_id };
  unsafe { drmModeFreeEncoder(encoder) };
  crtc_id
}
