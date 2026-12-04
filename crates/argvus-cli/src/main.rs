// SPDX-License-Identifier: GPL-3.0
// Copyright (C) 2026 ARGVUS Contributors
//! `argvus`: the public command dispatcher of the ARGVUS desktop. Each subcommand
//! is served by a private executable, a packaged script or an internal route. The
//! dispatcher replaces its own process with the target, so arguments, stdio,
//! signals and the exit status pass through unchanged.

mod accessibility;
mod appearance_picker;
mod apps;
mod assistive_tools;
mod clipboard;
mod commands;
mod control_center;
mod copy;
mod dictation;
mod dictation_result;
mod dispatch;
mod exec;
mod focus_status;
mod hugama;
mod hugama_actions;
mod launcher_desktop;
mod launcher_picker;
mod launcher_tui;
mod lock_timeout;
mod notifications_taskbar;
mod ocr;
mod password_generator;
mod paths;
mod reader_voice;
mod recording_taskbar;
mod script;
mod setup;
mod snippets_tui;
mod update;
mod usage;
mod weather;
mod welcome;

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
  let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
  match dispatch::run(&arguments) {
    Ok(exit_code) => exit_code,
    Err(failure) => {
      if !failure.message().is_empty() {
        eprintln!("{}", failure.message());
      }
      ExitCode::from(failure.code())
    }
  }
}
