//! The command line of `argvus capture`.

use std::path::PathBuf;

use argvus_capture_core::geometry::Rect;
use argvus_capture_core::settings::DELAYS;

use crate::keys::{Action, Mode, Scope};

pub const USAGE: &str = "usage: argvus capture
       argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
       argvus capture video [toggle|stop|status] [region|window|monitor]
       argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
       argvus capture history [--gui|--tui]";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Invocation {
  Help,
  /// The overlay, with what the command line already decided.
  Overlay {
    mode: Mode,
    options: Options,
  },
  Image {
    scope: Scope,
    options: Options,
  },
  Text {
    scope: Scope,
    options: Options,
  },
  ToggleRecording(Scope),
  StopRecording,
  RecordingStatus,
  History(Option<Interface>),
  /// The commands below are started by this program itself.
  Notify {
    video: bool,
    path: PathBuf,
  },
  RecordingFrame(Rect),
  Pin(PathBuf),
  /// The overlay, once the history has left the screen.
  AfterHistory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interface {
  Graphical,
  Terminal,
}

/// Values that replace the preferences for one capture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
  pub delay: Option<u64>,
  pub show_cursor: bool,
  pub action: Option<Action>,
  pub language: Option<String>,
  pub stdout: bool,
}

/// Reads the arguments, or returns `None` when they are not valid.
pub fn parse(arguments: &[String]) -> Option<Invocation> {
  let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
  match words.as_slice() {
    [] => Some(Invocation::Overlay {
      mode: Mode::Image,
      options: Options::default(),
    }),
    ["--help" | "-h" | "help"] => Some(Invocation::Help),
    ["image", rest @ ..] => parse_image(rest),
    ["video", rest @ ..] => parse_video(rest),
    ["text", rest @ ..] => parse_text(rest),
    ["history"] => Some(Invocation::History(None)),
    ["history", "--gui"] => Some(Invocation::History(Some(Interface::Graphical))),
    ["history", "--tui"] => Some(Invocation::History(Some(Interface::Terminal))),
    ["--notify-image", path] => Some(Invocation::Notify {
      video: false,
      path: path.into(),
    }),
    ["--notify-video", path] => Some(Invocation::Notify {
      video: true,
      path: path.into(),
    }),
    ["--recording-frame", area] => area.parse().ok().map(Invocation::RecordingFrame),
    ["--pin", path] => Some(Invocation::Pin(path.into())),
    ["--after-history"] => Some(Invocation::AfterHistory),
    _ => None,
  }
}

fn scope(word: &str) -> Option<Scope> {
  match word {
    "region" => Some(Scope::Region),
    "window" => Some(Scope::Window),
    "monitor" => Some(Scope::Monitor),
    "all" => Some(Scope::All),
    _ => None,
  }
}

/// Takes the scope from the front of the words, when there is one.
fn leading_scope<'a, 'b>(words: &'a [&'b str]) -> (Scope, &'a [&'b str]) {
  match words
    .split_first()
    .and_then(|(word, rest)| Some((scope(word)?, rest)))
  {
    Some(found) => found,
    None => (Scope::Region, words),
  }
}

fn parse_image(words: &[&str]) -> Option<Invocation> {
  let (scope, words) = leading_scope(words);
  let mut options = Options::default();
  let mut words = words.iter();
  while let Some(word) = words.next() {
    let action = match *word {
      "--delay" if options.delay.is_none() => {
        let delay = words.next()?.parse().ok()?;
        options.delay = Some(DELAYS.contains(&delay).then_some(delay)?);
        continue;
      }
      "--cursor" if !options.show_cursor => {
        options.show_cursor = true;
        continue;
      }
      "--copy" => Action::Copy,
      "--save" => Action::Save,
      "--annotate" => Action::Annotate,
      _ => return None,
    };
    if options.action.replace(action).is_some() {
      return None;
    }
  }
  Some(if scope == Scope::Region {
    Invocation::Overlay {
      mode: Mode::Image,
      options,
    }
  } else {
    Invocation::Image { scope, options }
  })
}

fn parse_video(words: &[&str]) -> Option<Invocation> {
  match words {
    ["stop"] => return Some(Invocation::StopRecording),
    ["status"] => return Some(Invocation::RecordingStatus),
    _ => {}
  }
  let words = words.strip_prefix(&["toggle"]).unwrap_or(words);
  match words {
    [] => Some(Invocation::ToggleRecording(Scope::Monitor)),
    [word] => scope(word)
      .filter(|scope| *scope != Scope::All)
      .map(Invocation::ToggleRecording),
    _ => None,
  }
}

fn parse_text(words: &[&str]) -> Option<Invocation> {
  let (scope, words) = leading_scope(words);
  if scope == Scope::All {
    return None;
  }
  let mut options = Options::default();
  let mut words = words.iter();
  while let Some(word) = words.next() {
    match *word {
      "--lang" if options.language.is_none() => {
        options.language = Some((*words.next()?).to_owned());
      }
      "--stdout" if !options.stdout => options.stdout = true,
      _ => return None,
    }
  }
  Some(if scope == Scope::Region {
    Invocation::Overlay {
      mode: Mode::Text,
      options,
    }
  } else {
    Invocation::Text { scope, options }
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  fn read(line: &str) -> Option<Invocation> {
    parse(
      &line
        .split_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>(),
    )
  }

  #[test]
  fn regions_open_the_overlay_and_other_scopes_act_at_once() {
    for line in ["", "image", "image region"] {
      assert_eq!(
        read(line),
        Some(Invocation::Overlay {
          mode: Mode::Image,
          options: Options::default()
        }),
        "{line}"
      );
    }
    assert_eq!(
      read("image window --delay 3 --cursor --copy"),
      Some(Invocation::Image {
        scope: Scope::Window,
        options: Options {
          delay: Some(3),
          show_cursor: true,
          action: Some(Action::Copy),
          ..Options::default()
        }
      })
    );
  }

  #[test]
  fn recording_commands_default_to_the_monitor() {
    for line in ["video", "video toggle", "video toggle monitor"] {
      assert_eq!(
        read(line),
        Some(Invocation::ToggleRecording(Scope::Monitor))
      );
    }
    assert_eq!(
      read("video region"),
      Some(Invocation::ToggleRecording(Scope::Region))
    );
    assert_eq!(read("video stop"), Some(Invocation::StopRecording));
    assert_eq!(read("video status"), Some(Invocation::RecordingStatus));
  }

  #[test]
  fn text_accepts_a_language_and_the_standard_output() {
    assert_eq!(
      read("text monitor --lang por --stdout"),
      Some(Invocation::Text {
        scope: Scope::Monitor,
        options: Options {
          language: Some("por".into()),
          stdout: true,
          ..Options::default()
        }
      })
    );
  }

  #[test]
  fn invalid_lines_are_refused() {
    for line in [
      "picture",
      "image window monitor",
      "image --delay",
      "image --delay 7",
      "image --copy --save",
      "video all",
      "video stop now",
      "text all",
      "text --lang",
      "history --web",
      "--recording-frame nothing",
    ] {
      assert_eq!(read(line), None, "{line}");
    }
  }
}
