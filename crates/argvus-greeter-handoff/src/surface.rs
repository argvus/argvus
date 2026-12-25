//! The frame on each active output: prepared off-screen, presented once this process is DRM master.

use super::drawing::{Palette, draw_background, draw_spinner};
use super::drm::{DumbBuffer, ModeInfo, drmModePageFlip, drmModeSetCrtc, drmModeSetCursor};
use super::outputs::{Output, active_outputs, crtc_mode, crtc_state};
use super::overlay::Overlay;
use super::timing::{mark, monotonic_millis};
use super::*;

/// One output and the buffer it shows.
pub(super) struct Surface {
  pub(super) output: Output,
  pub(super) buffer: DumbBuffer,
  pub(super) overlay: Option<Overlay>,
  /// Whether the user compositor shows its own frame on this output.
  pub(super) is_replaced: bool,
}

/// Paints a frame for every active output of the card. None of this needs DRM
/// master. An output that fails is left out; the others still get a frame.
pub(super) fn prepare_surfaces(fd: RawFd, palette: &Palette) -> io::Result<Vec<Surface>> {
  let mut surfaces = Vec::new();
  let mut failure = None;
  for output in active_outputs(fd)? {
    let (width, height) = output.size();
    match painted_buffer(fd, width, height, palette) {
      Ok(buffer) => surfaces.push(Surface {
        output,
        buffer,
        overlay: None,
        is_replaced: false,
      }),
      Err(error) => failure = Some(error),
    }
  }
  match failure {
    Some(error) if surfaces.is_empty() => Err(error),
    _ => Ok(surfaces),
  }
}

/// A buffer that already holds the background and the spinner. A new buffer
/// is black, and showing it like that flashes between two spinner frames.
pub(super) fn painted_buffer(
  fd: RawFd,
  width: u32,
  height: u32,
  palette: &Palette,
) -> io::Result<DumbBuffer> {
  let mut buffer = DumbBuffer::create(fd, width, height)?;
  draw_background(&mut buffer, palette);
  draw_spinner(&mut buffer, palette, &spinner::frame(monotonic_millis()));
  Ok(buffer)
}

/// Shows the first frame on every output and drops the surfaces whose output
/// refuses it. Fails only when no output shows a frame.
pub(super) fn present_all(
  fd: RawFd,
  surfaces: &mut Vec<Surface>,
  palette: &Palette,
) -> io::Result<()> {
  let mut failure = None;
  surfaces.retain_mut(|surface| match surface.present(fd, palette) {
    Ok(()) => true,
    Err(error) => {
      mark(&format!(
        "handoff.present-failed crtc={} error={error}",
        surface.output.crtc_id
      ));
      failure = Some(error);
      false
    }
  });
  match failure {
    Some(error) if surfaces.is_empty() => Err(error),
    _ => Ok(()),
  }
}

impl Surface {
  /// Moves the surface to the descriptor that became DRM master. The driver
  /// may refuse to share the buffer; a new one is painted then.
  pub(super) fn move_to(self, fd: RawFd, palette: &Palette) -> io::Result<Self> {
    let (width, height) = self.output.size();
    let buffer = self.buffer.share_with(fd).or_else(|error| {
      mark(&format!("handoff.share-failed error={error}"));
      painted_buffer(fd, width, height, palette)
    })?;
    Ok(Self { buffer, ..self })
  }

  fn present(&mut self, fd: RawFd, palette: &Palette) -> io::Result<()> {
    let crtc_id = self.output.crtc_id;
    // Whether the greeter compositor left its frame on the output or turned
    // the output off decides if the monitor has to sync again.
    let state = crtc_state(fd, crtc_id);
    match state {
      Some((framebuffer, mode_valid)) => mark(&format!(
        "handoff.output-found crtc={crtc_id} framebuffer={framebuffer} mode_valid={mode_valid}"
      )),
      None => mark(&format!(
        "handoff.output-found crtc={crtc_id} state=unknown"
      )),
    }
    // The frame was painted before the wait; bring the spinner to this instant.
    self.draw(palette);
    // When the greeter compositor left its frame on the output in the same
    // mode, a page flip swaps the image without a modeset. A modeset can make
    // the monitor resynchronise, which shows as a black flash even with
    // identical timings. A page flip needs a framebuffer to replace: with an
    // empty primary plane the kernel refuses it (EBUSY), so that case goes to
    // the modeset.
    let has_frame = state.is_some_and(|(framebuffer, _)| framebuffer != 0);
    let keeps_mode =
      crtc_mode(fd, crtc_id).is_some_and(|current| current.same_timings(&self.output.mode));
    if !(has_frame && keeps_mode && self.page_flip(fd)) {
      self.set_mode(fd)?;
    }
    // The greeter compositor's cursor stays on its plane until that compositor
    // exits; the surface shows no cursor.
    unsafe { drmModeSetCursor(fd, crtc_id, 0, 0, 0) };
    Ok(())
  }

  fn page_flip(&self, fd: RawFd) -> bool {
    let crtc_id = self.output.crtc_id;
    let result = unsafe {
      drmModePageFlip(
        fd,
        crtc_id,
        self.buffer.framebuffer,
        0,
        std::ptr::null_mut(),
      )
    };
    if result == 0 {
      mark(&format!("handoff.page-flip crtc={crtc_id}"));
    } else {
      // libdrm returns the negated errno.
      mark(&format!(
        "handoff.page-flip-failed crtc={crtc_id} errno={}",
        -result
      ));
    }
    result == 0
  }

  fn set_mode(&mut self, fd: RawFd) -> io::Result<()> {
    let output = &mut self.output;
    let result = unsafe {
      drmModeSetCrtc(
        fd,
        output.crtc_id,
        self.buffer.framebuffer,
        0,
        0,
        output.connectors.as_mut_ptr(),
        output.connectors.len() as libc::c_int,
        &mut output.mode as *mut ModeInfo,
      )
    };
    if result != 0 {
      return Err(io::Error::from_raw_os_error(-result));
    }
    mark(&format!("handoff.modeset crtc={}", output.crtc_id));
    Ok(())
  }

  /// Draws the spinner of this instant on the buffer the output shows.
  pub(super) fn draw(&mut self, palette: &Palette) {
    draw_spinner(
      &mut self.buffer,
      palette,
      &spinner::frame(monotonic_millis()),
    );
  }

  /// Repaints everything after a theme change, the waiting overlay included.
  pub(super) fn repaint(&mut self, palette: &Palette) {
    draw_background(&mut self.buffer, palette);
    self.draw(palette);
    if let Some(overlay) = &mut self.overlay {
      draw_background(&mut overlay.buffer, palette);
    }
  }
}
