//! Wallpaper thumbnails: loaded by a background thread, drawn by the terminal.
use argvus_theme_selector::preview;
use argvus_tui::image::graphics_picker;
use image::{DynamicImage, RgbaImage, imageops::FilterType};
use ratatui::{
  buffer::Buffer,
  layout::{Rect, Size},
  style::Color,
  widgets::Widget,
};
use ratatui_image::{
  Image, Resize,
  picker::{Picker, ProtocolType},
  protocol::Protocol,
};
use std::{
  collections::{HashMap, HashSet, VecDeque},
  path::{Path, PathBuf},
  sync::{
    Arc, Condvar, Mutex, PoisonError,
    mpsc::{self, Receiver, Sender},
  },
  thread,
};

/// Width and height of a terminal cell, in pixels, when the terminal does not
/// tell. Only the proportion matters then.
const DEFAULT_CELL: (u16, u16) = (10, 20);

/// The picker of a terminal that draws real images. Tests always draw blocks:
/// their result must not depend on the terminal that runs them.
fn image_picker() -> Option<&'static Picker> {
  if cfg!(test) {
    return None;
  }
  graphics_picker().filter(|picker| {
    matches!(
      picker.protocol_type(),
      ProtocolType::Kitty | ProtocolType::Iterm2 | ProtocolType::Sixel
    )
  })
}

/// Width and height of a terminal cell in pixels.
pub(super) fn cell_size() -> (u16, u16) {
  image_picker().map_or(DEFAULT_CELL, |picker| {
    let size = picker.font_size();
    (size.width.max(1), size.height.max(1))
  })
}

#[derive(Default)]
struct Work {
  /// Paths the loader still has to read, most urgent first.
  pending: VecDeque<PathBuf>,
  /// Paths taken by the loader. They are never read twice.
  taken: HashSet<PathBuf>,
}

#[derive(Default)]
struct Queue {
  work: Mutex<Work>,
  changed: Condvar,
}

/// A thumbnail prepared for one card size.
enum Drawing {
  Graphics(Protocol),
  /// Two pixels per cell, for terminals without images.
  Blocks(RgbaImage),
}

/// Thumbnails read so far. `None` marks a file that is not a readable image.
pub(super) struct Thumbnails {
  queue: Arc<Queue>,
  loaded: Receiver<(PathBuf, Option<DynamicImage>)>,
  images: HashMap<PathBuf, Option<DynamicImage>>,
  drawings: HashMap<PathBuf, (Size, Drawing)>,
}

impl Thumbnails {
  pub(super) fn new() -> Self {
    let queue = Arc::new(Queue::default());
    let (sender, loaded) = mpsc::channel();
    let shared = queue.clone();
    thread::spawn(move || load_images(&shared, &sender));
    Self {
      queue,
      loaded,
      images: HashMap::new(),
      drawings: HashMap::new(),
    }
  }

  /// Replaces the waiting files with those that are now needed and not read
  /// yet, so files that left the screen are not read first.
  pub(super) fn request<'a>(&self, paths: impl IntoIterator<Item = &'a Path>) {
    let mut work = self
      .queue
      .work
      .lock()
      .unwrap_or_else(PoisonError::into_inner);
    work.pending = paths
      .into_iter()
      .filter(|path| !work.taken.contains(*path))
      .map(Path::to_owned)
      .collect();
    self.queue.changed.notify_one();
  }

  /// Takes the images read since the last call. Returns true when there are any.
  pub(super) fn receive(&mut self) -> bool {
    let known = self.images.len();
    self.images.extend(self.loaded.try_iter());
    self.images.len() != known
  }

  /// Forgets what was prepared for the terminal, which drops its images when it
  /// is resized.
  pub(super) fn invalidate(&mut self) {
    self.drawings.clear();
  }

  /// Draws the thumbnail over the whole `area`, cropping what does not fit. An
  /// image that is missing or not read yet leaves the area empty.
  pub(super) fn draw(&mut self, path: &Path, area: Rect, buffer: &mut Buffer) {
    let size = area.as_size();
    if area.is_empty() {
      return;
    }
    if self
      .drawings
      .get(path)
      .is_none_or(|(drawn, _)| *drawn != size)
    {
      let Some(Some(image)) = self.images.get(path) else {
        return;
      };
      self
        .drawings
        .insert(path.to_owned(), (size, prepare(image, size)));
    }
    match self.drawings.get(path) {
      Some((_, Drawing::Graphics(protocol))) => Image::new(protocol).render(area, buffer),
      Some((_, Drawing::Blocks(image))) => draw_blocks(image, area, buffer),
      None => {}
    }
  }

  #[cfg(test)]
  pub(super) fn insert(&mut self, path: &Path, image: RgbaImage) {
    self
      .images
      .insert(path.to_owned(), Some(DynamicImage::ImageRgba8(image)));
  }
}

/// Reads the queued files until the gallery closes.
fn load_images(queue: &Queue, sender: &Sender<(PathBuf, Option<DynamicImage>)>) {
  loop {
    let path = {
      let work = queue.work.lock().unwrap_or_else(PoisonError::into_inner);
      let mut work = queue
        .changed
        .wait_while(work, |work| work.pending.is_empty())
        .unwrap_or_else(PoisonError::into_inner);
      let path = work.pending.pop_front();
      work.taken.extend(path.clone());
      path
    };
    let Some(path) = path else { continue };
    let image = preview::large_wallpaper(&path);
    if sender.send((path, image)).is_err() {
      return;
    }
  }
}

fn prepare(image: &DynamicImage, size: Size) -> Drawing {
  let fill = |width: u32, height: u32| image.resize_to_fill(width, height, FilterType::Triangle);
  let (cell_width, cell_height) = cell_size();
  let graphics = image_picker().and_then(|picker| {
    let filled = fill(
      u32::from(size.width) * u32::from(cell_width),
      u32::from(size.height) * u32::from(cell_height),
    );
    picker.new_protocol(filled, size, Resize::Fit(None)).ok()
  });
  graphics.map_or_else(
    || Drawing::Blocks(fill(u32::from(size.width), u32::from(size.height) * 2).into_rgba8()),
    Drawing::Graphics,
  )
}

fn draw_blocks(image: &RgbaImage, area: Rect, buffer: &mut Buffer) {
  let color = |column: u16, row: u16| {
    let [red, green, blue, _] = image.get_pixel(u32::from(column), u32::from(row)).0;
    Color::Rgb(red, green, blue)
  };
  for row in 0..area.height {
    for column in 0..area.width {
      buffer[(area.x + column, area.y + row)]
        .set_symbol("▀")
        .set_fg(color(column, row * 2))
        .set_bg(color(column, row * 2 + 1));
    }
  }
}
