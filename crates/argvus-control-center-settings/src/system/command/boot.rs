//! Boot operations: validated bootloader keys written atomically with a backup.

use super::streaming::{locate_command, stream_command, stream_command_path};
use super::*;
use argvus_control_center_core::process::{ProcessRequest, ProcessRunner, SystemProcessRunner};
use std::os::unix::fs::OpenOptionsExt as _;

pub(super) fn validate_boot(action: &str, values: &[String]) -> Result<(), String> {
  let token = |value: &str| {
    !value.is_empty()
      && value.len() <= 255
      && value
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-'))
  };
  match action {
    "systemd-default" if values.len() == 1 => token(&values[0])
      .then_some(())
      .ok_or_else(|| "invalid systemd-boot entry".into()),
    "systemd-timeout" | "grub-timeout" if values.len() == 1 => values[0]
      .parse::<u32>()
      .ok()
      .filter(|value| *value <= 60)
      .map(|_| ())
      .ok_or_else(|| "timeout must be between 0 and 60".into()),
    // grub-mkconfig sources /etc/default/grub as a shell script, so characters
    // that the shell expands inside double quotes are refused.
    "grub-cmdline" if values.len() == 1 => (!values[0].is_empty()
      && values[0].len() <= 2048
      && values[0]
        .chars()
        .all(|character| !character.is_control() && !matches!(character, '"' | '\\' | '$' | '`')))
    .then_some(())
    .ok_or_else(|| "invalid GRUB kernel command line".into()),
    "grub-regenerate" | "initramfs-regenerate" if values.is_empty() => Ok(()),
    "plymouth-theme" if values.len() == 1 => token(&values[0])
      .then_some(())
      .ok_or_else(|| "invalid Plymouth theme".into()),
    _ => Err("unsupported boot operation".into()),
  }
}

pub(super) fn run_boot(action: &str, values: &[String]) -> Result<(), String> {
  match action {
    "systemd-default" => {
      let roots = boot_roots().ok_or("systemd-boot ESP was not found")?;
      if !roots.has_entry(&values[0]) {
        return Err("systemd-boot entry was not found".into());
      }
      stream_command(
        "bootctl",
        &[
          &format!("--esp-path={}", roots.esp.display()),
          "set-default",
          &values[0],
        ],
      )
    }
    "systemd-timeout" => {
      let roots = boot_roots().ok_or("systemd-boot ESP was not found")?;
      update_boot_key(&roots.esp.join("loader/loader.conf"), "timeout", &values[0])?;
      println!("ok");
      Ok(())
    }
    "grub-timeout" => {
      update_boot_key(Path::new("/etc/default/grub"), "GRUB_TIMEOUT", &values[0])?;
      println!("ok");
      Ok(())
    }
    "grub-cmdline" => {
      update_boot_key(
        Path::new("/etc/default/grub"),
        "GRUB_CMDLINE_LINUX_DEFAULT",
        &values[0],
      )?;
      println!("ok");
      Ok(())
    }
    "grub-regenerate" => {
      let config = ["/boot/grub/grub.cfg", "/boot/grub2/grub.cfg"]
        .iter()
        .map(Path::new)
        .find(|path| path.is_file())
        .ok_or("GRUB configuration path was not found")?;
      let tool = locate_command(&["grub-mkconfig", "grub2-mkconfig"])
        .ok_or("grub-mkconfig was not found")?;
      let config = config.to_string_lossy().into_owned();
      stream_command_path(&tool, &["-o", &config])
    }
    "initramfs-regenerate" => stream_command("mkinitcpio", &["-P"]),
    "plymouth-theme" => {
      let path = Path::new("/usr/share/plymouth/themes").join(&values[0]);
      if !path.is_dir() || path.is_symlink() {
        return Err("Plymouth theme was not found".into());
      }
      stream_command("plymouth-set-default-theme", &["-R", values[0].as_str()])
    }
    _ => Err("unsupported boot operation".into()),
  }
}

