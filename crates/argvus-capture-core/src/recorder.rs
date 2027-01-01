//! Screen recording with `gpu-screen-recorder` in a transient user unit.
//!
//! The unit survives the program that started it, and the taskbar follows it. The
//! state files in the cache are read by the taskbar, so their names and contents
//! are a contract.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::geometry::Rect;
use crate::settings::{Microphone, Settings};
use crate::{CaptureError, Result, env_nonempty, run};

pub const UNIT: &str = "argvus-screen-recorder.service";
/// The border around a recorded region. It ends with the recorder.
const FRAME_UNIT: &str = "argvus-capture-frame.service";
const PROGRAM: &str = "gpu-screen-recorder";

const POLL: Duration = Duration::from_millis(20);
/// The recorder opens its file in about 0.2 s; a slow encoder needs more.
const START_LIMIT: Duration = Duration::from_secs(10);
/// How long a long recording may take to be finished on a slow disk.
const SAVE_LIMIT: Duration = Duration::from_secs(120);
const REPLY_LIMIT: Duration = Duration::from_secs(3);

/// Session variables the recorder and the border need. The systemd user manager
/// does not always have them.
const SESSION_VARIABLES: [&str; 3] = [
  "WAYLAND_DISPLAY",
  "HYPRLAND_INSTANCE_SIGNATURE",
  "XDG_CURRENT_DESKTOP",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
  Stopped,
  Recording,
  Paused,
}

impl State {
  /// The state from the unit and the marker, by the rules of the taskbar.
  pub fn from_sources(active: bool, marker: &[u8]) -> Self {
    if !active {
      return Self::Stopped;
    }
    if marker.starts_with(b"paused") && marker[6..].iter().all(|byte| *byte == b'\n') {
      Self::Paused
    } else {
      Self::Recording
    }
  }
}

/// What a recording shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Area {
  Monitor(String),
  /// Also used for a window: Wayland has no recording by window without the
  /// portal, so the place where the window is gets recorded.
  Region(Rect),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
  pub area: Area,
  pub output: PathBuf,
  pub fps: u64,
  pub system_audio: bool,
  pub microphone: bool,
}

impl Request {
  pub fn new(area: Area, output: PathBuf, settings: &Settings) -> Self {
    Self {
      area,
      output,
      fps: settings.video_fps,
      system_audio: settings.system_audio,
      microphone: match settings.microphone {
        Microphone::Auto => microphone_is_usable(),
        Microphone::On => default_microphone().is_some(),
        Microphone::Off => false,
      },
    }
  }

  fn arguments(&self, socket: &Path) -> Vec<String> {
    let mut arguments: Vec<String> = match &self.area {
      Area::Monitor(name) => vec!["-w".into(), name.clone()],
      Area::Region(area) => vec![
        "-w".into(),
        "region".into(),
        "-region".into(),
        area.recorder_region(),
      ],
    };
    arguments.extend(["-f".into(), self.fps.to_string()]);
    // One `-a` with both sources mixes them. Two options would make two tracks,
    // and most players only play the first.
    let sources: Vec<&str> = [
      (self.system_audio, "default_output"),
      (self.microphone, "default_input"),
    ]
    .into_iter()
    .filter_map(|(enabled, source)| enabled.then_some(source))
    .collect();
    if !sources.is_empty() {
      arguments.extend(["-a".into(), sources.join("|")]);
    }
    arguments.extend([
      "-fallback-cpu-encoding".into(),
      "yes".into(),
      "-ipc".into(),
      socket.to_string_lossy().into_owned(),
      "-o".into(),
      self.output.to_string_lossy().into_owned(),
    ]);
    arguments
  }
}

/// The files that describe the current recording.
#[derive(Clone, Debug)]
pub struct Recorder {
  marker: PathBuf,
  output: PathBuf,
  microphone: PathBuf,
  socket: PathBuf,
}

/// The file next to `marker` that exists while the microphone is recorded.
pub fn microphone_marker(marker: &Path) -> PathBuf {
  marker.with_file_name("gpu-screen-recorder.microphone")
}

