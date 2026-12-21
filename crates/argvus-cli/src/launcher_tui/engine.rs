use argvus_launcher_core::{
  search::{Action, Entry},
  settings::Settings,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
  io::{self, BufRead, BufReader, Write},
  os::unix::process::CommandExt,
  process::{Command, Stdio},
  sync::mpsc::{self, Receiver, Sender},
  thread,
};

#[derive(Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub(super) enum Event {
  Ready {
    settings: Box<Settings>,
    locale: String,
  },
  Results {
    sequence: u64,
    entries: Vec<Entry>,
  },
  Activate {
    action: Action,
  },
  Submenu,
  Close,
  Error {
    message: String,
    #[serde(default)]
    source: Option<String>,
  },
  #[serde(other)]
  Other,
}

/// The engine ends by itself when its input closes, after saving what is
/// pending. Its own process group keeps it from being hung up with the terminal.
pub(super) struct Engine {
  /// Requests for the engine; `None` closes its input.
  requests: Sender<Option<Value>>,
  writer: Option<thread::JoinHandle<()>>,
  pub events: Receiver<Event>,
}

impl Engine {
  pub fn start() -> io::Result<Self> {
    let mut child = Command::new(std::env::current_exe()?)
      .args(["launcher-engine", "serve"])
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::null())
      .process_group(0)
      .spawn()?;
    let mut input = child
      .stdin
      .take()
      .ok_or_else(|| io::Error::other("missing engine input"))?;
    let output = child
      .stdout
      .take()
      .ok_or_else(|| io::Error::other("missing engine output"))?;
    let (requests, pending) = mpsc::channel::<Option<Value>>();
    let (events, incoming) = mpsc::channel();
    let writer = thread::spawn(move || {
      for request in pending.into_iter().map_while(|request| request) {
        if serde_json::to_writer(&mut input, &request).is_err() || input.write_all(b"\n").is_err() {
          break;
        }
      }
    });
    thread::spawn(move || {
      for line in BufReader::new(output).lines().map_while(Result::ok) {
        if let Ok(event) = serde_json::from_str(&line)
          && events.send(event).is_err()
        {
          break;
        }
      }
    });
    Ok(Self {
      writer: Some(writer),
      requests,
      events: incoming,
    })
  }

  pub fn refresh_clients(&self) -> thread::JoinHandle<()> {
    let requests = self.requests.clone();
    thread::spawn(move || {
      let _ = requests.send(Some(
        json!({"op":"clients","entries":super::clients::entries()}),
      ));
    })
  }

  pub fn send(&self, request: Value) {
    let _ = self.requests.send(Some(request));
  }
}

impl Drop for Engine {
  /// Delivers the requests already made, such as the last category, which would
  /// otherwise be lost when the process ends. It does not wait for the engine.
  fn drop(&mut self) {
    let _ = self.requests.send(None);
    if let Some(writer) = self.writer.take() {
      let _ = writer.join();
    }
  }
}
