//! Frames drawn in pixels with the Kitty graphics protocol.
//!
//! A terminal fills whole cells, but a box-drawing line runs through the middle
//! of its cell, so a fill always ends before or after the line. Here the border
//! cells stay empty and small images draw both the line and the fill up to it.
use gtk::glib;
use ratatui::{
  layout::{Rect, Size},
  style::Color,
};
use std::io::{self, Write};

/// Longest base64 payload the protocol accepts in one escape code.
const CHUNK: usize = 4096;
/// First image id of the frames; nothing else in the Launcher draws images.
const FIRST_ID: usize = 1;

type Rgb = [u8; 3];

/// A frame around `area`, whose outermost cells hold the line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PixelFrame {
  pub area: Rect,
  line: Rgb,
  inside: Rgb,
  /// Fill beyond the line; without it, the backdrop shows through.
  outside: Option<Rgb>,
  rounded: bool,
}

impl PixelFrame {
  /// Returns `None` when the frame needs a line of characters instead: it is
  /// too small, or a color has no known RGB value.
  pub(super) fn new(
    area: Rect,
    line: Color,
    inside: Color,
    outside: Option<Color>,
    rounded: bool,
  ) -> Option<Self> {
    let outside = match outside {
      Some(color) => Some(rgb(color)?),
      None => None,
    };
    (area.width >= 3 && area.height >= 3).then_some(Self {
      area,
      line: rgb(line)?,
      inside: rgb(inside)?,
      outside,
      rounded,
    })
  }

  /// RGBA pixels of one cell of a piece.
  fn pixels(&self, cell: Size, (horizontal, vertical): (Edge, Edge)) -> Image {
    let thickness = line_thickness(cell);
    let radius = if self.rounded {
      f32::from(cell.width.min(cell.height) + thickness) / 2.0
    } else {
      0.0
    };
    let mut data = Vec::with_capacity(usize::from(cell.width) * usize::from(cell.height) * 4);
    for y in 0..cell.height {
      for x in 0..cell.width {
        let depth = depth(
          horizontal.depth(x, cell.width, thickness),
          vertical.depth(y, cell.height, thickness),
          radius,
        );
        data.extend(self.color(depth, f32::from(thickness)));
      }
    }
    Image { cell, data }
  }

  /// Color at `depth` pixels inside the outer edge of the line, smoothed over
  /// one pixel on each side of the line.
  fn color(&self, depth: f32, thickness: f32) -> [u8; 4] {
    let covered = (depth + 0.5).clamp(0.0, 1.0);
    let filled = (depth - thickness + 0.5).clamp(0.0, 1.0);
    let mix = |from: u8, to: u8, amount: f32| {
      (f32::from(from) + (f32::from(to) - f32::from(from)) * amount).round() as u8
    };
    let outside = self.outside.unwrap_or(self.line);
    let channel = |index: usize| {
      let edge = mix(outside[index], self.line[index], covered);
      mix(edge, self.inside[index], filled)
    };
    let alpha = if self.outside.is_some() { 1.0 } else { covered };
    [
      channel(0),
      channel(1),
      channel(2),
      (alpha * 255.0).round() as u8,
    ]
  }

  /// The eight pieces with the cells each one covers.
  fn pieces(&self) -> [(Rect, (Edge, Edge)); 8] {
    let Rect {
      x,
      y,
      width,
      height,
    } = self.area;
    let columns = [
      (Edge::Start, x, 1),
      (Edge::Middle, x + 1, width - 2),
      (Edge::End, x + width - 1, 1),
    ];
    let rows = [
      (Edge::Start, y, 1),
      (Edge::Middle, y + 1, height - 2),
      (Edge::End, y + height - 1, 1),
    ];
    [
      (0, 0),
      (1, 0),
      (2, 0),
      (0, 1),
      (2, 1),
      (0, 2),
      (1, 2),
      (2, 2),
    ]
    .map(|(column, row)| {
      let (horizontal, x, width) = columns[column];
      let (vertical, y, height) = rows[row];
      (Rect::new(x, y, width, height), (horizontal, vertical))
    })
  }
}

/// Side of the frame a piece belongs to, along one axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
  Start,
  Middle,
  End,
}

impl Edge {
  /// Distance from the outer edge of the line to the center of a pixel,
  /// positive towards the interior. The line sits where Kitty draws `│` and `─`.
  fn depth(self, pixel: u16, length: u16, thickness: u16) -> f32 {
    let start = f32::from((length - thickness) / 2);
    let center = f32::from(pixel) + 0.5;
    match self {
      Self::Start => center - start,
      Self::Middle => f32::INFINITY,
      Self::End => start + f32::from(thickness) - center,
    }
  }
}

