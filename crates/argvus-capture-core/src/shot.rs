//! Pictures of the screen, taken with `grim` and kept only in memory.

use std::io::Cursor;
use std::process::Command;
use std::thread;

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::imageops::{self, FilterType as Resampling};
use image::{ImageFormat, Rgb, RgbImage, RgbaImage};

use crate::geometry::Rect;
use crate::targets::{Monitor, Targets, Window};
use crate::{CaptureError, Result, run};

/// The picture of one monitor, in its own pixels.
#[derive(Clone, Debug)]
pub struct Frame {
  pub area: Rect,
  pub image: RgbImage,
}

impl Frame {
  /// Image pixels per logical pixel, horizontally and vertically. Taken from the
  /// picture itself, so it is right for any scale, rotation or mode.
  fn density(&self) -> (f64, f64) {
    (
      f64::from(self.image.width()) / f64::from(self.area.width.max(1)),
      f64::from(self.image.height()) / f64::from(self.area.height.max(1)),
    )
  }

  /// The pixels of `area`, which must be inside this monitor.
  fn crop(&self, area: Rect) -> RgbImage {
    let (horizontal, vertical) = self.density();
    // Both edges are rounded, instead of the size, so neighbouring crops meet.
    let edge = |position: i32, density: f64, limit: u32| {
      ((f64::from(position) * density).round().max(0.0) as u32).min(limit)
    };
    let (width, height) = self.image.dimensions();
    let left = edge(area.x - self.area.x, horizontal, width);
    let right = edge(area.right() - self.area.x, horizontal, width);
    let top = edge(area.y - self.area.y, vertical, height);
    let bottom = edge(area.bottom() - self.area.y, vertical, height);
    imageops::crop_imm(&self.image, left, top, right - left, bottom - top).to_image()
  }
}

/// Every monitor at one moment.
#[derive(Clone, Debug)]
pub struct Snapshot {
  pub frames: Vec<Frame>,
}

impl Snapshot {
  /// Captures all monitors at the same time.
  ///
  /// # Errors
  ///
  /// Returns the first error of `grim`.
  pub fn take(monitors: &[Monitor], show_cursor: bool) -> Result<Self> {
    let frames = thread::scope(|scope| {
      let captures: Vec<_> = monitors
        .iter()
        .map(|monitor| scope.spawn(move || capture_monitor(monitor, show_cursor)))
        .collect();
      captures
        .into_iter()
        .map(|capture| {
          capture
            .join()
            .unwrap_or_else(|_| Err(CaptureError::Invalid("the capture thread stopped".into())))
        })
        .collect::<Result<Vec<_>>>()
    })?;
    Ok(Self { frames })
  }

  /// The picture of a region, which can span monitors. With different densities
  /// the highest one is kept and the other parts are enlarged to match it. Areas
  /// outside every monitor are black.
  ///
  /// # Errors
  ///
  /// Returns an error when no monitor shows part of the region.
  pub fn region(&self, region: Rect) -> Result<RgbImage> {
    let parts: Vec<(&Frame, Rect)> = self
      .frames
      .iter()
      .filter_map(|frame| Some((frame, frame.area.intersection(region)?)))
      .collect();
    if let [(frame, part)] = parts.as_slice()
      && *part == region
    {
      let image = frame.crop(region);
      return if image.width() > 0 && image.height() > 0 {
        Ok(image)
      } else {
        Err(CaptureError::Invalid(format!("empty region: {region}")))
      };
    }
    let density = parts
      .iter()
      .map(|(frame, _)| frame.density().0)
      .fold(0.0, f64::max);
    if density <= 0.0 {
      return Err(CaptureError::Invalid(format!(
        "region outside the screen: {region}"
      )));
    }
    let pixels = |length: i32| (f64::from(length) * density).round() as i64;
    let mut canvas = RgbImage::new(
      pixels(region.width).max(1) as u32,
      pixels(region.height).max(1) as u32,
    );
    for (frame, part) in parts {
      let left = pixels(part.x - region.x);
      let top = pixels(part.y - region.y);
      let width = (pixels(part.right() - region.x) - left).max(1) as u32;
      let height = (pixels(part.bottom() - region.y) - top).max(1) as u32;
      let mut piece = frame.crop(part);
      if piece.dimensions() != (width, height) && piece.width() > 0 && piece.height() > 0 {
        piece = imageops::resize(&piece, width, height, Resampling::Triangle);
      }
      imageops::replace(&mut canvas, &piece, left, top);
    }
    Ok(canvas)
  }

