//! Interactive system update, shared by the installed CLI and package page.

use argvus_i18n::Lang;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use argvus_control_center_core::process::{ProcessRequest, ProcessRunner, SystemProcessRunner};

fn output(program: &str, args: &[&str]) -> Result<String, String> {
  let request = args.iter().fold(
    ProcessRequest::new(program)
      .env("LC_ALL", "C.UTF-8")
      .timeout(Duration::from_secs(30))
      .output_limit(4 * 1024 * 1024),
    |request, argument| request.arg(*argument),
  );
  let result = SystemProcessRunner
    .run(&request)
    .map_err(|error| format!("{program}: {error}"))?;
  if result.status != Some(0) || result.timed_out {
    return Err(format!(
      "{program}: {}",
      String::from_utf8_lossy(&result.stderr)
    ));
  }
  String::from_utf8(result.stdout).map_err(|error| error.to_string())
}

pub(super) fn check(lang: Lang) -> Result<(), String> {
  let root = output("/usr/bin/pacman-conf", &["RootDir"])?;
  if root.trim() != "/" {
    return Err("the assisted update requires pacman's installation root to be /".into());
  }
  let database = output("/usr/bin/pacman-conf", &["DBPath"])?;
  if Path::new(database.trim())
    .join("db.lck")
    .try_exists()
    .map_err(|e| e.to_string())?
  {
    return Err("pacman's database is locked; inspect the active transaction".into());
  }
  let cache = output("/usr/bin/pacman-conf", &["CacheDir"])?;
  if !output("/usr/bin/pacman-conf", &["CheckSpace"])?
    .lines()
    .any(|line| line.trim() == "CheckSpace")
  {
    println!(
      "Pacman CheckSpace is disabled. The available-space figures do not estimate the transaction's installed size."
    );
  }
  let mut paths = vec!["/", database.trim()];
  paths.extend(
    cache
      .lines()
      .filter(|path| !path.is_empty() && Path::new(path).exists()),
  );
  let configured_mounts = output(
    "/usr/bin/findmnt",
    &["--fstab", "--noheadings", "--output", "TARGET"],
  )
  .unwrap_or_default();
  for mount in [
    "/boot",
    "/efi",
    "/boot/efi",
    "/usr",
    "/var",
    "/var/lib",
    database.trim().trim_end_matches('/'),
  ] {
    if configured_mounts.lines().any(|line| line.trim() == mount) {
      output("/usr/bin/findmnt", &["--mountpoint", mount, "--noheadings"])
        .map_err(|_| format!("Required filesystem is not mounted at {mount}"))?;
    }
    if Path::new(mount).is_dir() {
      paths.push(mount);
    }
  }
  for path in paths {
    let options = output(
      "/usr/bin/findmnt",
      &["-n", "-o", "OPTIONS", "--target", path],
    )?;
    if options.trim().split(',').any(|option| option == "ro") {
      return Err(format!("{path} is read-only"));
    }
    let values = output(
      "/usr/bin/df",
      &["-B1", "--output=avail,itotal,iavail", "--", path],
    )?;
    println!("{path} {values}");
    if let Some(resource) = exhausted_resource(&values) {
      return Err(format!("{path} has no free {resource}"));
    }
  }
  match output(
    "/usr/bin/systemctl",
    &["--failed", "--no-pager", "--no-legend"],
  ) {
    Ok(units) => println!("Failed system units before update:\n{units}"),
    Err(error) => eprintln!("System service check unavailable: {error}"),
  }
  for path in ["/usr", database.trim(), "/boot", "/efi", "/home"] {
    if Path::new(path).exists() {
      let location = output(
        "/usr/bin/findmnt",
        &["-n", "-o", "TARGET,SOURCE", "--target", path],
      )?;
      println!("{path} is on {}", location.trim());
    }
  }
  println!("{}", lang.tr("update.backup"));
  println!(
    "{} /usr/share/argvus/update-recovery.txt",
    lang.tr("update.recovery")
  );
  Ok(())
}