impl Recorder {
  /// The recorder of this session.
  ///
  /// # Errors
  ///
  /// Returns an error when the cache or the runtime directory is unknown.
  pub fn from_environment() -> Result<Self> {
    let cache = env_nonempty("ARGVUS_CACHE_HOME")
      .map(PathBuf::from)
      .or_else(|| env_nonempty("XDG_CACHE_HOME").map(|path| PathBuf::from(path).join("argvus")))
      .or_else(|| env_nonempty("HOME").map(|home| PathBuf::from(home).join(".cache/argvus")))
      .ok_or_else(|| CaptureError::Invalid("HOME is not set".into()))?;
    let runtime = env_nonempty("XDG_RUNTIME_DIR")
      .ok_or_else(|| CaptureError::Invalid("XDG_RUNTIME_DIR is not set".into()))?;
    Ok(Self::at(&cache.join("hypr"), &PathBuf::from(runtime)))
  }

  fn at(cache: &Path, runtime: &Path) -> Self {
    let marker = cache.join("gpu-screen-recorder.state");
    Self {
      output: cache.join("gpu-screen-recorder.output"),
      microphone: microphone_marker(&marker),
      socket: runtime.join("argvus/capture-recorder.sock"),
      marker,
    }
  }

  /// Waits for the other recorder commands to finish, so that two quick key
  /// presses are a start and then a pause, never two starts. The lock ends when
  /// the returned file is dropped.
  ///
  /// # Errors
  ///
  /// Returns the I/O error of the lock file.
  pub fn lock(&self) -> Result<File> {
    let directory = self.socket_directory()?;
    let file = OpenOptions::new()
      .create(true)
      .truncate(false)
      .write(true)
      .open(directory.join("capture-recorder.lock"))?;
    // SAFETY: the descriptor belongs to `file`, which outlives the call.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
      return Err(io::Error::last_os_error().into());
    }
    Ok(file)
  }

  pub fn state(&self) -> State {
    let active = unit_is_active();
    let marker = if active {
      fs::read(&self.marker).unwrap_or_default()
    } else {
      Vec::new()
    };
    State::from_sources(active, &marker)
  }

  /// The file of the current recording, when it is known.
  pub fn output(&self) -> Option<PathBuf> {
    let path = fs::read_to_string(&self.output).ok()?;
    let path = path.trim_end_matches('\n');
    (!path.is_empty()).then(|| PathBuf::from(path))
  }

  pub fn records_microphone(&self) -> bool {
    self.microphone.exists()
  }

  /// Starts a recording and returns once the recorder has opened its file.
  ///
  /// # Errors
  ///
  /// Returns an error when the recorder does not start. Nothing stays running.
  pub fn start(&self, request: &Request) -> Result<()> {
    self.socket_directory()?;
    // A socket left by a recorder that was killed would stop the new one.
    remove_if_present(&self.socket)?;
    let _ = systemctl(&["reset-failed", UNIT]);
    run(
      "systemd-run",
      transient_unit(UNIT, &[])
        .arg("--")
        .arg(PROGRAM)
        .args(request.arguments(&self.socket)),
    )?;
    let started = self
      .wait_until_ready(&request.output)
      .and_then(|()| self.write_state(request));
    if started.is_err() {
      let _ = systemctl(&["stop", UNIT]);
      self.clear();
    }
    started
  }

  fn write_state(&self, request: &Request) -> Result<()> {
    if let Some(directory) = self.marker.parent() {
      fs::create_dir_all(directory)?;
    }
    if request.microphone {
      fs::write(&self.microphone, b"")?;
    } else {
      remove_if_present(&self.microphone)?;
    }
    fs::write(&self.output, format!("{}\n", request.output.display()))?;
    // Last: the taskbar reads the other files when this one changes.
    self.write_marker("recording")
  }

  fn write_marker(&self, state: &str) -> Result<()> {
    Ok(fs::write(&self.marker, format!("{state}\n"))?)
  }

  fn wait_until_ready(&self, output: &Path) -> Result<()> {
    let deadline = Instant::now() + START_LIMIT;
    while Instant::now() < deadline {
      if output.exists() && self.socket.exists() {
        return Ok(());
      }
      if !unit_is_active() {
        return Err(start_failure(&recorder_messages()));
      }
      thread::sleep(POLL);
    }
    Err(CaptureError::tool(PROGRAM, "did not start in time"))
  }

  /// Pauses or resumes the current recording.
  ///
  /// # Errors
  ///
  /// Returns an error when the recorder does not accept the request.
  pub fn set_paused(&self, paused: bool) -> Result<()> {
    if self
      .request("set-paused", Some(json!(paused)), REPLY_LIMIT)
      .is_err()
    {
      // A recording started by an older version has no socket. Its signal only
      // toggles, which is right because the caller read the state before.
      signal("SIGUSR2")?;
    }
    self.write_marker(if paused { "paused" } else { "recording" })
  }

  /// Stops the recording and returns its file once it is complete.
  ///
  /// # Errors
  ///
  /// Returns an error when the recorder does not end or leaves no file.
  pub fn stop(&self) -> Result<PathBuf> {
    let known_output = self.output();
    let saved = match self.request("stop", None, SAVE_LIMIT) {
      Ok(reply) => reply["data"].as_str().map(PathBuf::from),
      Err(_) => {
        signal("SIGINT")?;
        None
      }
    };
    wait_until_stopped()?;
    self.clear();
    saved
      .or(known_output)
      .filter(|path| fs::metadata(path).is_ok_and(|file| file.len() > 0))
      .ok_or_else(|| CaptureError::tool(PROGRAM, "the recording was not saved"))
  }

  /// Forgets the state of a recording that has ended.
  pub fn clear(&self) {
    for path in [&self.output, &self.microphone, &self.marker] {
      // A file that stays behind is ignored: the state follows the unit.
      let _ = remove_if_present(path);
    }
  }

  /// Shows a border around the recorded region with `command`. systemd ends it
  /// together with the recorder.
  ///
  /// # Errors
  ///
  /// Returns the error of `systemd-run`.
  pub fn show_frame(&self, command: &mut Command) -> Result<()> {
    let binds = format!("--property=BindsTo={UNIT}");
    let after = format!("--property=After={UNIT}");
    run(
      "systemd-run",
      transient_unit(FRAME_UNIT, &[&binds, &after])
        .arg("--")
        .arg(command.get_program())
        .args(command.get_args()),
    )
    .map(|_| ())
  }

  fn request(&self, name: &str, data: Option<Value>, limit: Duration) -> Result<Value> {
    let mut stream = UnixStream::connect(&self.socket)?;
    stream.set_write_timeout(Some(REPLY_LIMIT))?;
    stream.set_read_timeout(Some(limit))?;
    let mut request = json!({"id": 1, "name": name});
    if let Some(data) = data {
      request["data"] = data;
    }
    stream.write_all(format!("{request}\n").as_bytes())?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    let reply: Value =
      serde_json::from_str(&line).map_err(|error| CaptureError::tool(PROGRAM, error))?;
    if reply["result"].as_str() == Some("ok") {
      Ok(reply)
    } else {
      let reason = reply["data"].as_str().unwrap_or("the request was refused");
      Err(CaptureError::tool(PROGRAM, reason))
    }
  }

  fn socket_directory(&self) -> Result<&Path> {
    let directory = self
      .socket
      .parent()
      .ok_or_else(|| CaptureError::Invalid("invalid recorder socket".into()))?;
    fs::DirBuilder::new()
      .recursive(true)
      .mode(0o700)
      .create(directory)?;
    Ok(directory)
  }
}