  /// The picture of a window. When nothing covers it, it is cut from the screen
  /// as the user sees it. A covered window is asked from the compositor, and the
  /// screen is used only if that fails.
  ///
  /// # Errors
  ///
  /// Returns an error when the window is outside every monitor.
  pub fn window(&self, window: &Window, show_cursor: bool) -> Result<RgbImage> {
    let is_on_screen = self
      .frames
      .iter()
      .any(|frame| frame.area.intersection(window.area) == Some(window.area));
    if (window.covered || !is_on_screen)
      && let Some(id) = &window.toplevel_id
      && let Ok(image) = capture_toplevel(id, show_cursor)
    {
      return Ok(image);
    }
    let visible = self
      .frames
      .iter()
      .filter_map(|frame| frame.area.intersection(window.area))
      .reduce(Rect::union)
      .ok_or_else(|| CaptureError::Invalid("the window is outside the screen".into()))?;
    self.region(visible)
  }
}

/// What a direct capture takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
  FocusedWindow,
  FocusedMonitor,
  AllMonitors,
}

/// Captures `subject` as it is now.
///
/// # Errors
///
/// Returns an error when Hyprland or `grim` fails, or no window has the focus.
pub fn capture(subject: Subject, show_cursor: bool) -> Result<RgbImage> {
  let targets = Targets::load()?;
  match subject {
    Subject::FocusedWindow => {
      let window = targets
        .focused_window()
        .ok_or_else(|| CaptureError::Invalid("no focused window".into()))?;
      Snapshot::take(&targets.monitors, show_cursor)?.window(window, show_cursor)
    }
    Subject::FocusedMonitor => {
      let monitor = targets
        .focused_monitor()
        .ok_or_else(|| CaptureError::Invalid("no monitor to capture".into()))?;
      capture_monitor(monitor, show_cursor).map(|frame| frame.image)
    }
    Subject::AllMonitors => {
      let area = targets
        .layout_area()
        .ok_or_else(|| CaptureError::Invalid("no monitor to capture".into()))?;
      Snapshot::take(&targets.monitors, show_cursor)?.region(area)
    }
  }
}

/// Encodes a picture as PNG.
///
/// # Errors
///
/// Returns the error of the encoder.
pub fn encode_png(image: &RgbImage) -> Result<Vec<u8>> {
  let mut png = Vec::new();
  image.write_with_encoder(PngEncoder::new_with_quality(
    &mut png,
    CompressionType::Fast,
    FilterType::Adaptive,
  ))?;
  Ok(png)
}

fn grim(arguments: &[&str], show_cursor: bool) -> Result<Vec<u8>> {
  let mut command = Command::new("grim");
  if show_cursor {
    command.arg("-c");
  }
  command.args(arguments).arg("-");
  run("grim", &mut command).map(|output| output.stdout)
}

fn capture_monitor(monitor: &Monitor, show_cursor: bool) -> Result<Frame> {
  // PPM skips the compression: PNG takes about ten times longer.
  let picture = grim(&["-t", "ppm", "-o", &monitor.name], show_cursor)?;
  let image = image::load(Cursor::new(picture), ImageFormat::Pnm)?.into_rgb8();
  Ok(Frame {
    area: monitor.area,
    image,
  })
}

fn capture_toplevel(id: &str, show_cursor: bool) -> Result<RgbImage> {
  let picture = grim(&["-t", "png", "-l", "0", "-T", id], show_cursor)?;
  let image = image::load(Cursor::new(picture), ImageFormat::Png)?.into_rgba8();
  Ok(flatten(&image))
}