fn exhausted_resource(output: &str) -> Option<&'static str> {
  let mut fields = output.lines().last()?.split_whitespace();
  let available_bytes = fields.next()?.parse::<u64>().ok();
  let total_inodes = fields.next()?.parse::<u64>().ok();
  let available_inodes = fields.next()?.parse::<u64>().ok();
  if available_bytes == Some(0) {
    return Some("bytes");
  }
  // Filesystems such as VFAT report zero total inodes because they do not
  // expose inode accounting. Only use the free count when there is a total.
  if total_inodes.is_some_and(|total| total > 0) && available_inodes == Some(0) {
    return Some("inodes");
  }
  None
}

fn confirm(prompt: &str) -> Result<bool, String> {
  print!("{prompt} [y/N] ");
  io::stdout().flush().map_err(|error| error.to_string())?;
  let mut answer = String::new();
  io::stdin()
    .read_line(&mut answer)
    .map_err(|error| error.to_string())?;
  Ok(answer.trim().eq_ignore_ascii_case("y"))
}

#[cfg(feature = "snapshot")]
fn snapshot_plan(lang: Lang) -> Result<Option<String>, String> {
  use argvus_control_center_core::process::SystemProcessRunner;
  use argvus_control_center_snapshot::{backend::SnapshotBackend, model::Integration};

  let backend = SnapshotBackend::new(SystemProcessRunner);
  let integration = backend.inspect(None).map_err(|error| error.to_string())?;
  match integration {
    Integration::Ready { config, .. } => Ok(Some(config)),
    Integration::ChooseConfig(configs) => {
      for (index, config) in configs.iter().enumerate() {
        println!("{}  {config}", index + 1);
      }
      println!("{}", lang.tr("update.choose_snapshot"));
      let mut answer = String::new();
      io::stdin()
        .read_line(&mut answer)
        .map_err(|error| error.to_string())?;
      answer
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|index| index.checked_sub(1))
        .and_then(|index| configs.get(index))
        .cloned()
        .map(Some)
        .ok_or_else(|| "No valid snapshot configuration selected".into())
    }
    Integration::NonBtrfs(filesystem) => {
      println!("{} ({filesystem})", lang.tr("update.no_snapshot"));
      Ok(None)
    }
    Integration::MissingSnapper | Integration::NoConfig => {
      println!("{}", lang.tr("update.no_snapshot"));
      Ok(None)
    }
  }
}

#[cfg(not(feature = "snapshot"))]
fn snapshot_plan(lang: Lang) -> Result<Option<String>, String> {
  Err(lang.tr("update.no_snapshot"))
}

fn create_snapshot(config: &str, id: &str) -> Result<u32, String> {
  #[cfg(feature = "snapshot")]
  {
    use argvus_control_center_core::process::SystemProcessRunner;
    use argvus_control_center_snapshot::{backend::SnapshotBackend, model::Integration};
    let backend = SnapshotBackend::new(SystemProcessRunner);
    let number = backend
      .change("create", config, &format!("ARGVUS update {id}"))
      .map_err(|error| error.to_string())?
      .ok_or("Snapper did not report a snapshot number")?;
    if let Integration::Ready { snapshots, .. } = backend
      .inspect(Some(config))
      .map_err(|error| error.to_string())?
      && snapshots.iter().any(|snapshot| snapshot.number == number)
    {
      return Ok(number);
    }
    Err("The snapshot could not be verified".into())
  }
  #[cfg(not(feature = "snapshot"))]
  {
    let _ = (config, id);
    Err("Snapshot support is unavailable".into())
  }
}

fn record(id: &str) -> Result<(PathBuf, fs::File), String> {
  let directory = Path::new("/var/log/argvus-update");
  fs::create_dir_all(directory).map_err(|error| error.to_string())?;
  let path = directory.join(format!("{id}.log"));
  let file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .mode(0o644)
    .open(&path)
    .map_err(|error| error.to_string())?;
  Ok((path, file))
}

