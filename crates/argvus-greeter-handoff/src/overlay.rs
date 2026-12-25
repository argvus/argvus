//! Overlay planes that keep the spinner on screen while the user compositor takes over the display.

use super::control::{Clients, Command, parse_command};
use super::drawing::{Palette, draw_spinner};
use super::drm::{DRM_FORMAT_XRGB8888, DumbBuffer};
use super::drm::{
  drmModeFreePlane, drmModeFreePlaneResources, drmModeFreeResources, drmModeGetPlane,
  drmModeGetPlaneResources, drmModeGetResources, drmModeSetPlane,
};
use super::outputs::crtc_state;
use super::surface::{Surface, painted_buffer};
use super::timing::{mark, monotonic_millis};
use super::*;

/// A copy of the last frame for an overlay plane of the output's CRTC. The
/// user compositor only drives the primary and cursor planes, so the overlay
/// stays on screen through its first modeset. Dropping it removes the
/// framebuffer, and the kernel turns off that plane alone; that needs no DRM
/// master.
pub(super) struct Overlay {
  plane_id: u32,
  pub(super) buffer: DumbBuffer,
}

/// Paints an overlay for every surface that has a free plane. The session
/// waits for the answer to `release`, so this happens before the request.
pub(super) fn prepare_overlays(fd: RawFd, surfaces: &mut [Surface], palette: &Palette) {
  let mut planes = overlay_planes(fd);
  for surface in surfaces {
    let crtc_id = surface.output.crtc_id;
    let Some(plane_id) =
      crtc_index(fd, crtc_id).and_then(|index| take_overlay_plane(&mut planes, crtc_id, index))
    else {
      mark(&format!(
        "handoff.overlay-unavailable crtc={crtc_id} reason=no-free-plane"
      ));
      continue;
    };
    match painted_buffer(fd, surface.buffer.width, surface.buffer.height, palette) {
      Ok(buffer) => surface.overlay = Some(Overlay { plane_id, buffer }),
      Err(error) => mark(&format!(
        "handoff.overlay-unavailable crtc={crtc_id} errno={}",
        error.raw_os_error().unwrap_or_default()
      )),
    }
  }
}

/// Puts the prepared overlays on screen, which needs DRM master. A surface
/// whose overlay the driver refuses keeps only its primary plane.
pub(super) fn show_overlays(fd: RawFd, surfaces: &mut [Surface], palette: &Palette) {
  for surface in surfaces {
    let crtc_id = surface.output.crtc_id;
    if let Some(overlay) = &mut surface.overlay
      && !overlay.show(fd, crtc_id, palette)
    {
      surface.overlay = None;
    }
  }
}

impl Overlay {
  /// Returns whether the plane shows the overlay.
  fn show(&mut self, fd: RawFd, crtc_id: u32, palette: &Palette) -> bool {
    self.draw(palette);
    let (width, height) = (self.buffer.width, self.buffer.height);
    // Source coordinates are 16.16 fixed point.
    let result = unsafe {
      drmModeSetPlane(
        fd,
        self.plane_id,
        crtc_id,
        self.buffer.framebuffer,
        0,
        0,
        0,
        width,
        height,
        0,
        0,
        width << 16,
        height << 16,
      )
    };
    if result == 0 {
      mark(&format!(
        "handoff.overlay crtc={crtc_id} plane={}",
        self.plane_id
      ));
    } else {
      // libdrm returns the negated errno.
      mark(&format!(
        "handoff.overlay-unavailable crtc={crtc_id} errno={}",
        -result
      ));
    }
    result == 0
  }

  fn draw(&mut self, palette: &Palette) {
    draw_spinner(
      &mut self.buffer,
      palette,
      &spinner::frame(monotonic_millis()),
    );
  }
}

/// One overlay plane as `drmModeGetPlane` reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct OverlayPlane {
  pub(super) plane_id: u32,
  pub(super) crtc_id: u32,
  pub(super) possible_crtcs: u32,
  pub(super) xrgb8888: bool,
}

/// Reserves for `crtc_id`, at `crtc_index`, the first plane that can show an
/// XRGB8888 buffer on it and that no CRTC uses yet.
pub(super) fn take_overlay_plane(
  planes: &mut [OverlayPlane],
  crtc_id: u32,
  crtc_index: usize,
) -> Option<u32> {
  let plane = planes.iter_mut().find(|plane| {
    plane.crtc_id == 0
      && plane.xrgb8888
      && crtc_index < 32
      && plane.possible_crtcs & (1 << crtc_index) != 0
  })?;
  plane.crtc_id = crtc_id;
  Some(plane.plane_id)
}