/// Distance to the outer edge of a corner, following its curve.
fn depth(horizontal: f32, vertical: f32, radius: f32) -> f32 {
  if horizontal < radius && vertical < radius {
    radius - (radius - horizontal).hypot(radius - vertical)
  } else {
    horizontal.min(vertical)
  }
}

/// Line width in pixels, like the box-drawing lines of Kitty: one point, rounded
/// up. The cell height stands for the resolution: 23 pixels at 96 DPI.
fn line_thickness(cell: Size) -> u16 {
  (cell.height * 4)
    .div_ceil(3 * 23)
    .clamp(1, cell.width.min(cell.height).max(1))
}

struct Image {
  cell: Size,
  data: Vec<u8>,
}

impl Image {
  /// Sends the image and shows it behind the text in every cell of `area`. It is
  /// repeated, not stretched: Kitty blends the ends of a stretched image with
  /// transparency. The terminal does not answer (`q=2`): the answer would be
  /// read as keys.
  fn show(&self, output: &mut impl Write, id: usize, area: Rect) -> io::Result<()> {
    let payload = glib::base64_encode(&self.data);
    let mut chunks = payload.as_bytes().chunks(CHUNK).peekable();
    let mut first = true;
    while let Some(chunk) = chunks.next() {
      output.write_all(b"\x1b_G")?;
      if first {
        write!(
          output,
          "a=t,f=32,s={},v={},i={id},",
          self.cell.width, self.cell.height
        )?;
      }
      first = false;
      write!(output, "q=2,m={};", u8::from(chunks.peek().is_some()))?;
      output.write_all(chunk)?;
      output.write_all(b"\x1b\\")?;
    }
    for (index, position) in area.positions().enumerate() {
      write!(
        output,
        "\x1b[{};{}H\x1b_Ga=p,i={id},p={},z=-1,C=1,q=2\x1b\\",
        position.y + 1,
        position.x + 1,
        index + 1
      )?;
    }
    Ok(())
  }
}

/// The frames on the screen, sent again only when something about them changes.
#[derive(Default)]
pub(super) struct FramePainter {
  shown: Option<(Size, Vec<PixelFrame>)>,
}

impl FramePainter {
  /// Forgets the images: the terminal drops them when it clears the screen.
  pub(super) fn invalidate(&mut self) {
    self.shown = None;
  }

  pub(super) fn paint(
    &mut self,
    output: &mut impl Write,
    cell: Size,
    frames: &[PixelFrame],
  ) -> io::Result<()> {
    if self
      .shown
      .as_ref()
      .is_some_and(|(shown_cell, shown)| *shown_cell == cell && shown == frames)
    {
      return Ok(());
    }
    output.write_all(b"\x1b_Ga=d,d=A,q=2\x1b\\")?;
    let pieces = frames
      .iter()
      .flat_map(|frame| frame.pieces().map(|piece| (frame, piece)));
    for (index, (frame, (area, edges))) in pieces.enumerate() {
      frame
        .pixels(cell, edges)
        .show(output, FIRST_ID + index, area)?;
    }
    output.flush()?;
    self.shown = Some((cell, frames.to_vec()));
    Ok(())
  }
}

/// Pixels of a cell when the terminal draws images, `None` otherwise.
pub(super) fn cell_size() -> Option<Size> {
  if std::env::var_os("TERM").is_none_or(|term| term != "xterm-kitty") {
    return None;
  }
  let window = crossterm::terminal::window_size().ok()?;
  let cell = Size::new(
    window.width.checked_div(window.columns)?,
    window.height.checked_div(window.rows)?,
  );
  (cell.width > 0 && cell.height > 0).then_some(cell)
}

