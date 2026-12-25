//! Isolated integration with system tools and APIs of the Storage page.
use crate::model::*;
use argvus_control_center_core::{
  capabilities::Capabilities,
  process::{ProcessRequest, ProcessRunner, SystemProcessRunner},
  sanitize::terminal_text,
};
use serde_json::Value;
#[cfg(unix)]
use std::os::unix::fs::FileTypeExt;
use std::{
  collections::{BTreeSet, HashMap},
  fs,
  sync::{Arc, Mutex, PoisonError, mpsc},
  time::{Duration, Instant},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
  #[error("storage backend unavailable")]
  BackendUnavailable,
  #[error("command failed: {0}")]
  Command(String),
  #[error("invalid block device")]
  InvalidDevice,
  #[error("malformed structured output")]
  MalformedOutput,
}

/// Shared, short-lived snapshot cache for Storage and System Doctor.
#[derive(Clone, Default)]
pub struct StorageCache(Arc<Mutex<Option<(Instant, StorageSnapshot)>>>);

impl StorageCache {
  /// Reuses a recent snapshot; explicit refreshes collect a new one unless another
  /// refresh completed after this request started.
  pub fn collect(&self, cap: &Capabilities, force: bool) -> Result<StorageSnapshot, StorageError> {
    self.collect_with(force, || collect(cap, force))
  }

  fn collect_with(
    &self,
    force: bool,
    collect_snapshot: impl FnOnce() -> Result<StorageSnapshot, StorageError>,
  ) -> Result<StorageSnapshot, StorageError> {
    let requested = Instant::now();
    let mut cached = self
      .0
      .lock()
      .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((collected, snapshot)) = cached.as_ref()
      && ((!force && collected.elapsed() < Duration::from_secs(10)) || *collected >= requested)
    {
      return Ok(snapshot.clone());
    }
    let snapshot = match collect_snapshot() {
      Ok(snapshot) => snapshot,
      Err(error) => {
        *cached = None;
        return Err(error);
      }
    };
    *cached = Some((Instant::now(), snapshot.clone()));
    Ok(snapshot)
  }
}

/// Reads the disks. A disk in standby is woken only when `wake_disks` is set,
/// which is the refresh the user asks for; otherwise its health is left out.
pub fn collect(cap: &Capabilities, wake_disks: bool) -> Result<StorageSnapshot, StorageError> {
  let devices = if executable(cap, "lsblk") {
    let output = run(
      "lsblk",
      &[
        "--json",
        "--bytes",
        "--output",
        "NAME,KNAME,PATH,TYPE,SIZE,MODEL,VENDOR,SERIAL,TRAN,ROTA,RM,RO,PKNAME,UUID,FSTYPE,LABEL,MOUNTPOINT",
      ],
    )?;
    parse_lsblk(&output)?
  } else {
    return Err(StorageError::BackendUnavailable);
  };
  let mounts = if executable(cap, "findmnt") {
    let output = run(
      "findmnt",
      &[
        "--json",
        "--bytes",
        "--output",
        "TARGET,SOURCE,FSTYPE,OPTIONS",
      ],
    )?;
    parse_findmnt(&output)?
  } else {
    Vec::new()
  };
  let mut filesystems = filesystems_from_mounts(&mounts);
  let mountpoints = filesystems
    .iter()
    .filter_map(|filesystem| filesystem.mountpoint.clone())
    .collect();
  let usages = filesystem_usages(mountpoints, USAGE_TIMEOUT, filesystem_usage);
  for filesystem in &mut filesystems {
    let usage = filesystem
      .mountpoint
      .as_ref()
      .and_then(|mountpoint| usages.get(mountpoint));
    if let Some((total, used, available)) = usage {
      filesystem.total_bytes = Some(*total);
      filesystem.used_bytes = Some(*used);
      filesystem.available_bytes = Some(*available);
    }
  }
  let mut smart = Vec::new();
  if executable(cap, "smartctl") {
    for device in &devices {
      if device.kind != "disk"
        || device.name.starts_with("zram")
        || device.name.starts_with("loop")
        || device.name.starts_with("ram")
      {
        continue;
      }
      let path = format!("/dev/{}", device.name);
      if let Ok(output) = run("smartctl", &smart_args(&path, wake_disks))
        && let Ok(status) = parse_smart(&path, &output)
      {
        smart.push(status);
      }
    }
  }
  Ok(StorageSnapshot {
    smart_available: cap.has_smartctl,
    smart,
    devices,
    filesystems,
    mounts,
    swap: parse_swaps(&fs::read_to_string("/proc/swaps").unwrap_or_default()),
  })
}

