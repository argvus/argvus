//! Publish a complete calendar database before any consumer starts using it.

use std::fs::{self, File};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OpenFlags};

use super::Database;
use crate::error::{ArgvusError, Result};

pub(crate) fn prepare_database(
  destination: &Path,
  legacy: &Path,
  now: DateTime<Utc>,
) -> Result<()> {
  if destination.try_exists()? {
    return Ok(());
  }
  let directory = destination.parent().ok_or_else(|| {
    ArgvusError::Configuration("Calendar database must have a parent directory".into())
  })?;
  fs::DirBuilder::new()
    .recursive(true)
    .mode(0o700)
    .create(directory)?;
  let staged = tempfile::Builder::new()
    .prefix(".calendar-events-")
    .tempfile_in(directory)?;
  if legacy.try_exists()? {
    // SQLite reads committed pages from the journal as well as the main file.
    let source = Connection::open_with_flags(legacy, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let snapshot = staged.path().to_str().ok_or_else(|| {
      ArgvusError::Configuration("Calendar database path must be valid UTF-8".into())
    })?;
    source.execute("VACUUM INTO ?1", [snapshot])?;
  }
  Database::open(staged.path())?.purge_expired_local_single_events(now)?;
  staged.as_file().sync_all()?;
  match staged.persist_noclobber(destination) {
    Ok(_) => File::open(directory)?.sync_all()?,
    Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => {}
    Err(error) => return Err(error.error.into()),
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use chrono::Duration;

  use super::*;
  use crate::calendar::{CalendarEvent, Reminder};

  #[test]
  fn migration_keeps_live_events_and_reminders_and_never_replaces_restored_data() {
    let root = tempfile::tempdir().unwrap();
    let legacy = root.path().join("calendar.db");
    let destination = root.path().join("config/calendar-events.db");
    let now = Utc::now();
    let mut source = Database::open(&legacy).unwrap();
    let mut expired = CalendarEvent::new_local(1, "Expired", now - Duration::days(2));
    expired.created_at = expired.start;
    source.upsert_event(&mut expired).unwrap();
    let mut future = CalendarEvent::new_local(1, "Future", now + Duration::days(1));
    future.reminders.push(Reminder {
      id: None,
      event_id: None,
      minutes_before: 30,
      fired_at: Some(now),
    });
    source.upsert_event(&mut future).unwrap();

    std::thread::scope(|scope| {
      let first = scope.spawn(|| prepare_database(&destination, &legacy, now));
      prepare_database(&destination, &legacy, now).unwrap();
      first.join().unwrap().unwrap();
    });

    let migrated = Database::open(&destination).unwrap();
    assert!(migrated.event_by_id(expired.id.unwrap()).unwrap().is_none());
    let event = migrated.event_by_id(future.id.unwrap()).unwrap().unwrap();
    assert!(
      event
        .reminders
        .iter()
        .any(|reminder| { reminder.minutes_before == 30 && reminder.fired_at == Some(now) })
    );
    let restored = root.path().join("restored/config/calendar-events.db");
    fs::create_dir_all(restored.parent().unwrap()).unwrap();
    fs::copy(&destination, &restored).unwrap();
    prepare_database(&restored, &legacy, now).unwrap();
    assert_eq!(
      Database::open(&restored).unwrap().all_events().unwrap(),
      vec![event.clone()]
    );
    assert!(source.event_by_id(expired.id.unwrap()).unwrap().is_some());
    migrated.mark_deleted(event.id.unwrap()).unwrap();
    migrated.purge_expired_local_single_events(now).unwrap();
    prepare_database(&destination, &legacy, now).unwrap();
    assert!(migrated.all_events().unwrap().is_empty());
  }

  #[test]
  fn failed_migration_leaves_destination_available_for_retry() {
    let root = tempfile::tempdir().unwrap();
    let legacy = root.path().join("calendar.db");
    let destination = root.path().join("calendar-events.db");
    fs::write(&legacy, b"invalid database").unwrap();
    assert!(prepare_database(&destination, &legacy, Utc::now()).is_err());
    assert!(!destination.exists());
    assert_eq!(fs::read(&legacy).unwrap(), b"invalid database");

    prepare_database(&destination, &root.path().join("absent"), Utc::now()).unwrap();
    assert!(
      Database::open(&destination)
        .unwrap()
        .all_events()
        .unwrap()
        .is_empty()
    );
  }
}
