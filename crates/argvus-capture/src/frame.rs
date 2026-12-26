//! The border around a region that is being recorded. It is drawn outside the
//! region, so it is not in the video. systemd ends it with the recorder.

use argvus_capture_core::Result;
use argvus_capture_core::geometry::Rect;
use argvus_capture_core::targets::Targets;
use argvus_theme_selector::picker;
use gtk::{glib, prelude::*};

use crate::canvas::{Canvas, outer_border};
use crate::surface;
use crate::text::tr;

const NAMESPACE: &str = "argvus-capture-frame";
const THICKNESS: i32 = 2;
/// The recorder rounds the region up to an even size, so the border keeps clear.
const GAP: i32 = 2;

pub fn run(region: Rect) -> Result<()> {
  surface::initialize()?;
  let targets = Targets::load()?;
  let framed = Rect::new(
    region.x - GAP,
    region.y - GAP,
    region.width + 2 * GAP,
    region.height + 2 * GAP,
  );
  let windows: Vec<gtk::Window> = targets
    .monitors
    .iter()
    .filter(|monitor| monitor.area.intersection(framed).is_some())
    .map(|monitor| {
      let window = picker::window(NAMESPACE, tr("title"), &argvus_i18n::user_locale());
      surface::cover(&window, monitor, NAMESPACE);
      surface::ignore_pointer(&window);
      let area = (
        framed.x - monitor.area.x,
        framed.y - monitor.area.y,
        framed.width,
        framed.height,
      );
      window.set_child(Some(&Canvas::new(move |canvas, snapshot| {
        for side in outer_border(area, THICKNESS) {
          snapshot.append_color(&canvas.color(), &side);
        }
      })));
      window.present();
      window
    })
    .collect();
  if !windows.is_empty() {
    glib::MainLoop::new(None, false).run();
  }
  Ok(())
}
