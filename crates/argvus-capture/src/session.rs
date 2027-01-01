//! The flows of the commands: from the arguments to a finished capture.

use argvus_capture_core::output::{self, Kind};
use argvus_capture_core::recorder::{Area, Recorder, Request, State};
use argvus_capture_core::settings::{Microphone, Settings};
use argvus_capture_core::shot::{self, Snapshot, Subject};
use argvus_capture_core::targets::{Monitor, Targets, Window};
use argvus_capture_core::{CaptureError, Result, geometry::Rect};
use argvus_single_instance::{Claim, Target as InstanceTarget};
use image::RgbImage;

use crate::actions;
use crate::cli::Options;
use crate::countdown;
use crate::keys::{Action, Mode, Scope};
use crate::model::{Selection, Target, Task};
use crate::overlay::{self, Choice};
use crate::text::{recording, tr};

const RECORD_ICON: &str = "media-record";

/// Opens the overlay and carries out the choice. A second call while a
/// countdown runs cancels it, and never opens a second overlay.
pub fn interactive(mode: Mode, options: &Options) -> Result<()> {
  let claim =
    argvus_single_instance::claim("capture", InstanceTarget::Namespace(overlay::NAMESPACE))?;
  let Claim::Start(guard) = claim else {
    countdown::cancel_running();
    return Ok(());
  };
  let mut settings = Settings::load();
  settings.delay = options.delay.unwrap_or(settings.delay);
  settings.show_cursor |= options.show_cursor;
  if let Some(action) = options.action {
    settings.region_action = region_action(action);
  }
  let (selection, frozen) = match overlay::choose(mode, Scope::Region, &settings)? {
    Choice::Closed => return Ok(()),
    Choice::History => {
      drop(guard);
      return crate::history::open(None);
    }
    Choice::Selected(selection, frozen) => (selection, frozen),
  };
  let show_cursor = matches!(
    selection.task,
    Task::Image {
      show_cursor: true,
      ..
    }
  );
  if !countdown::run(selection.delay, monitor_of(&selection.target)?.as_ref())? {
    return Ok(());
  }
  if let Task::Record {
    system_audio,
    microphone,
  } = selection.task
  {
    settings.system_audio = system_audio;
    if let Some(records) = microphone {
      settings.microphone = if records {
        Microphone::On
      } else {
        Microphone::Off
      };
    }
    let recorder = Recorder::from_environment()?;
    let _lock = recorder.lock()?;
    if recorder.state() != State::Stopped {
      return Err(CaptureError::Invalid(
        tr("error.already_recording").to_owned(),
      ));
    }
    return start_recording(&recorder, area_of(&selection.target)?, &settings);
  }
  let image = if selection.delay == 0 {
    picture(&selection, frozen.snapshot(show_cursor), show_cursor)?
  } else {
    // The user waited to prepare the screen, so the frozen picture is too old.
    let (selection, targets) = refreshed(selection.clone())?;
    let snapshot = Snapshot::take(&targets.monitors, show_cursor)?;
    picture(&selection, &snapshot, show_cursor)?
  };
  drop(frozen);
  drop(guard);
  match selection.task {
    Task::Text { language } => {
      let language = options.language.as_deref().or(language.as_deref());
      actions::read_text(&image, language, options.stdout)
    }
    Task::Image { action, .. } => actions::deliver(&image, action, &settings),
    Task::Record { .. } => Ok(()),
  }
}

const fn region_action(action: Action) -> argvus_capture_core::settings::RegionAction {
  use argvus_capture_core::settings::RegionAction;
  match action {
    Action::Copy => RegionAction::Copy,
    Action::Save => RegionAction::Save,
    _ => RegionAction::Annotate,
  }
}

fn picture(selection: &Selection, snapshot: &Snapshot, show_cursor: bool) -> Result<RgbImage> {
  match &selection.target {
    Target::Region(area) => snapshot.region(*area),
    Target::Monitor(monitor) => snapshot.region(monitor.area),
    Target::Window(window) => snapshot.window(window, show_cursor),
    Target::All => {
      let area = snapshot
        .frames
        .iter()
        .map(|frame| frame.area)
        .reduce(Rect::union)
        .ok_or_else(|| CaptureError::Invalid("no monitor to capture".into()))?;
      snapshot.region(area)
    }
  }
}

/// Finds the chosen window where it is now, after the countdown.
fn refreshed(mut selection: Selection) -> Result<(Selection, Targets)> {
  let targets = Targets::load()?;
  if let Target::Window(chosen) = &selection.target
    && chosen.toplevel_id.is_some()
  {
    let current: Option<&Window> = targets
      .windows
      .iter()
      .find(|window| window.toplevel_id == chosen.toplevel_id);
    let window = current
      .cloned()
      .ok_or_else(|| CaptureError::Invalid(tr("error.window_closed").to_owned()))?;
    selection.target = Target::Window(window);
  }
  Ok((selection, targets))
}

fn monitor_of(target: &Target) -> Result<Option<Monitor>> {
  let area = match target {
    Target::Monitor(monitor) => return Ok(Some(monitor.clone())),
    Target::Region(area) => *area,
    Target::Window(window) => window.area,
    Target::All => return Ok(Targets::load()?.focused_monitor().cloned()),
  };
  Ok(main_monitor(&Targets::load()?, area).cloned())
}

/// The monitor that shows most of `area`.
fn main_monitor(targets: &Targets, area: Rect) -> Option<&Monitor> {
  let shown = |monitor: &&Monitor| {
    monitor
      .area
      .intersection(area)
      .map_or(0, |part| i64::from(part.width) * i64::from(part.height))
  };
  targets
    .monitors
    .iter()
    .filter(|monitor| shown(monitor) > 0)
    .max_by_key(shown)
}

