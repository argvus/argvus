//! ARGVUS Wallpapers: a gallery of theme wallpapers, in GTK or in the terminal.
mod backend;
mod gtk_ui;
mod tui;

use std::process::ExitCode;

/// Window class of the Kitty window that hosts the terminal gallery.
const TUI_CLASS: &str = "argvus-wallpapers-tui";

fn main() -> ExitCode {
  let arguments: Vec<_> = std::env::args().skip(1).collect();
  match arguments
    .iter()
    .map(String::as_str)
    .collect::<Vec<_>>()
    .as_slice()
  {
    [] | ["--gui"] => gtk_ui::run().into(),
    ["--tui"] => open_terminal(),
    ["--pick-file"] => pick_file(),
    ["--help" | "-h"] => {
      println!("usage: argvus wallpapers [--gui|--tui]");
      ExitCode::SUCCESS
    }
    _ => {
      eprintln!("usage: argvus wallpapers [--gui|--tui]");
      ExitCode::from(2)
    }
  }
}

/// Draws the gallery in its own window, which is opened first when needed.
fn open_terminal() -> ExitCode {
  if !argvus_tui_terminal::in_application_window(TUI_CLASS) {
    let title = argvus_i18n::tr(
      argvus_i18n::Lang::for_domain(&argvus_i18n::user_locale(), "appearance"),
      "wallpapers.title",
    );
    return argvus_tui_terminal::open_application_window(TUI_CLASS, title);
  }
  match tui::run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      eprintln!("argvus wallpapers: {error}");
      ExitCode::FAILURE
    }
  }
}

/// Prints the image chosen in the native file chooser, or nothing when it is
/// dismissed. The shared file picker runs this command.
fn pick_file() -> ExitCode {
  match gtk_ui::native_file() {
    Ok(path) => {
      if let Some(path) = path {
        print!("{}", path.display());
      }
      ExitCode::SUCCESS
    }
    Err(error) => {
      eprintln!("{error}");
      ExitCode::FAILURE
    }
  }
}
