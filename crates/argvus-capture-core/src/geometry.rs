//! Rectangles in the logical coordinates of the compositor.
//!
//! The origin is the top left of the monitor layout, so coordinates can be
//! negative. Pixels only exist when an image is cropped (see [`crate::shot`]).

use std::fmt;
use std::str::FromStr;

/// The smallest region that can be captured, in logical pixels per side.
pub const MIN_REGION: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
  pub x: i32,
  pub y: i32,
  pub width: i32,
  pub height: i32,
}

impl Rect {
  pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
    Self {
      x,
      y,
      width,
      height,
    }
  }

  /// The rectangle between two opposite corners, given in any order.
  pub fn from_corners(first: (i32, i32), second: (i32, i32)) -> Self {
    Self {
      x: first.0.min(second.0),
      y: first.1.min(second.1),
      width: (first.0 - second.0).abs(),
      height: (first.1 - second.1).abs(),
    }
  }

  pub const fn right(self) -> i32 {
    self.x + self.width
  }

  pub const fn bottom(self) -> i32 {
    self.y + self.height
  }

  pub const fn contains(self, point: (i32, i32)) -> bool {
    point.0 >= self.x && point.0 < self.right() && point.1 >= self.y && point.1 < self.bottom()
  }

  pub fn intersection(self, other: Self) -> Option<Self> {
    let x = self.x.max(other.x);
    let y = self.y.max(other.y);
    let width = self.right().min(other.right()) - x;
    let height = self.bottom().min(other.bottom()) - y;
    (width > 0 && height > 0).then_some(Self::new(x, y, width, height))
  }

  /// The smallest rectangle that holds both.
  pub fn union(self, other: Self) -> Self {
    let x = self.x.min(other.x);
    let y = self.y.min(other.y);
    Self::new(
      x,
      y,
      self.right().max(other.right()) - x,
      self.bottom().max(other.bottom()) - y,
    )
  }

  /// Moves the rectangle and keeps all of it inside `bounds`.
  pub fn moved_within(self, dx: i32, dy: i32, bounds: Self) -> Self {
    let largest_x = (bounds.right() - self.width).max(bounds.x);
    let largest_y = (bounds.bottom() - self.height).max(bounds.y);
    Self {
      x: (self.x + dx).clamp(bounds.x, largest_x),
      y: (self.y + dy).clamp(bounds.y, largest_y),
      ..self
    }
  }

  /// Moves the bottom right corner, within `bounds` and not below [`MIN_REGION`].
  pub fn resized_within(self, dx: i32, dy: i32, bounds: Self) -> Self {
    Self {
      width: (self.width + dx).clamp(MIN_REGION, (bounds.right() - self.x).max(MIN_REGION)),
      height: (self.height + dy).clamp(MIN_REGION, (bounds.bottom() - self.y).max(MIN_REGION)),
      ..self
    }
  }

  /// Whether both sides are large enough to be captured.
  pub const fn is_capturable(self) -> bool {
    self.width >= MIN_REGION && self.height >= MIN_REGION
  }

  /// The `WxH+X+Y` form of `gpu-screen-recorder -region`.
  pub fn recorder_region(self) -> String {
    format!("{}x{}{:+}{:+}", self.width, self.height, self.x, self.y)
  }
}

/// The `X,Y WxH` form shared by `slurp`, `grim -g` and `argvus ocr --region`.
impl fmt::Display for Rect {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "{},{} {}x{}",
      self.x, self.y, self.width, self.height
    )
  }
}

/// The text is not a valid `X,Y WxH` geometry.
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidGeometry;

impl FromStr for Rect {
  type Err = InvalidGeometry;

  fn from_str(geometry: &str) -> Result<Self, Self::Err> {
    let parse = || {
      let (position, size) = geometry.split_once(' ')?;
      let (x, y) = position.split_once(',')?;
      let (width, height) = size.split_once('x')?;
      let rect = Self::new(
        x.parse().ok()?,
        y.parse().ok()?,
        width.parse().ok()?,
        height.parse().ok()?,
      );
      rect.x.checked_add(rect.width)?;
      rect.y.checked_add(rect.height)?;
      (rect.width > 0 && rect.height > 0).then_some(rect)
    };
    parse().ok_or(InvalidGeometry)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_regions_with_negative_monitor_offsets() {
    assert_eq!(
      "-1920,24 500x300".parse(),
      Ok(Rect::new(-1920, 24, 500, 300))
    );
    assert_eq!(
      Rect::new(-1920, 24, 500, 300).to_string(),
      "-1920,24 500x300"
    );
    for invalid in [
      "0,0 0x300",
      "2147483647,0 1x300",
      "0,0 500x300 extra",
      "",
      "0 0",
    ] {
      assert_eq!(invalid.parse::<Rect>(), Err(InvalidGeometry), "{invalid}");
    }
  }

  #[test]
  fn formats_the_recorder_region_with_signs() {
    assert_eq!(
      Rect::new(-1920, 0, 640, 480).recorder_region(),
      "640x480-1920+0"
    );
  }

  #[test]
  fn corners_can_be_given_in_any_order() {
    let expected = Rect::new(10, 20, 30, 40);
    assert_eq!(Rect::from_corners((40, 60), (10, 20)), expected);
    assert_eq!(Rect::from_corners((10, 60), (40, 20)), expected);
  }

  #[test]
  fn movement_and_resizing_stay_inside_the_layout() {
    let bounds = Rect::new(-100, 0, 300, 200);
    let region = Rect::new(-90, 10, 50, 50);
    assert_eq!(region.moved_within(-50, -50, bounds).x, -100);
    assert_eq!(
      region.moved_within(500, 500, bounds),
      Rect::new(150, 150, 50, 50)
    );
    assert_eq!(
      region.resized_within(500, -500, bounds),
      Rect::new(-90, 10, 290, MIN_REGION)
    );
  }

  #[test]
  fn intersects_and_joins_monitors() {
    let left = Rect::new(-100, 0, 100, 100);
    let right = Rect::new(0, 0, 100, 100);
    assert_eq!(left.intersection(right), None);
    assert_eq!(left.union(right), Rect::new(-100, 0, 200, 100));
    assert_eq!(
      Rect::new(-10, 10, 20, 20).intersection(right),
      Some(Rect::new(0, 10, 10, 20))
    );
    assert!(left.contains((-1, 0)) && !left.contains((0, 0)));
  }
}
