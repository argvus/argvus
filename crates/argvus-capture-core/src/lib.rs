//! Screen capture, recording and text recognition of ARGVUS Capture.
//!
//! This crate has no interface: it finds what can be captured ([`targets`]),
//! takes the pictures ([`shot`]), controls the recorder ([`recorder`]), reads
//! text and QR codes ([`ocr`], [`qr`]) and writes the files ([`output`]). The
//! GTK overlay and the `argvus` dispatcher are built on it.

pub mod desktop;
pub mod geometry;
pub mod history;
pub mod ocr;
pub mod output;
pub mod qr;
pub mod recorder;
pub mod settings;
pub mod shot;
pub mod targets;

use std::io;
use std::process::{Command, Output, Stdio};

/// Why a capture could not be completed.
#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
  /// An external program is missing or failed. The message is its own output.
  #[error("{program}: {message}")]
  Tool { program: String, message: String },
  /// The recorder needs a GPU and this session draws with the CPU, as in a
  /// virtual machine without 3D acceleration.
  #[error("gpu-screen-recorder needs a GPU, and this session draws with the CPU")]
  SoftwareRendering,
  #[error("{0}")]
  Io(#[from] io::Error),
  #[error("{0}")]
  Image(#[from] image::ImageError),
  #[error("{0}")]
  Invalid(String),
}

pub type Result<T> = std::result::Result<T, CaptureError>;

impl CaptureError {
  pub(crate) fn tool(program: &str, message: impl std::fmt::Display) -> Self {
    Self::Tool {
      program: program.to_owned(),
      message: message.to_string(),
    }
  }
}

/// Runs a program and returns what it printed, or its error output when it fails.
pub(crate) fn run(program: &str, command: &mut Command) -> Result<Output> {
  let output = command
    .stdin(Stdio::null())
    .output()
    .map_err(|error| CaptureError::tool(program, error))?;
  if output.status.success() {
    return Ok(output);
  }
  let details = String::from_utf8_lossy(&output.stderr);
  let details = details.trim();
  Err(if details.is_empty() {
    CaptureError::tool(program, output.status)
  } else {
    CaptureError::tool(program, details)
  })
}

/// An environment variable, with an empty value treated as unset.
pub(crate) fn env_nonempty(name: &str) -> Option<std::ffi::OsString> {
  std::env::var_os(name).filter(|value| !value.is_empty())
}
