use std::collections::HashMap;

use crate::config::Config;
use crate::device::{Device, build_devices};
use crate::i18n;
use crate::process;
use crate::udisks::UdisksClient;

/// Used when `copy_command` is empty in every configuration layer.
const DEFAULT_COPY_COMMAND: &str = "wl-copy";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionKind {
  Mount,
  Unmount,
  Eject,
  PowerOff,
  Lock,
  Unlock,
  Open,
  Copy,
}

pub(crate) enum ActionError {
  Unavailable,
  Failed(String),
}

pub struct Actions<'a> {
  config: &'a Config,
}

impl<'a> Actions<'a> {
  pub fn new(config: &'a Config) -> Self {
    Actions { config }
  }

  async fn mount(&self, d: &Device) -> Result<(), String> {
    if d.encrypted && d.locked {
      return Err(i18n::tr("device.device_is_locked_unlock_it_first").to_string());
    }
    let mut client = UdisksClient::new();
    if !client.connect().await {
      return Err(client.last_error().to_string());
    }
    client.mount(d).await
  }

  async fn unmount(&self, d: &Device) -> Result<(), String> {
    if !d.mounted {
      return Err(i18n::tr("device.device_is_not_mounted").to_string());
    }
    let mut client = UdisksClient::new();
    if !client.connect().await {
      return Err(client.last_error().to_string());
    }
    client.unmount(d).await
  }

  async fn eject(&self, d: &Device) -> Result<(), String> {
    if !d.ejectable {
      return Err(i18n::tr("device.device_is_not_ejectable").to_string());
    }
    let mut client = UdisksClient::new();
    if !client.connect().await {
      return Err(client.last_error().to_string());
    }
    if d.mounted {
      client.unmount(d).await?;
    }
    client.eject(d).await
  }

  async fn power_off(&self, d: &Device) -> Result<(), String> {
    if !d.can_power_off {
      return Err(i18n::tr("device.device_cannot_be_powered_off").to_string());
    }
    let mut client = UdisksClient::new();
    if !client.connect().await {
      return Err(client.last_error().to_string());
    }
    client.power_off(d).await
  }

  async fn lock(&self, d: &Device) -> Result<(), String> {
    if !d.encrypted || d.locked {
      return Err(i18n::tr("device.device_is_not_an_unlocked_encrypted_volume").to_string());
    }
    let mut client = UdisksClient::new();
    if !client.connect().await {
      return Err(client.last_error().to_string());
    }
    // UDisks2 refuses to lock a volume whose cleartext filesystem is in use.
    if d.mounted {
      client.unmount(d).await?;
    }
    client.lock(d).await
  }

  async fn unlock(&self, d: &Device) -> Result<(), String> {
    if !d.encrypted || !d.locked {
      return Err(i18n::tr("device.device_is_not_a_locked_encrypted_volume").to_string());
    }
    // The passphrase goes through an interactive terminal, then udisksctl
    // does the actual unlock.
    let cmd = format!(
      "{} udisksctl unlock --block-device {}",
      self.config.unlock_command,
      process::shell_quote(&d.block)
    );
    if process::fork_exec(&cmd) < 0 {
      return Err(i18n::tr("device.failed_to_launch_unlock_terminal").to_string());
    }
    Ok(())
  }

  async fn open(&self, d: &Device) -> Result<(), String> {
    let target = self.resolve_mount(d).await?;
    let manager = self.config.file_manager_command.trim();
    let command = if is_terminal_file_manager(manager) {
      // TUI file managers need a real terminal. Keep the configured
      // command intact so both `spf`/`yazi` and ARGVUS wrappers such as
      // `argvus --spf`/`argvus --yazi` work with the selected directory.
      format!(
        "argvus tui-terminal --class argvus-file-manager --term kitty -- {}",
        manager
      )
    } else {
      manager.to_string()
    };
    let cmd = format!("{} {}", command, process::shell_quote(&target));
    if process::fork_exec(&cmd) < 0 {
      return Err(i18n::tr("device.failed_to_launch_the_file_manager").to_string());
    }
    Ok(())
  }