/// The partitions of systemd-boot. `loader.conf` is always on the ESP, while
/// the entries can also be on a separate XBOOTLDR partition.
#[derive(Debug, PartialEq, Eq)]
struct BootRoots {
  esp: PathBuf,
  boot: PathBuf,
}

impl BootRoots {
  fn has_entry(&self, id: &str) -> bool {
    [&self.esp, &self.boot].into_iter().any(|root| {
      let entries = root.join("loader/entries");
      [entries.join(id), entries.join(format!("{id}.conf"))]
        .iter()
        .any(|path| path.is_file() && !path.is_symlink())
    })
  }
}

fn boot_roots() -> Option<BootRoots> {
  let candidates = ["/boot", "/efi", "/boot/efi"].map(PathBuf::from);
  resolve_boot_roots(
    bootctl_path("--print-esp-path"),
    bootctl_path("--print-boot-path"),
    &candidates,
  )
}

/// Uses what `bootctl` reports and falls back to the usual mount points.
fn resolve_boot_roots(
  esp: Option<PathBuf>,
  boot: Option<PathBuf>,
  candidates: &[PathBuf],
) -> Option<BootRoots> {
  let has_config = |root: &PathBuf| root.join("loader/loader.conf").is_file();
  let has_entries = |root: &PathBuf| root.join("loader/entries").is_dir();
  let esp = esp
    .filter(|root| has_config(root) || has_entries(root))
    .or_else(|| candidates.iter().find(|root| has_config(root)).cloned())
    .or_else(|| candidates.iter().find(|root| has_entries(root)).cloned())?;
  let boot = boot.unwrap_or_else(|| esp.clone());
  Some(BootRoots { esp, boot })
}

fn bootctl_path(option: &str) -> Option<PathBuf> {
  let request = ProcessRequest::new("bootctl")
    .arg(option)
    .timeout(std::time::Duration::from_secs(10));
  let output = SystemProcessRunner.run(&request).ok()?;
  let path = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
  (output.status == Some(0) && path.is_absolute()).then_some(path)
}

pub(super) fn update_boot_key(path: &Path, key: &str, value: &str) -> Result<(), String> {
  if path.is_symlink() {
    return Err("refusing to update a symlinked boot configuration".into());
  }
  let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
  let mut found = false;
  let mut updated = String::new();
  for line in contents.lines() {
    let trimmed = line.trim_start();
    if !trimmed.starts_with('#') && trimmed.split_whitespace().next() == Some(key) {
      updated.push_str(key);
      updated.push(' ');
      updated.push_str(value);
      found = true;
    } else if key.starts_with("GRUB_")
      && !trimmed.starts_with('#')
      && trimmed.starts_with(&format!("{key}="))
    {
      updated.push_str(key);
      updated.push_str("=\"");
      updated.push_str(value);
      updated.push('"');
      found = true;
    } else {
      updated.push_str(line);
    }
    updated.push('\n');
  }
  if !found {
    if key.starts_with("GRUB_") {
      updated.push_str(&format!("{key}=\"{value}\"\n"));
    } else {
      updated.push_str(&format!("{key} {value}\n"));
    }
  }
  if updated != contents {
    backup_file(path)?;
    boot_write_atomic(path, &updated)?;
  }
  Ok(())
}

pub(in super::super) fn backup_file(path: &Path) -> Result<PathBuf, String> {
  let stamp = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default()
    .as_secs();
  for suffix in 0..1000 {
    let backup = PathBuf::from(format!("{}.argvus-backup-{stamp}-{suffix}", path.display()));
    match fs::OpenOptions::new()
      .write(true)
      .create_new(true)
      .mode(0o600)
      .open(&backup)
    {
      Ok(mut file) => {
        file
          .write_all(&fs::read(path).map_err(|error| error.to_string())?)
          .map_err(|error| error.to_string())?;
        // The EFI partition has no permissions of its own to keep.
        if let Ok(metadata) = fs::metadata(path) {
          let _ = file.set_permissions(metadata.permissions());
        }
        file.sync_all().map_err(|error| error.to_string())?;
        drop_old_backups(path, &backup);
        return Ok(backup);
      }
      Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
      Err(error) => return Err(error.to_string()),
    }
  }
  Err("could not create a unique boot backup".into())
}

