//! PipeWire source discovery and transient microphone metering.
use argvus_control_center_core::{
  capabilities::resolve_executable,
  jobs::{JobHandle, JobManager, JobState},
  process::{ProcessRequest, ProcessRunner, SystemProcessRunner, command},
  sanitize::terminal_text,
};
use serde_json::Value;
use std::{
  io::{self, Read, Write},
  os::{fd::OwnedFd, unix::net::UnixStream},
  path::{Path, PathBuf},
  process::{Child, Stdio},
  sync::{
    Arc,
    atomic::{AtomicU16, Ordering},
  },
  thread,
  time::{Duration, Instant},
};

#[derive(Debug)]
pub(crate) struct Source {
  pub serial: u64,
  pub label: String,
  pub default: bool,
}

fn sources(bytes: &[u8]) -> serde_json::Result<Vec<Source>> {
  let objects: Vec<Value> = serde_json::from_slice(bytes)?;
  let default = objects
    .iter()
    .filter(|object| {
      object["type"] == "PipeWire:Interface:Metadata"
        && object["props"]["metadata.name"] == "default"
    })
    .filter_map(|object| object["metadata"].as_array())
    .flatten()
    .find(|entry| entry["subject"] == 0 && entry["key"] == "default.audio.source")
    .and_then(|entry| entry["value"]["name"].as_str());
  let mut sources: Vec<_> = objects
    .iter()
    .filter_map(|object| {
      if object["type"] != "PipeWire:Interface:Node" {
        return None;
      }
      let props = &object["info"]["props"];
      let name = props["node.name"].as_str()?;
      if !matches!(
        props["media.class"].as_str(),
        Some("Audio/Source" | "Audio/Source/Virtual")
      ) || name.ends_with(".monitor")
      {
        return None;
      }
      let serial = props["object.serial"]
        .as_u64()
        .filter(|serial| *serial > 0)?;
      let label = props["node.description"]
        .as_str()
        .or_else(|| props["node.nick"].as_str())
        .unwrap_or(name);
      Some(Source {
        serial,
        label: terminal_text(label),
        default: default == Some(name),
      })
    })
    .collect();
  sources.sort_by(|a, b| a.label.cmp(&b.label).then(a.serial.cmp(&b.serial)));
  Ok(sources)
}

pub(crate) fn discover() -> Result<Vec<Source>, String> {
  let program = resolve_executable("pw-dump").ok_or("pw-dump unavailable")?;
  let output = SystemProcessRunner
    .run(
      &ProcessRequest::new(program.to_string_lossy())
        .arg("--no-colors")
        .timeout(Duration::from_secs(5))
        .output_limit(16 * 1024 * 1024),
    )
    .map_err(|error| error.to_string())?;
  if output.status != Some(0) {
    return Err("pw-dump could not read the PipeWire graph".into());
  }
  sources(&output.stdout).map_err(|error| error.to_string())
}

const NO_SAMPLES: u16 = u16::MAX;
const UPDATE_INTERVAL: Duration = Duration::from_millis(100);

pub(crate) struct Capture {
  pub stopping: bool,
  job: Option<JobHandle<()>>,
  level: Arc<AtomicU16>,
}

impl Capture {
  pub fn start(jobs: &JobManager, recorder: PathBuf, player: PathBuf, serial: u64) -> Self {
    let level = Arc::new(AtomicU16::new(NO_SAMPLES));
    let shared_level = Arc::clone(&level);
    let job = jobs.spawn(move |cancel| {
      capture(&recorder, &player, serial, &shared_level, || {
        cancel.is_cancelled()
      })
      .map_err(|error| error.to_string())
    });
    Self {
      stopping: false,
      job: Some(job),
      level,
    }
  }

  pub fn stop(&mut self) {
    self.stopping = true;
    if let Some(job) = &self.job {
      job.cancel();
    }
  }

  pub fn poll(&mut self) -> Option<Result<(), String>> {
    let JobState::Finished(result) = self.job.as_ref()?.try_state() else {
      return None;
    };
    self.job = None;
    Some(result)
  }

  pub fn peak(&self) -> Option<u16> {
    let peak = self.level.load(Ordering::Relaxed);
    (peak != NO_SAMPLES).then_some(peak)
  }
}

impl Drop for Capture {
  fn drop(&mut self) {
    if let Some(job) = self.job.take() {
      job.cancel_and_wait();
    }
  }
}

struct AudioProcess(Child);

impl Drop for AudioProcess {
  fn drop(&mut self) {
    let _ = self.0.kill();
    let _ = self.0.wait();
  }
}

const PCM_ARGS: [&str; 9] = [
  "--raw",
  "--rate",
  "48000",
  "--channels",
  "1",
  "--format",
  "s16",
  "--latency",
  "40ms",
];