fn remove_if_present(path: &Path) -> io::Result<()> {
  match fs::remove_file(path) {
    Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
    _ => Ok(()),
  }
}

fn transient_unit(unit: &str, options: &[&str]) -> Command {
  let mut command = Command::new("systemd-run");
  command
    .args(["--user", "--quiet", "--collect"])
    .arg(format!("--unit={unit}"))
    .arg("--property=Type=exec")
    .args(options);
  for name in SESSION_VARIABLES {
    if let Some(value) = env_nonempty(name) {
      let mut option = std::ffi::OsString::from(format!("--setenv={name}="));
      option.push(value);
      command.arg(option);
    }
  }
  command
}

fn systemctl(arguments: &[&str]) -> bool {
  Command::new("systemctl")
    .arg("--user")
    .args(arguments)
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .status()
    .is_ok_and(|status| status.success())
}

/// What the recorder printed in the last attempt. Its unit is gone by now, but
/// the journal keeps the messages.
fn recorder_messages() -> String {
  Command::new("journalctl")
    .args(["--user", "--quiet", "--output=cat", "--lines=40"])
    .arg(format!("--since=-{}s", START_LIMIT.as_secs() + 5))
    .arg(format!("--unit={UNIT}"))
    .stdin(Stdio::null())
    .output()
    .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
    .unwrap_or_default()
}