pub fn parse_lsblk(input: &str) -> Result<Vec<StorageDevice>, StorageError> {
  let root: Value = serde_json::from_str(input).map_err(|_| StorageError::MalformedOutput)?;
  let rows = root
    .get("blockdevices")
    .and_then(Value::as_array)
    .ok_or(StorageError::MalformedOutput)?;
  Ok(
    rows
      .iter()
      .filter_map(|row| parse_device(row, None))
      .collect(),
  )
}

fn parse_device(row: &Value, parent: Option<&str>) -> Option<StorageDevice> {
  let name = row.get("name").and_then(Value::as_str).map(terminal_text)?;
  let children = row
    .get("children")
    .and_then(Value::as_array)
    .map(|rows| {
      rows
        .iter()
        .filter_map(|child| parse_device(child, Some(&name)))
        .collect()
    })
    .unwrap_or_default();
  Some(StorageDevice {
    name,
    kind: row
      .get("type")
      .and_then(Value::as_str)
      .unwrap_or("unknown")
      .into(),
    model: text(row, "model"),
    vendor: text(row, "vendor"),
    serial: text(row, "serial"),
    size_bytes: row.get("size").and_then(Value::as_u64),
    transport: text(row, "tran"),
    rotational: boolish(row, "rota"),
    removable: boolish(row, "rm"),
    readonly: boolish(row, "ro"),
    driver: None,
    parent: parent.map(str::to_owned),
    uuid: text(row, "uuid"),
    fstype: text(row, "fstype"),
    label: text(row, "label"),
    mountpoint: text(row, "mountpoint"),
    children,
  })
}

fn text(row: &Value, key: &str) -> Option<String> {
  row
    .get(key)
    .and_then(Value::as_str)
    .filter(|v| !v.is_empty())
    .map(terminal_text)
}
fn boolish(row: &Value, key: &str) -> Option<bool> {
  row
    .get(key)
    .and_then(|v| v.as_bool().or_else(|| v.as_u64().map(|n| n != 0)))
}

pub fn parse_findmnt(input: &str) -> Result<Vec<Mount>, StorageError> {
  let root: Value = serde_json::from_str(input).map_err(|_| StorageError::MalformedOutput)?;
  let rows = root
    .get("filesystems")
    .and_then(Value::as_array)
    .ok_or(StorageError::MalformedOutput)?;
  let mut pending: Vec<&Value> = rows.iter().rev().collect();
  let mut flattened = Vec::new();
  while let Some(row) = pending.pop() {
    flattened.push(row);
    if let Some(children) = row.get("children").and_then(Value::as_array) {
      pending.extend(children.iter().rev());
    }
  }
  Ok(
    flattened
      .iter()
      .filter_map(|row| {
        Some(Mount {
          target: terminal_text(row.get("target")?.as_str()?),
          source: terminal_text(row.get("source")?.as_str().unwrap_or("")),
          fstype: terminal_text(row.get("fstype")?.as_str().unwrap_or("")),
          options: row
            .get("options")
            .and_then(Value::as_str)
            .unwrap_or("")
            .split(',')
            .map(terminal_text)
            .collect(),
          readonly: row
            .get("options")
            .and_then(Value::as_str)
            .is_some_and(|value| value.split(',').any(|option| option == "ro")),
        })
      })
      .collect(),
  )
}

