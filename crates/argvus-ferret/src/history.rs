use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
  User,
  Assistant,
  Plan,
  System,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Message {
  pub role: Role,
  pub content: String,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
  #[default]
  Ask,
  Auto,
  Full,
  ReadOnly,
}

/// How Ferret answers a message. Chat sends the conversation as typed, Plan
/// may only inspect the project, and Build may change it.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
  #[default]
  Chat,
  Plan,
  Build,
}

impl Mode {
  /// The next mode in the Shift+Tab cycle.
  pub fn next(self) -> Self {
    match self {
      Self::Chat => Self::Plan,
      Self::Plan => Self::Build,
      Self::Build => Self::Chat,
    }
  }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Conversation {
  /// Conversations saved before modes were stored open in Chat.
  #[serde(default)]
  pub mode: Mode,
  #[serde(default)]
  pub permission: Permission,
  #[serde(default)]
  pub directory: Option<std::path::PathBuf>,
  pub title: String,
  pub model: Option<String>,
  pub messages: Vec<Message>,
}

/// Conversation ID, title, working directory and last update time.
pub type SessionRow = (i64, String, String, Option<i64>);

pub struct History(Connection);

impl History {
  pub fn open(path: &Path) -> rusqlite::Result<Self> {
    let mut connection = Connection::open(path)?;
    connection.busy_timeout(Duration::from_secs(5))?;
    let transaction =
      connection.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let version: i64 = transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if !(0..=3).contains(&version) {
      return Err(rusqlite::Error::InvalidQuery);
    }
    if version == 0 {
      transaction.execute_batch(
        "CREATE TABLE conversations (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           revision INTEGER NOT NULL,
           body TEXT NOT NULL
         );",
      )?;
    }
    if version < 2 {
      transaction.execute_batch(
        "CREATE TABLE imported_models (path TEXT PRIMARY KEY);
         PRAGMA user_version = 2;",
      )?;
    }
    if version < 3 {
      transaction.execute_batch(
        "ALTER TABLE conversations ADD COLUMN updated INTEGER; PRAGMA user_version = 3;",
      )?;
    }
    transaction.commit()?;
    Ok(Self(connection))
  }

  /// Rebase absolute GGUF references after relocating the managed data directory.
  pub fn relocate_models(&mut self, old: &Path, new: &Path) -> rusqlite::Result<()> {
    let old = format!("{}/", old.display());
    let new = format!("{}/", new.display());
    let tx = self.0.transaction()?;
    tx.execute("INSERT OR IGNORE INTO imported_models SELECT ?2 || substr(path,length(?1)+1) FROM imported_models WHERE instr(path,?1)=1", [&old,&new])?;
    tx.execute("DELETE FROM imported_models WHERE instr(path,?1)=1", [&old])?;
    tx.execute("UPDATE conversations SET body=json_set(body,'$.model',?2 || substr(json_extract(body,'$.model'),length(?1)+1)), revision=revision+1 WHERE instr(json_extract(body,'$.model'),?1)=1", [&old,&new])?;
    tx.commit()
  }

  /// Record a reference to an existing model without taking ownership of the file.
  pub fn import_model(&self, path: &str) -> rusqlite::Result<()> {
    self.0.execute(
      "INSERT OR IGNORE INTO imported_models (path) VALUES (?1)",
      [path],
    )?;
    Ok(())
  }

  pub fn imported_models(&self) -> rusqlite::Result<Vec<String>> {
    let mut query = self
      .0
      .prepare("SELECT path FROM imported_models ORDER BY path")?;
    query.query_map([], |row| row.get(0))?.collect()
  }

  /// Forget a reference without changing the underlying filesystem.
  pub fn forget_model(&self, path: &str) -> rusqlite::Result<bool> {
    self
      .0
      .execute("DELETE FROM imported_models WHERE path = ?1", [path])
      .map(|removed| removed == 1)
  }

  pub fn create(&self, conversation: &Conversation) -> rusqlite::Result<i64> {
    self.0.execute(
      "INSERT INTO conversations (revision, body, updated) VALUES (0, ?1, unixepoch())",
      [encode(conversation)?],
    )?;
    Ok(self.0.last_insert_rowid())
  }

