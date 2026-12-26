//! A widget painted by a closure, with render nodes instead of Cairo: a whole
//! monitor is redrawn on every pointer movement without uploading pixels.

use std::cell::RefCell;

use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene};

type Paint = Box<dyn Fn(&Canvas, &gtk::Snapshot)>;

mod imp {
  use super::*;

  #[derive(Default)]
  pub struct Canvas {
    pub(super) paint: RefCell<Option<Paint>>,
  }

  #[glib::object_subclass]
  impl ObjectSubclass for Canvas {
    const NAME: &'static str = "ArgvusCaptureCanvas";
    type Type = super::Canvas;
    type ParentType = gtk::Widget;
  }

  impl ObjectImpl for Canvas {}

  impl WidgetImpl for Canvas {
    fn snapshot(&self, snapshot: &gtk::Snapshot) {
      if let Some(paint) = self.paint.borrow().as_ref() {
        paint(&self.obj(), snapshot);
      }
    }
  }
}

glib::wrapper! {
  pub struct Canvas(ObjectSubclass<imp::Canvas>)
    @extends gtk::Widget,
    @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Canvas {
  /// A widget that fills its parent. `color()` is the accent of the theme.
  pub fn new(paint: impl Fn(&Self, &gtk::Snapshot) + 'static) -> Self {
    let canvas: Self = glib::Object::builder()
      .property("hexpand", true)
      .property("vexpand", true)
      .property("css-classes", ["row-icon"].as_slice())
      .build();
    *canvas.imp().paint.borrow_mut() = Some(Box::new(paint));
    canvas
  }
}

pub fn rectangle(x: i32, y: i32, width: i32, height: i32) -> graphene::Rect {
  graphene::Rect::new(x as f32, y as f32, width as f32, height as f32)
}

/// The four sides of a border drawn outside `(x, y, width, height)`.
pub fn outer_border(
  (x, y, width, height): (i32, i32, i32, i32),
  thickness: i32,
) -> [graphene::Rect; 4] {
  let full_width = width + 2 * thickness;
  [
    rectangle(x - thickness, y - thickness, full_width, thickness),
    rectangle(x - thickness, y + height, full_width, thickness),
    rectangle(x - thickness, y, thickness, height),
    rectangle(x + width, y, thickness, height),
  ]
}

/// A colour with another opacity.
pub fn with_alpha(color: gdk::RGBA, alpha: f32) -> gdk::RGBA {
  gdk::RGBA::new(color.red(), color.green(), color.blue(), alpha)
}