/// What the recorder receives. It records one monitor at a time, so a region
/// that spans two is reduced to the part on the main one.
fn area_of(target: &Target) -> Result<Area> {
  let area = match target {
    Target::Monitor(monitor) => return Ok(Area::Monitor(monitor.name.clone())),
    Target::Region(area) => *area,
    Target::Window(window) => window.area,
    Target::All => {
      return Err(CaptureError::Invalid(
        "all monitors cannot be recorded".into(),
      ));
    }
  };
  let targets = Targets::load()?;
  main_monitor(&targets, area)
    .and_then(|monitor| monitor.area.intersection(area))
    .map(Area::Region)
    .ok_or_else(|| CaptureError::Invalid("the area is outside the screen".into()))
}

/// Captures the focused window or monitor, or every monitor, without questions.
pub fn direct_image(scope: Scope, options: &Options) -> Result<()> {
  let settings = Settings::load();
  let show_cursor = options.show_cursor || settings.show_cursor;
  let Some(image) = direct_picture(scope, options.delay.unwrap_or(0), show_cursor)? else {
    return Ok(());
  };
  actions::deliver(&image, options.action.unwrap_or(Action::Save), &settings)
}

/// Reads the text of the focused window or monitor.
pub fn direct_text(scope: Scope, options: &Options) -> Result<()> {
  let Some(image) = direct_picture(scope, 0, false)? else {
    return Ok(());
  };
  actions::read_text(&image, options.language.as_deref(), options.stdout)
}

/// `None` when the countdown was cancelled.
fn direct_picture(scope: Scope, delay: u64, show_cursor: bool) -> Result<Option<RgbImage>> {
  let subject = match scope {
    Scope::Window => Subject::FocusedWindow,
    Scope::All => Subject::AllMonitors,
    Scope::Monitor | Scope::Region => Subject::FocusedMonitor,
  };
  if delay > 0 {
    let targets = Targets::load()?;
    if !countdown::run(delay, targets.focused_monitor())? {
      return Ok(None);
    }
  }
  shot::capture(subject, show_cursor).map(Some)
}

/// Starts a recording, or pauses or resumes the current one, whatever it shows.
pub fn toggle_recording(scope: Scope) -> Result<()> {
  let recorder = Recorder::from_environment()?;
  let lock = recorder.lock()?;
  let state = recorder.state();
  if state == State::Stopped {
    let targets = Targets::load()?;
    let target = match scope {
      Scope::Region => {
        drop(lock);
        return interactive(Mode::Video, &Options::default());
      }
      Scope::Window => targets.focused_window().cloned().map(Target::Window),
      Scope::Monitor | Scope::All => targets.focused_monitor().cloned().map(Target::Monitor),
    }
    .ok_or_else(|| CaptureError::Invalid(tr("hint.no_window").to_owned()))?;
    return start_recording(&recorder, area_of(&target)?, &Settings::load());
  }
  let pauses = state == State::Recording;
  recorder.set_paused(pauses)?;
  let message = recording(if pauses { "paused" } else { "resumed" });
  actions::notify(RECORD_ICON, message, &recording_name(&recorder));
  Ok(())
}

fn start_recording(recorder: &Recorder, area: Area, settings: &Settings) -> Result<()> {
  let directory = output::directory(Kind::Video, settings)?;
  let stem = output::stem(Kind::Video, chrono::Local::now());
  let path = output::free_path(&directory, &stem, settings.video_format.as_str())?;
  let request = Request::new(area, path, settings);
  recorder.start(&request).map_err(|error| {
    let reason = match error {
      CaptureError::SoftwareRendering => tr("error.software_rendering").to_owned(),
      error => error.to_string(),
    };
    CaptureError::Invalid(format!("{}\n{reason}", recording("failed")))
  })?;
  if let Area::Region(region) = &request.area {
    let framed = actions::own_command().and_then(|mut command| {
      recorder.show_frame(command.arg("--recording-frame").arg(region.to_string()))
    });
    if let Err(error) = framed {
      // The border only helps; the recording goes on without it.
      eprintln!("argvus capture: {error}");
    }
  }
  let microphone = tr(if request.microphone {
    "notice.microphone_on"
  } else {
    "notice.microphone_off"
  });
  let body = format!("{}\n{microphone}", recording_name(recorder));
  actions::notify(RECORD_ICON, recording("started"), &body);
  Ok(())
}

pub fn stop_recording() -> Result<()> {
  let recorder = Recorder::from_environment()?;
  let _lock = recorder.lock()?;
  if recorder.state() == State::Stopped {
    recorder.clear();
    actions::notify(RECORD_ICON, recording("none"), "");
    return Ok(());
  }
  let path = recorder.stop()?;
  actions::start_notification("--notify-video", &path);
  Ok(())
}

fn recording_name(recorder: &Recorder) -> String {
  recorder
    .output()
    .and_then(|path| Some(path.file_name()?.to_string_lossy().into_owned()))
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_region_belongs_to_the_monitor_that_shows_most_of_it() {
    let monitor = |name: &str, x| Monitor {
      name: name.into(),
      area: Rect::new(x, 0, 100, 100),
      scale: 1.0,
      focused: false,
    };
    let targets = Targets {
      monitors: vec![monitor("left", -100), monitor("right", 0)],
      windows: vec![],
    };
    let name = |area| main_monitor(&targets, area).map(|monitor| monitor.name.as_str());
    assert_eq!(name(Rect::new(-10, 0, 50, 50)), Some("right"));
    assert_eq!(name(Rect::new(-40, 0, 50, 50)), Some("left"));
    assert_eq!(name(Rect::new(500, 0, 50, 50)), None);
  }
}