fn capture(
  recorder: &Path,
  player: &Path,
  serial: u64,
  level: &AtomicU16,
  cancelled: impl Fn() -> bool,
) -> io::Result<()> {
  if cancelled() {
    return Ok(());
  }
  let (mut reader, writer) = UnixStream::pair()?;
  reader.set_nonblocking(true)?;
  let (playback_input, mut playback) = UnixStream::pair()?;
  playback.set_nonblocking(true)?;
  let mut player = AudioProcess(
    command(player)
      .args(PCM_ARGS)
      .args([
        "--properties",
        r#"{"media.name":"ARGVUS Microphone Test Playback"}"#,
        "-",
      ])
      .stdin(Stdio::from(OwnedFd::from(playback_input)))
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()?,
  );
  let mut recorder = AudioProcess(command(recorder)
    .args(PCM_ARGS)
    .arg("--target")
    .arg(serial.to_string())
    .args(["--properties", r#"{"node.dont-fallback":true,"node.dont-reconnect":true,"node.dont-move":true,"media.name":"ARGVUS Microphone Test"}"#, "-"])
    .stdin(Stdio::null())
    .stdout(Stdio::from(OwnedFd::from(writer)))
    .stderr(Stdio::null())
    .spawn()?);
  let mut buffer = [0; 8192];
  let mut pending = 0..0;
  let mut peak = Peak::default();
  let mut last_samples = Instant::now();
  let mut last_publish = last_samples;
  while !cancelled() {
    if let Some(status) = recorder.0.try_wait()? {
      return Err(io::Error::other(format!("pw-record exited: {status}")));
    }
    if let Some(status) = player.0.try_wait()? {
      return Err(io::Error::other(format!("pw-play exited: {status}")));
    }
    // Drain the current buffer before reading again to preserve sample order and
    // bound queued audio even if playback is slower than capture.
    if pending.is_empty() {
      match reader.read(&mut buffer) {
        Ok(0) => return Err(io::Error::other("pw-record closed the audio stream")),
        Ok(count) => {
          pending = 0..count;
          if peak.add(&buffer[..count]) {
            last_samples = Instant::now();
          }
        }
        Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
          thread::sleep(Duration::from_millis(5));
        }
        Err(error) => return Err(error),
      }
    } else {
      match playback.write(&buffer[pending.clone()]) {
        Ok(0) => return Err(io::Error::other("pw-play closed the audio stream")),
        Ok(count) => pending.start += count,
        Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
          thread::sleep(Duration::from_millis(5));
        }
        Err(error) => return Err(error),
      }
    }

    if last_samples.elapsed() >= Duration::from_secs(5) {
      return Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "microphone monitoring stopped transferring samples",
      ));
    }
    if last_publish.elapsed() >= UPDATE_INTERVAL {
      if let Some(value) = peak.value.take() {
        level.store(value, Ordering::Relaxed);
      }
      last_publish = Instant::now();
    }
  }
  Ok(())
}

#[derive(Default)]
struct Peak {
  first_byte: Option<u8>,
  value: Option<u16>,
}

impl Peak {
  fn add(&mut self, bytes: &[u8]) -> bool {
    let mut samples = false;
    for byte in bytes {
      if let Some(first) = self.first_byte.take() {
        let amplitude = i16::from_le_bytes([first, *byte]).unsigned_abs();
        self.value = Some(self.value.unwrap_or_default().max(amplitude));
        samples = true;
      } else {
        self.first_byte = Some(*byte);
      }
    }
    samples
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn peak_handles_fragmented_samples_silence_and_full_scale() {
    let mut peak = Peak::default();
    assert!(!peak.add(&[0]));
    assert!(peak.add(&[0]));
    assert_eq!(peak.value.take(), Some(0));
    assert!(peak.add(&[0, 128, 255, 127]));
    assert_eq!(peak.value, Some(32768));
  }

  #[test]
  fn reads_default_source_and_excludes_output_monitors() {
    let inputs = sources(br#"[
      {"type":"PipeWire:Interface:Metadata","props":{"metadata.name":"default"},"metadata":[{"subject":0,"key":"default.audio.source","value":{"name":"mic"}}]},
      {"type":"PipeWire:Interface:Node","info":{"props":{"media.class":"Audio/Source","node.name":"mic","object.serial":83}}},
      {"type":"PipeWire:Interface:Node","info":{"props":{"media.class":"Audio/Source","node.name":"speaker.monitor","object.serial":84}}}
    ]"#).unwrap();
    assert_eq!(inputs.len(), 1);
    assert_eq!(inputs[0].serial, 83);
    assert!(inputs[0].default);
  }
}