/// Explains why the recorder ended before it opened its file.
fn start_failure(messages: &str) -> CaptureError {
  if messages.contains("(software rendering)") {
    return CaptureError::SoftwareRendering;
  }
  let reason = messages
    .lines()
    .rev()
    .find_map(|line| line.trim().strip_prefix("gsr error: "));
  CaptureError::tool(PROGRAM, reason.unwrap_or("stopped while starting"))
}

fn unit_is_active() -> bool {
  systemctl(&["is-active", "--quiet", UNIT])
}

fn signal(name: &str) -> Result<()> {
  if systemctl(&[
    "kill",
    "--kill-whom=main",
    &format!("--signal={name}"),
    UNIT,
  ]) {
    Ok(())
  } else {
    Err(CaptureError::tool("systemctl", format!("{name} failed")))
  }
}

fn wait_until_stopped() -> Result<()> {
  let deadline = Instant::now() + SAVE_LIMIT;
  while unit_is_active() {
    if Instant::now() >= deadline {
      return Err(CaptureError::tool(PROGRAM, "did not stop in time"));
    }
    thread::sleep(POLL);
  }
  Ok(())
}

/// Whether there is a microphone and it is not muted.
pub fn microphone_is_usable() -> bool {
  default_microphone().is_some_and(|source| {
    pactl(&["get-source-mute", &source])
      .is_some_and(|reply| reply.trim_end().to_ascii_lowercase().ends_with("no"))
  })
}

/// The default input, unless it is the monitor of an output.
fn default_microphone() -> Option<String> {
  let source = pactl(&["get-default-source"])?.trim().to_owned();
  if source.is_empty() || source.ends_with(".monitor") {
    return None;
  }
  let exists = pactl(&["list", "short", "sources"])?
    .lines()
    .any(|line| line.split_whitespace().nth(1) == Some(&source));
  exists.then_some(source)
}