  pub fn load(&self, id: i64) -> rusqlite::Result<Option<(i64, Conversation)>> {
    self
      .0
      .query_row(
        "SELECT revision, body FROM conversations WHERE id = ?1",
        [id],
        |row| {
          let body: String = row.get(1)?;
          let conversation = serde_json::from_str(&body).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
              1,
              rusqlite::types::Type::Text,
              Box::new(error),
            )
          })?;
          Ok((row.get(0)?, conversation))
        },
      )
      .optional()
  }

  /// List conversation IDs newest first without loading message bodies.
  pub fn titles(&self) -> rusqlite::Result<Vec<(i64, String)>> {
    let mut query = self
      .0
      .prepare("SELECT id, json_extract(body, '$.title') FROM conversations ORDER BY id DESC")?;
    query
      .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
      .collect()
  }

  pub fn session_rows(&self) -> rusqlite::Result<Vec<SessionRow>> {
    self.0.prepare("SELECT id,json_extract(body,'$.title'),coalesce(json_extract(body,'$.directory'),'—'),updated FROM conversations ORDER BY 3,updated DESC,id DESC")?
      .query_map([], |row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))?.collect()
  }

  pub fn list_ids(&self) -> rusqlite::Result<Vec<i64>> {
    let mut query = self
      .0
      .prepare("SELECT id FROM conversations ORDER BY id DESC")?;
    query.query_map([], |row| row.get(0))?.collect()
  }

  /// Delete only the revision reviewed by the caller.
  pub fn delete(&self, id: i64, revision: i64) -> rusqlite::Result<bool> {
    self
      .0
      .execute(
        "DELETE FROM conversations WHERE id = ?1 AND revision = ?2",
        params![id, revision],
      )
      .map(|changed| changed == 1)
  }

  /// Return false when the conversation changed or was removed by another session.
  pub fn save(
    &self,
    id: i64,
    revision: i64,
    conversation: &Conversation,
  ) -> rusqlite::Result<bool> {
    self.0.execute(
      "UPDATE conversations SET revision = revision + 1, updated = unixepoch(), body = ?1 WHERE id = ?2 AND revision = ?3",
      params![encode(conversation)?, id, revision],
    ).map(|changed| changed == 1)
  }
}

fn encode(conversation: &Conversation) -> rusqlite::Result<String> {
  serde_json::to_string(conversation)
    .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn stale_edits_do_not_overwrite_latest_revision() -> rusqlite::Result<()> {
    let history = History::open(Path::new(":memory:"))?;
    let mut conversation = Conversation {
      mode: Mode::Build,
      permission: Permission::Ask,
      directory: None,
      title: "First".into(),
      model: None,
      messages: Vec::new(),
    };
    let id = history.create(&conversation)?;
    conversation.title = "Latest".into();
    conversation.permission = Permission::ReadOnly;
    assert!(history.save(id, 0, &conversation)?);
    conversation.title = "Stale".into();
    assert!(!history.save(id, 0, &conversation)?);
    conversation.title = "Latest".into();
    assert_eq!(history.load(id)?, Some((1, conversation)));
    assert_eq!(history.list_ids()?, vec![id]);
    assert!(!history.delete(id, 0)?);
    assert!(history.delete(id, 1)?);
    assert!(history.list_ids()?.is_empty());
    Ok(())
  }

  #[test]
  fn legacy_conversation_has_unknown_directory() {
    let conversation: Conversation =
      serde_json::from_str(r#"{"title":"older","messages":[],"model":null}"#).unwrap();
    assert_eq!(conversation.directory, None);
    assert_eq!(conversation.permission, Permission::Ask);
    assert_eq!(conversation.mode, Mode::Chat);
  }

  #[test]
  fn modes_are_stored_and_cycle() -> rusqlite::Result<()> {
    let history = History::open(Path::new(":memory:"))?;
    let conversation: Conversation =
      serde_json::from_str(r#"{"mode":"plan","title":"t","messages":[],"model":null}"#).unwrap();
    let id = history.create(&conversation)?;
    assert_eq!(history.load(id)?.unwrap().1.mode, Mode::Plan);
    assert_eq!(Mode::Chat.next(), Mode::Plan);
    assert_eq!(Mode::Plan.next(), Mode::Build);
    assert_eq!(Mode::Build.next(), Mode::Chat);
    Ok(())
  }

  #[test]
  fn imported_references_are_idempotent() -> rusqlite::Result<()> {
    let history = History::open(Path::new(":memory:"))?;
    history.import_model("/external/model.gguf")?;
    history.import_model("/external/model.gguf")?;
    assert_eq!(history.imported_models()?, ["/external/model.gguf"]);
    assert!(history.forget_model("/external/model.gguf")?);
    assert!(history.imported_models()?.is_empty());
    Ok(())
  }
}
