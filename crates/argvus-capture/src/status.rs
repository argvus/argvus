//! `argvus capture video status`: the recorder as one JSON line for the taskbar.

use argvus_capture_core::Result;
use argvus_capture_core::recorder::{Recorder, State};

use crate::text::{recording, tr};

pub fn print() -> Result<()> {
  let recorder = Recorder::from_environment()?;
  println!("{}", line(recorder.state(), recorder.records_microphone()));
  Ok(())
}

fn line(state: State, records_microphone: bool) -> String {
  let (glyph, class, label) = match state {
    State::Stopped => ('\u{edad}', "stopped", recording("none")),
    State::Recording => ('\u{f03d}', "recording", recording("started")),
    State::Paused => ('\u{f04c}', "paused", recording("paused")),
  };
  let tooltip = if state != State::Stopped && records_microphone {
    format!("{label} · {}", tr("notice.microphone_on"))
  } else {
    label.to_owned()
  };
  // The class is ASCII and the escapes come from the JSON rules for strings.
  format!(
    "{{\"text\":\"<span font_family='Symbols Nerd Font Mono'>{glyph}</span>\",\"tooltip\":\"{}\",\"class\":\"{class}\"}}",
    tooltip.replace('\\', "\\\\").replace('"', "\\\"")
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_line_keeps_the_contract_of_the_taskbar() {
    assert!(line(State::Stopped, true).ends_with("\"class\":\"stopped\"}"));
    let recording = line(State::Recording, false);
    assert!(recording.contains("Symbols Nerd Font Mono'>\u{f03d}</span>"));
    assert!(recording.ends_with("\"class\":\"recording\"}"));
    assert!(line(State::Paused, false).contains('\u{f04c}'));
  }

  #[test]
  fn the_tooltip_tells_when_the_microphone_is_recorded() {
    let microphone = tr("notice.microphone_on");
    assert!(line(State::Recording, true).contains(microphone));
    assert!(!line(State::Recording, false).contains(microphone));
    assert!(!line(State::Stopped, true).contains(microphone));
  }
}