fn rgb(color: Color) -> Option<Rgb> {
  match color {
    Color::Rgb(red, green, blue) => Some([red, green, blue]),
    _ => None,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const CELL: Size = Size::new(10, 23);
  const LINE: [u8; 4] = [1, 2, 3, 255];
  const INSIDE: [u8; 4] = [40, 50, 60, 255];
  const OUTSIDE: [u8; 4] = [70, 80, 90, 255];

  fn frame(outside: Option<Color>, rounded: bool) -> PixelFrame {
    PixelFrame::new(
      Rect::new(5, 3, 20, 6),
      Color::Rgb(1, 2, 3),
      Color::Rgb(40, 50, 60),
      outside,
      rounded,
    )
    .unwrap()
  }

  fn pixels(frame: &PixelFrame, edges: (Edge, Edge)) -> Vec<[u8; 4]> {
    let image = frame.pixels(CELL, edges);
    let (pixels, _) = image.data.as_chunks::<4>();
    pixels.to_vec()
  }

  #[test]
  fn nothing_is_drawn_outside_the_line_and_the_fill_touches_it() {
    let left = pixels(&frame(None, false), (Edge::Start, Edge::Middle));
    assert_eq!(left.len(), 10 * 23);
    for row in left.chunks(10) {
      assert!(row[..4].iter().all(|pixel| pixel[3] == 0));
      assert_eq!(row[4..6], [LINE; 2]);
      assert_eq!(row[6..], [INSIDE; 4]);
    }
    let bottom = pixels(&frame(None, false), (Edge::Middle, Edge::End));
    let bottom: Vec<_> = bottom.chunks(10).map(|row| row[0]).collect();
    assert_eq!(bottom[..10], [INSIDE; 10]);
    assert_eq!(bottom[10..12], [LINE; 2]);
    assert!(bottom[12..].iter().all(|pixel| pixel[3] == 0));
  }

  #[test]
  fn an_outside_color_covers_the_rest_of_the_cell() {
    let outside = Some(Color::Rgb(70, 80, 90));
    let right = pixels(&frame(outside, false), (Edge::End, Edge::Middle));
    assert_eq!(right[..4], [INSIDE; 4]);
    assert_eq!(right[4..6], [LINE; 2]);
    assert_eq!(right[6..10], [OUTSIDE; 4]);
  }

  #[test]
  fn corners_are_square_or_rounded() {
    let corner_of_the_line = 10 * 10 + 4;
    let corner = (Edge::Start, Edge::Start);
    assert_eq!(
      pixels(&frame(None, false), corner)[corner_of_the_line],
      LINE
    );
    assert_eq!(pixels(&frame(None, true), corner)[corner_of_the_line][3], 0);
  }

  #[test]
  fn frames_are_sent_again_only_when_something_changes() {
    let mut painter = FramePainter::default();
    let paint = |painter: &mut FramePainter, cell, frame: PixelFrame| {
      let mut output = Vec::new();
      painter.paint(&mut output, cell, &[frame]).unwrap();
      String::from_utf8(output).unwrap()
    };
    let first = paint(&mut painter, CELL, frame(None, false));
    assert_eq!(first.matches("a=t").count(), 8);
    // One placement for each border cell of a 20 × 6 frame.
    assert_eq!(first.matches("a=p").count(), 2 * (20 + 4));
    assert!(first.contains("\x1b[4;6H"), "{first}");
    assert!(paint(&mut painter, CELL, frame(None, false)).is_empty());
    assert!(!paint(&mut painter, CELL, frame(None, true)).is_empty());
    assert!(!paint(&mut painter, Size::new(20, 46), frame(None, true)).is_empty());
    painter.invalidate();
    assert!(!paint(&mut painter, Size::new(20, 46), frame(None, true)).is_empty());
  }

  #[test]
  fn big_images_are_split_into_chunks_the_terminal_accepts() {
    let mut output = Vec::new();
    let image = frame(None, true).pixels(Size::new(40, 92), (Edge::Start, Edge::Start));
    image
      .show(&mut output, FIRST_ID, Rect::new(0, 0, 1, 1))
      .unwrap();
    let output = String::from_utf8(output).unwrap();
    let payloads: Vec<_> = output
      .split("\x1b\\")
      .filter(|code| code.contains("m="))
      .filter_map(|code| code.split_once(';').map(|(_, rest)| rest))
      .filter_map(|rest| rest.rsplit(';').next())
      .collect();
    assert!(payloads.len() > 1);
    assert!(payloads.iter().all(|payload| payload.len() <= CHUNK));
    assert_eq!(output.matches("m=0").count(), 1);
  }

  #[test]
  fn frames_without_known_colors_or_room_are_refused() {
    let color = Color::Rgb(1, 2, 3);
    let area = Rect::new(0, 0, 9, 3);
    assert!(PixelFrame::new(area, Color::Reset, color, None, false).is_none());
    assert!(PixelFrame::new(Rect::new(0, 0, 9, 1), color, color, None, false).is_none());
  }
}
