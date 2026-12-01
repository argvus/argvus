//! The persisted choice of password generator interface.
use crate::ConfigDocument;

pub const INTERFACE_POINTER: &str = "/appearance/password_generator_interface";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Interface {
  #[default]
  Tui,
  Gtk,
}

impl Interface {
  pub const ALL: [Self; 2] = [Self::Tui, Self::Gtk];

  pub fn parse(value: &str) -> Option<Self> {
    match value {
      "tui" => Some(Self::Tui),
      "gtk" => Some(Self::Gtk),
      _ => None,
    }
  }

  pub fn from_document(document: &ConfigDocument) -> Self {
    document
      .get(INTERFACE_POINTER)
      .and_then(serde_json::Value::as_str)
      .and_then(Self::parse)
      .unwrap_or_default()
  }

  pub fn value(self) -> &'static str {
    match self {
      Self::Tui => "tui",
      Self::Gtk => "gtk",
    }
  }

  pub fn label(self) -> &'static str {
    match self {
      Self::Tui => "TUI",
      Self::Gtk => "GTK",
    }
  }
}