pub(super) fn apply(lang: Lang) -> Result<(), String> {
  check(lang)?;
  let config = snapshot_plan(lang)?;
  let prompt = match &config {
    Some(config) => format!("{config} — {}", lang.tr("update.confirm_snapshot")),
    None => lang.tr("update.confirm_without"),
  };
  if !confirm(&prompt)? {
    return Err(lang.tr("update.cancelled"));
  }
  check(lang)?;
  let id = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_err(|error| error.to_string())?
    .as_nanos()
    .to_string();
  let (path, mut file) = record(&id)?;
  println!("{} {}", lang.tr("update.record"), path.display());
  let mut note = |message: &str| -> Result<(), String> {
    writeln!(file, "{message}")
      .and_then(|_| file.sync_all())
      .map_err(|error| error.to_string())
  };
  note("Recovery guide: /usr/share/argvus/update-recovery.txt")?;
  note("Preparing snapshot")?;
  if let Some(config) = config {
    let number = create_snapshot(&config, &id)?;
    let message = format!("Root snapshot: {config} #{number}");
    note(&message)?;
    println!("{message}");
  } else {
    note("No compatible root snapshot")?;
  }
  let before = output("/usr/bin/pacman", &["-Q"])?;
  note("Pacman started; if no result follows, inspect pacman.log before retrying.")?;
  let status = Command::new("/usr/bin/pacman")
    .arg("-Syu")
    .status()
    .map_err(|error| error.to_string())?;
  let recorded = note(&format!("Pacman result: {status}"));
  if !status.success() {
    return Err(format!(
      "Pacman failed. Inspect {} and the pacman log.",
      path.display()
    ));
  }
  // The update is done: from here on a problem is a warning, not a failure.
  let outcome = review_update(
    &before,
    output("/usr/bin/pacman", &["-Dk"]),
    output("/usr/bin/pacman", &["-Q"]),
  );
  let mut warnings: Vec<String> = recorded.err().into_iter().collect();
  warnings.extend(note(outcome.summary).err());
  for warning in &outcome.warnings {
    warnings.extend(note(&format!("Warning: {warning}")).err());
  }
  warnings.extend(outcome.warnings);
  if outcome.unchanged {
    println!("{}", lang.tr("update.no_changes"));
  }
  if !warnings.is_empty() {
    println!("{}", warnings.join("\n"));
    println!("{} {}", lang.tr("update.check_warning"), path.display());
  }
  Ok(())
}

struct UpdateReview {
  summary: &'static str,
  unchanged: bool,
  warnings: Vec<String>,
}

/// Reads the checks made after a successful `pacman -Syu`.
fn review_update(
  before: &str,
  database: Result<String, String>,
  after: Result<String, String>,
) -> UpdateReview {
  let mut warnings: Vec<String> = database.err().into_iter().collect();
  let (summary, unchanged) = match after {
    Ok(after) if after == before => ("No installed package changes observed", true),
    Ok(_) => ("Packages changed", false),
    Err(error) => {
      warnings.push(error);
      ("Installed packages could not be listed", false)
    }
  };
  UpdateReview {
    summary,
    unchanged,
    warnings,
  }
}

#[cfg(test)]
mod review_tests {
  use super::review_update;

  #[test]
  fn a_failed_database_check_is_a_warning_of_a_finished_update() {
    let review = review_update("a 1", Err("missing dependency".into()), Ok("a 2".into()));
    assert_eq!(review.summary, "Packages changed");
    assert_eq!(review.warnings, ["missing dependency"]);
    let review = review_update("a 1", Ok(String::new()), Ok("a 1".into()));
    assert!(review.unchanged && review.warnings.is_empty());
  }
}

#[cfg(test)]
mod disk_space_tests {
  use super::exhausted_resource;

  #[test]
  fn zero_free_inodes_requires_a_positive_inode_total() {
    let header = "Avail Inodes IFree";
    for (values, expected) in [
      ("157556736 0 0", None),
      ("157556736 - -", None),
      ("157556736 4096 0", Some("inodes")),
      ("157556736 4096 1", None),
      ("0 0 0", Some("bytes")),
    ] {
      assert_eq!(
        exhausted_resource(&format!("{header}\n{values}\n")),
        expected
      );
    }
  }
}