fn pactl(arguments: &[&str]) -> Option<String> {
  let output = run(
    "pactl",
    Command::new("pactl").env("LC_ALL", "C").args(arguments),
  )
  .ok()?;
  String::from_utf8(output.stdout).ok()
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::net::UnixListener;

  fn request(system_audio: bool, microphone: bool) -> Request {
    Request {
      area: Area::Monitor("DP-1".into()),
      output: "/tmp/video.mkv".into(),
      fps: 60,
      system_audio,
      microphone,
    }
  }

  fn option<'a>(arguments: &'a [String], name: &str) -> Vec<&'a str> {
    arguments
      .windows(2)
      .filter(|pair| pair[0] == name)
      .map(|pair| pair[1].as_str())
      .collect()
  }

  #[test]
  fn a_failed_start_explains_its_cause() {
    let software = "gsr error: your opengl environment is not properly setup. It's using \
      llvmpipe (software rendering) for opengl\ngsr error: failed to load opengl\n";
    assert!(matches!(
      start_failure(software),
      CaptureError::SoftwareRendering
    ));
    assert_eq!(
      start_failure("gsr info: starting\ngsr error: no such monitor\n").to_string(),
      "gpu-screen-recorder: no such monitor"
    );
    assert_eq!(
      start_failure("").to_string(),
      "gpu-screen-recorder: stopped while starting"
    );
  }

  #[test]
  fn sound_and_microphone_share_one_track() {
    for (system_audio, microphone, expected) in [
      (true, true, vec!["default_output|default_input"]),
      (true, false, vec!["default_output"]),
      (false, true, vec!["default_input"]),
      (false, false, vec![]),
    ] {
      let arguments = request(system_audio, microphone).arguments(Path::new("/run/sock"));
      assert_eq!(option(&arguments, "-a"), expected);
    }
  }

  #[test]
  fn regions_are_recorded_by_position() {
    let arguments = Request {
      area: Area::Region(Rect::new(-20, 5, 640, 480)),
      ..request(true, false)
    }
    .arguments(Path::new("/run/sock"));
    assert_eq!(option(&arguments, "-w"), ["region"]);
    assert_eq!(option(&arguments, "-region"), ["640x480-20+5"]);
    assert_eq!(option(&arguments, "-ipc"), ["/run/sock"]);
    assert_eq!(option(&arguments, "-o"), ["/tmp/video.mkv"]);
  }

  #[test]
  fn state_follows_the_unit_and_then_the_marker() {
    for (active, marker, expected) in [
      (false, b"paused\n".as_slice(), State::Stopped),
      (true, b"paused\n", State::Paused),
      (true, b"paused later", State::Recording),
      (true, b"recording\n", State::Recording),
      (true, b"", State::Recording),
    ] {
      assert_eq!(State::from_sources(active, marker), expected);
    }
  }

  /// Answers one request with `reply` and returns what was asked.
  fn exchange(reply: &'static str) -> (Result<Value>, Value) {
    let directory = tempfile::tempdir().unwrap();
    let recorder = Recorder::at(directory.path(), directory.path());
    recorder.socket_directory().unwrap();
    let listener = UnixListener::bind(&recorder.socket).unwrap();
    let server = thread::spawn(move || {
      let (stream, _) = listener.accept().unwrap();
      let mut line = String::new();
      BufReader::new(&stream).read_line(&mut line).unwrap();
      (&stream).write_all(reply.as_bytes()).unwrap();
      serde_json::from_str(&line).unwrap()
    });
    let answer = recorder.request("set-paused", Some(json!(true)), REPLY_LIMIT);
    (answer, server.join().unwrap())
  }

  #[test]
  fn speaks_the_socket_protocol_of_the_recorder() {
    let (answer, request) = exchange("{\"id\":1,\"result\":\"ok\",\"data\":\"/v.mkv\"}\n");
    assert_eq!(answer.unwrap()["data"], "/v.mkv");
    assert_eq!(
      request,
      json!({"id": 1, "name": "set-paused", "data": true})
    );
    let (answer, _) = exchange("{\"id\":1,\"result\":\"error\",\"data\":\"not recording\"}\n");
    assert!(answer.unwrap_err().to_string().contains("not recording"));
    let (answer, _) = exchange("not json\n");
    assert!(answer.is_err());
  }

  #[test]
  fn a_missing_socket_is_an_error_so_the_signal_is_used() {
    let directory = tempfile::tempdir().unwrap();
    let recorder = Recorder::at(directory.path(), directory.path());
    assert!(recorder.request("stop", None, REPLY_LIMIT).is_err());
  }

  #[test]
  fn the_state_files_keep_the_contract_of_the_taskbar() {
    let directory = tempfile::tempdir().unwrap();
    let recorder = Recorder::at(&directory.path().join("hypr"), directory.path());
    recorder.write_state(&request(true, true)).unwrap();
    let read = |name: &str| fs::read_to_string(directory.path().join("hypr").join(name)).unwrap();
    assert_eq!(read("gpu-screen-recorder.state"), "recording\n");
    assert_eq!(read("gpu-screen-recorder.output"), "/tmp/video.mkv\n");
    assert!(recorder.records_microphone());
    assert_eq!(recorder.output(), Some("/tmp/video.mkv".into()));
    recorder.write_state(&request(true, false)).unwrap();
    assert!(!recorder.records_microphone());
    recorder.clear();
    assert_eq!(recorder.output(), None);
  }
}