  // The copy goes through an external program (`wl-copy` by default) because
  // a Wayland selection belongs to the client that set it: copying in this
  // process would lose the text as soon as the menu exits.
  async fn copy(&self, d: &Device) -> Result<(), String> {
    let target = self.resolve_mount(d).await?;
    let command = match self.config.copy_command.trim() {
      "" => DEFAULT_COPY_COMMAND,
      configured => configured,
    };
    process::run_with_input(command, &target).map_err(|error| {
      format!(
        "{} ({command}): {error}",
        i18n::tr("device.failed_to_copy_the_mount_path")
      )
    })?;
    if self.config.show_notification {
      process::notify(i18n::tr("device.path_copied"), &target, false);
    }
    Ok(())
  }

  // Resolve the mount point, mounting first if needed.
  async fn resolve_mount(&self, d: &Device) -> Result<String, String> {
    if !d.mount_point.is_empty() {
      return Ok(d.mount_point.clone());
    }
    self.mount(d).await?;
    if let Some(fresh) = find_fresh(d, self.config).await
      && !fresh.mount_point.is_empty()
    {
      return Ok(fresh.mount_point);
    }
    Err(i18n::tr("device.device_mounted_but_mount_point_could_not_be").to_string())
  }

  pub async fn perform(&self, kind: ActionKind, d: &Device) -> i32 {
    match self.perform_result(kind, d).await {
      Ok(()) => 0,
      Err(ActionError::Unavailable) => 2,
      Err(ActionError::Failed(error)) => {
        process::notify("argvus-removable-devices", &error, true);
        eprintln!("argvus-removable-devices: {error}");
        1
      }
    }
  }

  pub(crate) async fn perform_result(
    &self,
    kind: ActionKind,
    d: &Device,
  ) -> Result<(), ActionError> {
    let result: Result<(), String> = match kind {
      ActionKind::Mount => {
        if d.mounted {
          return Err(ActionError::Unavailable);
        }
        self.mount(d).await
      }
      ActionKind::Unmount => {
        if !d.mounted {
          return Err(ActionError::Unavailable);
        }
        self.unmount(d).await
      }
      ActionKind::Eject => {
        if !d.ejectable {
          return Err(ActionError::Unavailable);
        }
        self.eject(d).await
      }
      ActionKind::PowerOff => {
        if !d.can_power_off {
          return Err(ActionError::Unavailable);
        }
        self.power_off(d).await
      }
      ActionKind::Lock => {
        if !d.encrypted || d.locked {
          return Err(ActionError::Unavailable);
        }
        self.lock(d).await
      }
      ActionKind::Unlock => {
        if !d.encrypted || !d.locked {
          return Err(ActionError::Unavailable);
        }
        self.unlock(d).await
      }
      ActionKind::Open => self.open(d).await,
      ActionKind::Copy => self.copy(d).await,
    };
    result.map_err(ActionError::Failed)
  }
}

// Re-enumerate UDisks2 after a mount and return the fresh copy.
async fn find_fresh(d: &Device, cfg: &Config) -> Option<Device> {
  let mut client = UdisksClient::new();
  if !client.connect().await {
    return None;
  }
  let raw = client.enumerate().await;
  let mut mt = HashMap::new();
  let mut seq = HashMap::new();
  let mut next = 0u64;
  let devs = build_devices(&raw, cfg, &mut mt, &mut seq, &mut next);
  devs.into_iter().find(|x| x.object_path == d.object_path)
}

fn is_terminal_file_manager(command: &str) -> bool {
  let mut words = command.split_ascii_whitespace();
  matches!(
    (words.next(), words.next()),
    (Some("spf" | "superfile" | "yazi"), _)
      | (
        Some("argvus"),
        Some("--spf" | "--superfile" | "--yazi" | "--yazy")
      )
  )
}

#[cfg(test)]
mod tests {
  use super::is_terminal_file_manager;

  #[test]
  fn identifies_terminal_file_managers() {
    for command in ["spf", "superfile", "yazi", "argvus --spf", "argvus --yazy"] {
      assert!(is_terminal_file_manager(command), "{command}");
    }
  }

  #[test]
  fn leaves_graphical_file_managers_without_terminal() {
    for command in ["nautilus", "thunar", "dolphin", "xdg-open"] {
      assert!(!is_terminal_file_manager(command), "{command}");
    }
  }
}
