use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;
use zbus::MessageStream;

use futures_lite::stream::StreamExt;

use crate::config::Config;
use crate::device::{Device, build_devices};
use crate::udisks::{UdisksClient, is_relevant_signal, signal_match_rule};

const DEBOUNCE_MS: u64 = 150;

pub struct Monitor<'a> {
  config: &'a Config,
  client: UdisksClient,
  mount_time: HashMap<String, i64>,
  insertion_seq: HashMap<String, u64>,
  next_insertion: u64,
  picker: bool,
  known_devices: Option<HashMap<String, String>>,
  /// Asks for a new enumeration without waiting for a UDisks2 signal.
  refresh_request: Arc<Notify>,
}

impl<'a> Monitor<'a> {
  pub fn new(config: &'a Config) -> Self {
    Monitor {
      config,
      client: UdisksClient::new(),
      mount_time: HashMap::new(),
      insertion_seq: HashMap::new(),
      next_insertion: 0,
      picker: false,
      known_devices: None,
      refresh_request: Arc::default(),
    }
  }

  pub fn for_picker(config: &'a Config, refresh_request: Arc<Notify>) -> Self {
    Self {
      picker: true,
      refresh_request,
      ..Self::new(config)
    }
  }

  // Connect, subscribe and loop until SIGINT/SIGTERM, emitting on every
  // debounced change.
  pub async fn run<F>(&mut self, mut emit: F) -> Result<(), String>
  where
    F: FnMut(&[Device]),
  {
    if !self.client.connect().await {
      return Err(format!(
        "{}: {}",
        crate::i18n::tr("device.cannot_connect_to_system_bus"),
        self.client.last_error()
      ));
    }
    let connection = self
      .client
      .connection()
      .ok_or_else(|| "system bus connection lost".to_string())?;
    let rule = signal_match_rule().map_err(|e| e.to_string())?;
    let mut stream = MessageStream::for_match_rule(rule, &connection, Some(32))
      .await
      .map_err(|e| e.to_string())?;

    use tokio::signal::unix::{SignalKind, signal};
    let mut sigint = signal(SignalKind::interrupt()).map_err(|e| e.to_string())?;
    let mut sigterm = signal(SignalKind::terminate()).map_err(|e| e.to_string())?;

    let refresh_request = Arc::clone(&self.refresh_request);
    self.refresh(&mut emit).await;
    let mut pending = false;
    loop {
      if pending {
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(DEBOUNCE_MS)) => {
                self.refresh(&mut emit).await;
                pending = false;
            }
            _ = sigint.recv() => return Ok(()),
            _ = sigterm.recv() => return Ok(()),
            msg = stream.next() => {
                if msg.is_none() {
                    return Ok(());
                }
            }
        }
      } else {
        tokio::select! {
            _ = sigint.recv() => return Ok(()),
            _ = sigterm.recv() => return Ok(()),
            _ = refresh_request.notified() => pending = true,
            msg = stream.next() => {
                match msg {
                    Some(Ok(m)) if is_relevant_signal(&m) => pending = true,
                    Some(Ok(_)) => {}
                    Some(Err(_)) => {}
                    None => return Ok(()),
                }
            }
        }
      }
    }
  }

  async fn refresh<F>(&mut self, emit: &mut F)
  where
    F: FnMut(&[Device]),
  {
    let raw = self.client.enumerate().await;
    let devices = build_devices(
      &raw,
      self.config,
      &mut self.mount_time,
      &mut self.insertion_seq,
      &mut self.next_insertion,
    );
    let current = devices
      .iter()
      .map(|device| {
        let name = if device.name.is_empty() {
          device.block.clone()
        } else {
          device.name.clone()
        };
        (device.object_path.clone(), name)
      })
      .collect::<HashMap<_, _>>();

    if self.picker {
      self
        .insertion_seq
        .retain(|path, _| current.contains_key(path));
      self.mount_time.retain(|path, _| current.contains_key(path));
    }
    if !self.picker
      && self.config.show_notification
      && let Some(previous) = &self.known_devices
    {
      for name in current
        .iter()
        .filter(|(path, _)| !previous.contains_key(*path))
        .map(|(_, name)| name)
      {
        crate::process::notify(crate::i18n::tr("device.device_connected"), name, false);
      }
      for name in previous
        .iter()
        .filter(|(path, _)| !current.contains_key(*path))
        .map(|(_, name)| name)
      {
        crate::process::notify(crate::i18n::tr("device.device_disconnected"), name, false);
      }
    }
    self.known_devices = Some(current);
    emit(&devices);
  }
}
