//! ARGVUS Capture: screenshots, recordings, text and QR codes, all from the
//! keyboard. `argvus capture` runs this private executable.

mod actions;
mod canvas;
mod cli;
mod controls;
mod countdown;
mod frame;
mod history;
mod keys;
mod model;
mod overlay;
mod pin;
mod session;
mod status;
mod surface;
mod text;

use std::process::ExitCode;

use argvus_capture_core::Result;

use crate::cli::{Invocation, Options};
use crate::keys::Mode;

/// The status of an invalid command line.
const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
  let arguments: Option<Vec<String>> = std::env::args_os()
    .skip(1)
    .map(|argument| argument.into_string().ok())
    .collect();
  let Some(invocation) = arguments.as_deref().and_then(cli::parse) else {
    eprintln!("{}", cli::USAGE);
    return ExitCode::from(USAGE_ERROR);
  };
  match run(invocation) {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      actions::report(&error);
      ExitCode::FAILURE
    }
  }
}

fn run(invocation: Invocation) -> Result<()> {
  match invocation {
    Invocation::Help => {
      println!("{}", cli::USAGE);
      Ok(())
    }
    Invocation::Overlay { mode, options } => session::interactive(mode, &options),
    Invocation::Image { scope, options } => session::direct_image(scope, &options),
    Invocation::Text { scope, options } => session::direct_text(scope, &options),
    Invocation::ToggleRecording(scope) => session::toggle_recording(scope),
    Invocation::StopRecording => session::stop_recording(),
    Invocation::RecordingStatus => status::print(),
    Invocation::History(interface) => history::open(interface),
    Invocation::Notify { video, path } => actions::notify_saved(&path, video),
    Invocation::RecordingFrame(region) => frame::run(region),
    Invocation::Pin(path) => pin::run(&path),
    Invocation::AfterHistory => {
      history::wait_until_closed();
      session::interactive(Mode::Image, &Options::default())
    }
  }
}
