//! Bounded, atomically replaced history in the user's XDG data directory.
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::{
  fs, io,
  path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize)]
pub struct Record {
  #[serde(default)]
  pub context: Option<Context>,
  pub expression: String,
  pub result: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Context {
  pub preferences: crate::preferences::Preferences,
  #[serde(default)]
  pub fields: [String; 3],
}

pub fn path() -> io::Result<PathBuf> {
  let data = std::env::var_os("XDG_DATA_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
    .ok_or_else(|| io::Error::other("user data directory unavailable"))?;
  Ok(data.join("argvus/calculator/history.json"))
}
pub fn load(path: &Path) -> io::Result<Vec<Record>> {
  let data = match fs::read(path) {
    Ok(data) => data,
    Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
    Err(error) => return Err(error),
  };
  let mut records: Vec<Record> = serde_json::from_slice(&data)?;
  records.retain(|record| record.expression.len() <= 4096 && record.result.len() <= 64);
  if records.len() > 100 {
    records.drain(..records.len() - 100);
  }
  Ok(records)
}
#[cfg(test)]
fn save(path: &Path, records: &[Record]) -> io::Result<()> {
  save_json(path, &records)
}

pub(crate) fn append(path: &Path, record: Record) -> io::Result<Vec<Record>> {
  let _lock = lock(path)?;
  let mut records = load(path)?;
  records.push(record);
  if records.len() > 100 {
    records.remove(0);
  }
  save_json(path, &records)?;
  Ok(records)
}

pub(crate) fn clear(path: &Path) -> io::Result<()> {
  let _lock = lock(path)?;
  save_json(path, &Vec::<Record>::new())
}

pub(crate) fn lock(path: &Path) -> io::Result<fs::File> {
  let directory = path
    .parent()
    .ok_or_else(|| io::Error::other("invalid calculator path"))?;
  fs::create_dir_all(directory)?;
  let lock = fs::OpenOptions::new()
    .write(true)
    .create(true)
    .truncate(false)
    .mode(0o600)
    .open(path.with_extension("lock"))?;
  lock.lock()?;
  Ok(lock)
}

pub(crate) fn save_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
  let directory = path
    .parent()
    .ok_or_else(|| io::Error::other("invalid calculator path"))?;
  fs::create_dir_all(directory)?;
  let mut file = tempfile::NamedTempFile::new_in(directory)?;
  file.write_all(&serde_json::to_vec(value)?)?;
  file.as_file().sync_all()?;
  file.persist(path).map_err(|error| error.error)?;
  Ok(())
}
#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::fs::PermissionsExt;
  #[test]
  fn simultaneous_appends_preserve_both_calculations() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("history.json");
    std::thread::scope(|scope| {
      for result in ["4", "5"] {
        let path = &path;
        scope.spawn(move || {
          append(
            path,
            Record {
              context: None,
              expression: result.into(),
              result: result.into(),
            },
          )
          .unwrap()
        });
      }
    });
    let mut results: Vec<_> = load(&path)
      .unwrap()
      .into_iter()
      .map(|record| record.result)
      .collect();
    results.sort();
    assert_eq!(results, ["4", "5"]);
  }

  #[test]
  fn persists_and_clears_history() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("calculator/history.json");
    assert!(load(&path).unwrap().is_empty());
    save(
      &path,
      &[Record {
        context: None,
        expression: "2+2".into(),
        result: "4".into(),
      }],
    )
    .unwrap();
    assert_eq!(load(&path).unwrap()[0].result, "4");
    assert_eq!(
      fs::metadata(&path).unwrap().permissions().mode() & 0o777,
      0o600
    );
    save(&path, &[]).unwrap();
    assert!(load(&path).unwrap().is_empty());
  }
  #[test]
  fn legacy_and_contextual_records_remain_readable() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("history.json");
    fs::write(&path, r#"[{"expression":"2+2","result":"4"}]"#).unwrap();
    let mut records = load(&path).unwrap();
    assert!(records[0].context.is_none());
    let preferences = crate::preferences::Preferences {
      profile: crate::preferences::Profile::Programming,
      ..Default::default()
    };
    records.push(Record {
      expression: "0xFF".into(),
      result: "255".into(),
      context: Some(Context {
        preferences,
        fields: std::array::from_fn(|_| String::new()),
      }),
    });
    save(&path, &records).unwrap();
    assert_eq!(
      load(&path).unwrap()[1]
        .context
        .as_ref()
        .unwrap()
        .preferences
        .profile,
      crate::preferences::Profile::Programming
    );
  }
  #[test]
  fn malformed_history_is_reported_without_overwriting_it() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("history.json");
    fs::write(&path, "invalid").unwrap();
    assert!(load(&path).is_err());
    assert_eq!(fs::read_to_string(path).unwrap(), "invalid");
  }
}