fn filesystems_from_mounts(mounts: &[Mount]) -> Vec<Filesystem> {
  mounts
    .iter()
    .filter(|m| {
      !matches!(
        m.fstype.as_str(),
        "proc" | "sysfs" | "devtmpfs" | "devpts" | "cgroup2" | "tmpfs" | "efivarfs"
      )
    })
    .map(|m| Filesystem {
      source: m.source.clone(),
      fstype: m.fstype.clone(),
      mountpoint: Some(m.target.clone()),
      readonly: m.readonly,
      ..Default::default()
    })
    .collect()
}

/// Time given to the file systems to answer.
const USAGE_TIMEOUT: Duration = Duration::from_secs(5);

/// Total, used and available bytes, as `df` shows them.
type Usage = (u64, u64, u64);

fn filesystem_usage(path: &str) -> Option<Usage> {
  let stat = rustix::fs::statvfs(path).ok()?;
  let bytes = |blocks: u64| blocks.saturating_mul(stat.f_frsize);
  Some((
    bytes(stat.f_blocks),
    bytes(stat.f_blocks.saturating_sub(stat.f_bfree)),
    bytes(stat.f_bavail),
  ))
}

/// Mountpoints whose last query has not answered yet.
static WAITING: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Queries every mountpoint at the same time. The file system of a server that
/// does not answer blocks its query, so each one has its own thread, and no new
/// one starts for a mountpoint that is still waiting.
fn filesystem_usages(
  mountpoints: Vec<String>,
  timeout: Duration,
  query: fn(&str) -> Option<Usage>,
) -> HashMap<String, Usage> {
  let waiting = || WAITING.lock().unwrap_or_else(PoisonError::into_inner);
  let (sender, receiver) = mpsc::channel();
  for mountpoint in mountpoints {
    if !waiting().insert(mountpoint.clone()) {
      continue;
    }
    let sender = sender.clone();
    std::thread::spawn(move || {
      let usage = query(&mountpoint);
      waiting().remove(&mountpoint);
      let _ = sender.send((mountpoint, usage));
    });
  }
  drop(sender);
  let deadline = Instant::now() + timeout;
  let mut usages = HashMap::new();
  // Ends when all the threads have answered or the time is over.
  while let Ok((mountpoint, usage)) =
    receiver.recv_timeout(deadline.saturating_duration_since(Instant::now()))
  {
    usages.extend(usage.map(|usage| (mountpoint, usage)));
  }
  usages
}

pub fn parse_swaps(input: &str) -> Vec<SwapDevice> {
  input
    .lines()
    .skip(1)
    .filter_map(|line| {
      let p = line.split_whitespace().collect::<Vec<_>>();
      if p.len() < 5 {
        return None;
      }
      Some(SwapDevice {
        source: terminal_text(p[0]),
        kind: if p[0].contains("zram") {
          "zram".into()
        } else if p[0].starts_with('/') && p[0].contains("swap") {
          "file".into()
        } else {
          "partition".into()
        },
        total_bytes: p[2].parse::<u64>().ok()? * 1024,
        used_bytes: p[3].parse::<u64>().ok()? * 1024,
      })
    })
    .collect()
}

pub fn parse_smart(device: &str, input: &str) -> Result<SmartStatus, StorageError> {
  if !is_block_device(device) {
    return Err(StorageError::InvalidDevice);
  }
  let root: Value = serde_json::from_str(input).map_err(|_| StorageError::MalformedOutput)?;
  let health = root
    .get("smart_status")
    .and_then(|v| v.get("passed"))
    .and_then(Value::as_bool)
    .map(|ok| {
      if ok {
        SmartHealth::Passed
      } else {
        SmartHealth::Failed
      }
    })
    .unwrap_or(SmartHealth::Unknown);
  let temperature_c = root
    .get("temperature")
    .and_then(|v| v.get("current"))
    .and_then(Value::as_i64)
    .or_else(|| {
      root
        .get("nvme_smart_health_information_log")
        .and_then(|v| v.get("temperature"))
        .and_then(Value::as_i64)
    });
  let power_on_hours = root
    .get("power_on_time")
    .and_then(|v| v.get("hours"))
    .and_then(Value::as_u64);
  let power_cycles = root.get("power_cycle_count").and_then(Value::as_u64);
  let percentage_used = root
    .get("nvme_smart_health_information_log")
    .and_then(|v| v.get("percentage_used"))
    .and_then(Value::as_u64)
    .and_then(|v| u8::try_from(v).ok());
  let critical_warning = root
    .get("nvme_smart_health_information_log")
    .and_then(|v| v.get("critical_warning"))
    .and_then(Value::as_u64);
  Ok(SmartStatus {
    device: device.into(),
    health,
    temperature_c,
    power_on_hours,
    power_cycles,
    percentage_used,
    critical_warning,
    details: Vec::new(),
  })
}