/// How many copies of one file are kept.
const KEPT_BACKUPS: usize = 5;

/// Deletes the oldest copies of `path`, never the one just written. Failing to
/// delete one does not stop the change that asked for the backup.
fn drop_old_backups(path: &Path, newest: &Path) {
  let (Some(directory), Some(name)) = (path.parent(), path.file_name()) else {
    return;
  };
  let prefix = format!("{}.argvus-backup-", name.to_string_lossy());
  let Ok(entries) = fs::read_dir(directory) else {
    return;
  };
  let mut backups: Vec<((u64, u32), PathBuf)> = entries
    .flatten()
    .filter_map(|entry| {
      let name = entry.file_name();
      let (stamp, suffix) = name.to_str()?.strip_prefix(&prefix)?.split_once('-')?;
      Some(((stamp.parse().ok()?, suffix.parse().ok()?), entry.path()))
    })
    .filter(|(_, backup)| backup != newest)
    .collect();
  backups.sort();
  let excess = (backups.len() + 1).saturating_sub(KEPT_BACKUPS);
  for (_, backup) in backups.into_iter().take(excess) {
    let _ = fs::remove_file(backup);
  }
}

pub(in super::super) fn boot_write_atomic(path: &Path, contents: &str) -> Result<(), String> {
  let metadata = fs::metadata(path).map_err(|error| error.to_string())?;
  super::replace_atomic(path, contents, metadata.permissions())
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::fs::PermissionsExt;

  fn directory(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("argvus-boot-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
  }

  #[test]
  fn backups_keep_the_permissions_and_only_the_latest_copies() {
    let root = directory("backup");
    let file = root.join("grub");
    fs::write(&file, "GRUB_TIMEOUT=5\n").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
    for stamp in 1..=8 {
      fs::write(root.join(format!("grub.argvus-backup-{stamp}-0")), "old").unwrap();
    }
    fs::write(root.join("grub.argvus-backup-mine"), "kept").unwrap();

    let backup = backup_file(&file).unwrap();
    assert_eq!(fs::read_to_string(&backup).unwrap(), "GRUB_TIMEOUT=5\n");
    let mode = fs::metadata(&backup).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o640);
    for stamp in 1..=8 {
      let old = root.join(format!("grub.argvus-backup-{stamp}-0"));
      assert_eq!(old.exists(), stamp > 4, "{stamp}");
    }
    assert!(root.join("grub.argvus-backup-mine").exists());
    fs::remove_dir_all(root).unwrap();
  }

  #[test]
  fn the_esp_and_a_separate_boot_partition_are_told_apart() {
    let root = directory("roots");
    let (boot, efi) = (root.join("boot"), root.join("efi"));
    fs::create_dir_all(boot.join("loader/entries")).unwrap();
    fs::write(boot.join("loader/entries/arch.conf"), "title Arch").unwrap();
    fs::create_dir_all(efi.join("loader")).unwrap();
    fs::write(efi.join("loader/loader.conf"), "timeout 3").unwrap();
    let candidates = [boot.clone(), efi.clone()];

    let guessed = resolve_boot_roots(None, None, &candidates).unwrap();
    assert_eq!(guessed.esp, efi, "loader.conf marks the ESP");
    let reported = resolve_boot_roots(Some(efi.clone()), Some(boot.clone()), &candidates).unwrap();
    assert_eq!(reported, BootRoots { esp: efi, boot });
    assert!(reported.has_entry("arch") && reported.has_entry("arch.conf"));
    assert!(!reported.has_entry("other"));
    fs::remove_dir_all(root).unwrap();
  }
}
