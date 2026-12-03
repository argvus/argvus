use argvus_launcher_core::{
  search::{Action, Entry},
  settings::Settings,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
  io::{self, BufRead, BufReader, Write},
  process::{Child, Command, Stdio},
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

pub(super) struct Engine {
  child: Child,
  requests: Sender<Value>,
  pub events: Receiver<Event>,
}

impl Engine {
  pub fn start() -> io::Result<Self> {
    let mut child = Command::new(std::env::current_exe()?)
      .args(["launcher-engine", "serve"])
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::null())
      .spawn()?;
    let mut input = child
      .stdin
      .take()
      .ok_or_else(|| io::Error::other("missing engine input"))?;
    let output = child
      .stdout
      .take()
      .ok_or_else(|| io::Error::other("missing engine output"))?;
    let (requests, pending) = mpsc::channel();
    let (events, incoming) = mpsc::channel();
    thread::spawn(move || {
      for request in pending {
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
      child,
      requests,
      events: incoming,
    })
  }

  pub fn refresh_clients(&self) -> thread::JoinHandle<()> {
    let requests = self.requests.clone();
    thread::spawn(move || {
      let _ = requests.send(json!({"op":"clients","entries":super::clients::entries()}));
    })
  }

  pub fn send(&self, request: Value) {
    let _ = self.requests.send(request);
  }
}

impl Drop for Engine {
  fn drop(&mut self) {
    let _ = self.child.kill();
    let _ = self.child.wait();
  }
}