/// The planes of `fd`. Without `DRM_CLIENT_CAP_UNIVERSAL_PLANES`, which this
/// surface never sets, the kernel lists only the overlay planes.
fn overlay_planes(fd: RawFd) -> Vec<OverlayPlane> {
  let resources = unsafe { drmModeGetPlaneResources(fd) };
  if resources.is_null() {
    return Vec::new();
  }
  let resources_ref = unsafe { &*resources };
  let planes = (0..resources_ref.count_planes as usize)
    .filter_map(|index| {
      let plane_id = unsafe { *resources_ref.planes.add(index) };
      let plane = unsafe { drmModeGetPlane(fd, plane_id) };
      if plane.is_null() {
        return None;
      }
      let plane_ref = unsafe { &*plane };
      // SAFETY: libdrm fills `formats` with `count_formats` values, and both
      // live until `drmModeFreePlane`.
      let formats = unsafe { list(plane_ref.formats, plane_ref.count_formats) };
      let info = OverlayPlane {
        plane_id,
        crtc_id: plane_ref.crtc_id,
        possible_crtcs: plane_ref.possible_crtcs,
        xrgb8888: formats.contains(&DRM_FORMAT_XRGB8888),
      };
      unsafe { drmModeFreePlane(plane) };
      Some(info)
    })
    .collect();
  unsafe { drmModeFreePlaneResources(resources) };
  planes
}

/// A list of libdrm, which is a null pointer when it is empty. A slice may
/// not be built from one, not even with length zero.
///
/// # Safety
///
/// A `values` that is not null must point to `count` values that stay valid
/// and unchanged for `'a`.
pub(super) unsafe fn list<'a>(values: *const u32, count: u32) -> &'a [u32] {
  if values.is_null() {
    return &[];
  }
  // SAFETY: the caller guarantees `count` valid values.
  unsafe { std::slice::from_raw_parts(values, count as usize) }
}

/// The position of `crtc_id` in the device's CRTC list, which is the bit
/// `possible_crtcs` uses for it.
fn crtc_index(fd: RawFd, crtc_id: u32) -> Option<usize> {
  let resources = unsafe { drmModeGetResources(fd) };
  if resources.is_null() {
    return None;
  }
  let resources_ref = unsafe { &*resources };
  let index = (0..resources_ref.count_crtcs as usize)
    .find(|&index| unsafe { *resources_ref.crtcs.add(index) } == crtc_id);
  unsafe { drmModeFreeResources(resources) };
  index
}

/// Why the frames leave the screen without a `retire`, if they have to.
pub(super) fn overlay_expired(
  elapsed: Duration,
  since_replaced: Option<Duration>,
) -> Option<&'static str> {
  match since_replaced {
    Some(since) if since >= RETIRE_TIMEOUT => Some("handoff.retire-timeout"),
    None if elapsed >= REPLACEMENT_TIMEOUT => Some("handoff.replacement-timeout"),
    _ => None,
  }
}

/// Keeps the released frames on screen, with the spinner animating, until the
/// user compositor covers them. Writing to the buffers needs no DRM master.
///
/// The compositor's first modeset scans out a buffer it has not drawn yet. An
/// overlay stays above it until the session spinner sends `retire`, which it
/// does once its own first frame is on every output. A surface without an
/// overlay ends when the compositor replaces its buffer; destroying that
/// buffer earlier would turn the output off. `overlay_expired` bounds both.
pub(super) fn hold_frames(
  fd: RawFd,
  listener: &UnixListener,
  clients: &mut Clients,
  surfaces: &mut [Surface],
  palette: &Palette,
) {
  let started = Instant::now();
  let mut replaced_at = None;
  loop {
    while let Some((mut stream, line)) = clients.next_command(listener) {
      let command = parse_command(&line);
      let _ = stream.write_all(match command {
        Command::Unknown => b"error\n".as_slice(),
        // Already released; a repeated request gets the same answer.
        Command::Release => b"released\n".as_slice(),
        Command::Theme(_) | Command::Ping | Command::Retire => b"ok\n".as_slice(),
      });
      if command == Command::Retire {
        mark("handoff.retired");
        return;
      }
    }
    for surface in surfaces.iter_mut().filter(|surface| !surface.is_replaced) {
      let crtc_id = surface.output.crtc_id;
      let framebuffer = crtc_state(fd, crtc_id).map(|(framebuffer, _)| framebuffer);
      if framebuffer != Some(surface.buffer.framebuffer) {
        mark(&format!("handoff.replaced-by-compositor crtc={crtc_id}"));
        surface.is_replaced = true;
      }
    }
    if replaced_at.is_none() && surfaces.iter().all(|surface| surface.is_replaced) {
      replaced_at = Some(Instant::now());
    }
    if replaced_at.is_some() && surfaces.iter().all(|surface| surface.overlay.is_none()) {
      return;
    }
    if let Some(event) = overlay_expired(started.elapsed(), replaced_at.map(|at| at.elapsed())) {
      mark(event);
      return;
    }
    for surface in surfaces.iter_mut() {
      match &mut surface.overlay {
        Some(overlay) => overlay.draw(palette),
        None if !surface.is_replaced => surface.draw(palette),
        None => {}
      }
    }
    thread::sleep(POLL_DELAY);
  }
}