/// Removes the transparency of a window. Its own average colour goes behind it:
/// text stays readable, and nothing from other windows shows through.
fn flatten(image: &RgbaImage) -> RgbImage {
  let mut total = [0_u64; 3];
  let mut weight = 0_u64;
  for pixel in image.pixels() {
    let alpha = u64::from(pixel[3]);
    weight += alpha;
    for (sum, channel) in total.iter_mut().zip(&pixel.0) {
      *sum += u64::from(*channel) * alpha;
    }
  }
  let average = total.map(|sum| (sum / weight.max(1)) as u32);
  RgbImage::from_fn(image.width(), image.height(), |x, y| {
    let pixel = image.get_pixel(x, y);
    let alpha = u32::from(pixel[3]);
    Rgb([0, 1, 2].map(|channel| {
      ((u32::from(pixel[channel]) * alpha + average[channel] * (255 - alpha)) / 255) as u8
    }))
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use image::Rgba;

  const RED: Rgb<u8> = Rgb([255, 0, 0]);
  const BLUE: Rgb<u8> = Rgb([0, 0, 255]);

  fn frame(area: Rect, scale: f64, color: Rgb<u8>) -> Frame {
    let pixels = |length: i32| (f64::from(length) * scale).round() as u32;
    Frame {
      area,
      image: RgbImage::from_pixel(pixels(area.width), pixels(area.height), color),
    }
  }

  #[test]
  fn regions_are_cut_from_the_original_pixels_at_any_scale() {
    for (scale, expected) in [
      (1.0, (100, 60)),
      (1.25, (125, 75)),
      (1.5, (150, 90)),
      (2.0, (200, 120)),
    ] {
      let snapshot = Snapshot {
        frames: vec![frame(Rect::new(-800, 0, 800, 600), scale, RED)],
      };
      let image = snapshot.region(Rect::new(-700, 20, 100, 60)).unwrap();
      assert_eq!(image.dimensions(), expected, "scale {scale}");
    }
  }

  #[test]
  fn a_region_can_span_monitors_with_different_scales() {
    let snapshot = Snapshot {
      frames: vec![
        frame(Rect::new(-100, 0, 100, 100), 1.0, RED),
        frame(Rect::new(0, 0, 100, 100), 2.0, BLUE),
      ],
    };
    let image = snapshot.region(Rect::new(-50, 0, 100, 50)).unwrap();
    assert_eq!(image.dimensions(), (200, 100));
    assert_eq!(*image.get_pixel(99, 50), RED);
    assert_eq!(*image.get_pixel(100, 50), BLUE);
  }

  #[test]
  fn gaps_between_monitors_are_black_and_outside_is_an_error() {
    let snapshot = Snapshot {
      frames: vec![frame(Rect::new(0, 0, 100, 100), 1.0, RED)],
    };
    let image = snapshot.region(Rect::new(50, 50, 100, 100)).unwrap();
    assert_eq!(*image.get_pixel(0, 0), RED);
    assert_eq!(*image.get_pixel(99, 99), Rgb([0, 0, 0]));
    assert!(snapshot.region(Rect::new(500, 0, 10, 10)).is_err());
  }

  #[test]
  fn an_uncovered_window_is_cut_from_the_screen() {
    let snapshot = Snapshot {
      frames: vec![frame(Rect::new(0, 0, 100, 100), 1.0, RED)],
    };
    let window = Window {
      toplevel_id: None,
      title: String::new(),
      class: String::new(),
      area: Rect::new(90, 90, 50, 50),
      focused: true,
      covered: false,
    };
    // The part outside the screen does not add black borders.
    assert_eq!(
      snapshot.window(&window, false).unwrap().dimensions(),
      (10, 10)
    );
  }

  #[test]
  fn transparency_is_replaced_by_the_colour_of_the_window() {
    let mut window = RgbaImage::from_pixel(2, 1, Rgba([200, 100, 50, 255]));
    window.put_pixel(1, 0, Rgba([0, 0, 0, 0]));
    let flat = flatten(&window);
    assert_eq!(*flat.get_pixel(1, 0), Rgb([200, 100, 50]));
  }

  #[test]
  fn pictures_are_encoded_as_png() {
    let png = encode_png(&RgbImage::from_pixel(3, 2, RED)).unwrap();
    let decoded = image::load_from_memory_with_format(&png, ImageFormat::Png).unwrap();
    assert_eq!(decoded.into_rgb8().dimensions(), (3, 2));
  }
}