fn is_block_device(path: &str) -> bool {
  if !path.starts_with("/dev/") || path.contains("..") {
    return false;
  }
  #[cfg(unix)]
  {
    fs::metadata(path).is_ok_and(|m| m.file_type().is_block_device())
  }
  #[cfg(not(unix))]
  {
    false
  }
}
fn smart_args(path: &str, wake_disks: bool) -> Vec<&str> {
  let mut args = vec!["--json", "--health", "--attributes"];
  if !wake_disks {
    args.push("--nocheck=standby");
  }
  args.push(path);
  args
}

fn executable(cap: &Capabilities, name: &str) -> bool {
  matches!(name, "lsblk" if cap.has_lsblk)
    || matches!(name, "findmnt" if cap.has_findmnt)
    || matches!(name, "smartctl" if cap.has_smartctl)
}
fn run(program: &str, args: &[&str]) -> Result<String, StorageError> {
  let request = args
    .iter()
    .fold(ProcessRequest::new(program), |request, arg| {
      request.arg(*arg)
    })
    .timeout(Duration::from_secs(5))
    .output_limit(1024 * 1024);
  let out = SystemProcessRunner
    .run(&request)
    .map_err(|e| StorageError::Command(e.to_string()))?;
  if out.timed_out || !usable_status(program, out.status) {
    return Err(StorageError::Command(terminal_text(
      &String::from_utf8_lossy(&out.stderr),
    )));
  }
  Ok(terminal_text(&String::from_utf8_lossy(&out.stdout)))
}

