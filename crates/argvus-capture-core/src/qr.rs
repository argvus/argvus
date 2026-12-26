//! QR codes in a picture.

use image::imageops::{self, FilterType};
use image::{GrayImage, RgbImage};

/// The sizes at which a picture is read, until one gives a result. At some
/// module sizes the decoder miscounts the modules of a perfectly sharp code;
/// another size of the same picture is then read correctly.
const SCALES: [f64; 8] = [1.0, 0.75, 0.5, 1.5, 0.9, 0.6, 1.25, 2.0];

/// The contents of every readable QR code, without repetitions. The content is
/// only data: callers show it and never open it on their own.
pub fn read(image: &RgbImage) -> Vec<String> {
  let gray = imageops::grayscale(image);
  SCALES
    .iter()
    .map(|scale| {
      let scaled = |length: u32| ((f64::from(length) * scale) as u32).max(1);
      let (width, height) = (scaled(gray.width()), scaled(gray.height()));
      if (width, height) == gray.dimensions() {
        decode(&gray)
      } else {
        decode(&imageops::resize(
          &gray,
          width,
          height,
          FilterType::Triangle,
        ))
      }
    })
    .find(|contents| !contents.is_empty())
    .unwrap_or_default()
}

fn decode(gray: &GrayImage) -> Vec<String> {
  let (width, height) = gray.dimensions();
  let mut prepared =
    rqrr::PreparedImage::prepare_from_greyscale(width as usize, height as usize, |x, y| {
      gray.get_pixel(x as u32, y as u32)[0]
    });
  let mut contents: Vec<String> = Vec::new();
  for grid in prepared.detect_grids() {
    if let Ok((_, content)) = grid.decode()
      && !contents.contains(&content)
    {
      contents.push(content);
    }
  }
  contents
}

#[cfg(test)]
mod tests {
  use super::*;
  use image::Rgb;

  /// A version 1 QR code with the text `ARGVUS`, one character per module.
  const CODE: &str = include_str!("../tests/data/qr-argvus.txt");

  fn picture(dark: [u8; 3], light: [u8; 3]) -> RgbImage {
    const MODULE: u32 = 8;
    const QUIET_ZONE: u32 = 4;
    let rows: Vec<&[u8]> = CODE.lines().map(str::as_bytes).collect();
    let side = (rows.len() as u32 + 2 * QUIET_ZONE) * MODULE;
    RgbImage::from_fn(side, side, |x, y| {
      let module = |position: u32| (position / MODULE).checked_sub(QUIET_ZONE);
      let is_dark = module(x)
        .zip(module(y))
        .and_then(|(column, row)| rows.get(row as usize)?.get(column as usize))
        == Some(&b'#');
      Rgb(if is_dark { dark } else { light })
    })
  }

  #[test]
  fn reads_a_code_at_any_size_on_a_dark_screen() {
    let code = picture([0; 3], [255; 3]);
    for side in (90..420).step_by(33) {
      let shown = imageops::resize(&code, side, side, FilterType::Triangle);
      let mut screen = RgbImage::from_pixel(640, 520, Rgb([18; 3]));
      imageops::replace(&mut screen, &shown, 101, 63);
      assert_eq!(read(&screen), ["ARGVUS"], "{side}");
    }
  }

  #[test]
  fn reads_a_code_and_ignores_a_picture_without_one() {
    assert_eq!(read(&picture([0; 3], [255; 3])), ["ARGVUS"]);
    assert_eq!(read(&picture([40, 20, 90], [230, 240, 200])), ["ARGVUS"]);
    assert!(read(&RgbImage::new(200, 200)).is_empty());
    assert!(read(&RgbImage::new(1, 1)).is_empty());
  }
}