fn usable_status(program: &str, status: Option<i32>) -> bool {
  match status {
    Some(0) => true,
    // smartctl uses higher bits to report health findings in its JSON output.
    Some(code) if program == "smartctl" => code & 0b111 == 0,
    _ => false,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_stuck_file_system_does_not_hide_the_others() {
    fn query(path: &str) -> Option<Usage> {
      if path == "/test/stuck" {
        std::thread::sleep(Duration::from_secs(20));
      }
      (path != "/test/gone").then_some((3, 2, 1))
    }
    let mountpoints = || {
      ["/test/stuck", "/test/fast", "/test/gone"]
        .map(String::from)
        .to_vec()
    };
    let started = Instant::now();
    let usages = filesystem_usages(mountpoints(), Duration::from_millis(500), query);
    assert_eq!(usages.len(), 1);
    assert_eq!(usages["/test/fast"], (3, 2, 1));
    // The stuck one is not asked again, so there is nothing to wait for.
    let usages = filesystem_usages(mountpoints(), Duration::from_secs(10), query);
    assert_eq!(usages.len(), 1);
    assert!(started.elapsed() < Duration::from_secs(5));
  }

  #[test]
  fn usage_of_a_real_directory_is_consistent() {
    let (total, used, available) = filesystem_usage("/").unwrap();
    assert!(total > 0 && used <= total && available <= total);
    assert_eq!(filesystem_usage("/nonexistent/argvus"), None);
  }
  #[test]
  fn shared_cache_reuses_snapshot_and_forced_refresh_replaces_it() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let cache = StorageCache::default();
    let calls = AtomicUsize::new(0);
    let collect = || {
      calls.fetch_add(1, Ordering::SeqCst);
      Ok(StorageSnapshot::default())
    };
    cache.collect_with(false, collect).unwrap();
    cache.clone().collect_with(false, collect).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    cache.collect_with(true, collect).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert!(
      cache
        .collect_with(true, || Err(StorageError::BackendUnavailable))
        .is_err()
    );
    cache.collect_with(false, collect).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 3);
  }

  #[test]
  fn only_a_requested_refresh_wakes_a_sleeping_disk() {
    let standby = "--nocheck=standby";
    assert!(smart_args("/dev/sda", false).contains(&standby));
    assert!(!smart_args("/dev/sda", true).contains(&standby));
  }

  #[test]
  fn smart_health_exit_bits_preserve_evidence() {
    assert!(usable_status("smartctl", Some(8)));
    assert!(!usable_status("smartctl", Some(2)));
    assert!(!usable_status("lsblk", Some(8)));
    assert!(!usable_status("smartctl", None));
  }
  #[test]
  fn parses_nested_devices_and_filters_no_fields() {
    let x = r#"{"blockdevices":[{"name":"nvme0n1","type":"disk","size":1000,"children":[{"name":"nvme0n1p1","type":"part","size":100}]}]}"#;
    let d = parse_lsblk(x).unwrap();
    assert_eq!(d[0].children[0].parent.as_deref(), Some("nvme0n1"));
  }
  #[test]
  fn parses_mounts_and_swap() {
    let m = r#"{"filesystems":[{"target":"/","source":"/dev/sda1","fstype":"ext4","options":"rw,relatime","ro":false}]}"#;
    assert_eq!(parse_findmnt(m).unwrap()[0].target, "/");
    assert_eq!(
      parse_swaps("Filename Type Size Used Priority\n/dev/zram0 partition 1024 2 -2\n")[0].kind,
      "zram"
    );
  }
  #[test]
  fn usage_thresholds_are_centralized() {
    assert_eq!(usage_level(100, 50), UsageLevel::Ok);
    assert_eq!(usage_level(100, 15), UsageLevel::Warning);
    assert_eq!(usage_level(100, 5), UsageLevel::Critical);
  }
  #[test]
  fn nested_findmnt_includes_home_boot_and_efi() {
    let mounts = parse_findmnt(r#"{"filesystems":[{"target":"/","source":"/dev/root","fstype":"btrfs","options":"rw,relatime","children":[{"target":"/home","source":"/dev/root[/@home]","fstype":"btrfs","options":"rw,relatime"},{"target":"/boot","source":"/dev/sda1","fstype":"ext4","options":"ro,relatime","children":[{"target":"/boot/efi","source":"/dev/sda2","fstype":"vfat","options":"rw,relatime"}]},{"target":"/proc","source":"proc","fstype":"proc","options":"rw"}]}]}"#).unwrap();
    assert_eq!(
      mounts
        .iter()
        .map(|mount| mount.target.as_str())
        .collect::<Vec<_>>(),
      ["/", "/home", "/boot", "/boot/efi", "/proc"]
    );
    assert!(mounts[2].readonly);
    let filesystems = filesystems_from_mounts(&mounts);
    assert_eq!(filesystems.len(), 4);
    assert_eq!(filesystems[3].mountpoint.as_deref(), Some("/boot/efi"));
  }

  #[test]
  #[ignore = "read-only integration check requiring host findmnt"]
  fn real_findmnt_tree_matches_flat_mount_inventory() {
    let query = |flat: bool| {
      let mut command = std::process::Command::new("findmnt");
      command.args([
        "--json",
        "--bytes",
        "--output",
        "TARGET,SOURCE,FSTYPE,OPTIONS",
      ]);
      if flat {
        command.arg("--list");
      }
      let output = command.output().unwrap();
      assert!(output.status.success());
      let mut mounts = parse_findmnt(&String::from_utf8(output.stdout).unwrap()).unwrap();
      mounts.sort_by(|left, right| left.target.cmp(&right.target));
      mounts
    };
    assert_eq!(query(false), query(true));
  }
}
