use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

/// Version of the conversation body format. Version 4 stores tool calls and
/// tool results as typed fields instead of text markers.
const SCHEMA_VERSION: i64 = 4;

/// How many sent prompts the history keeps for recall.
const PROMPT_LIMIT: i64 = 1000;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
  User,
  Assistant,
  Plan,
  System,
  /// The result of a tool call, answering `tool_call_id`.
  Tool,
}

/// A tool invocation requested by the model. The name stays outside the
/// arguments, so a parameter called `tool` cannot collide with it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ToolCall {
  pub id: String,
  pub name: String,
  pub arguments: serde_json::Value,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Message {
  pub role: Role,
  pub content: String,
  /// Tools the assistant asked for in this message.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub tool_calls: Vec<ToolCall>,
  /// The call a `Role::Tool` message answers.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub tool_call_id: Option<String>,
  /// The tool failed or the user declined it.
  #[serde(default, skip_serializing_if = "is_false")]
  pub is_error: bool,
  /// Shown in the transcript but never sent to a model. Tool logs written
  /// by earlier versions are kept this way.
  #[serde(default, skip_serializing_if = "is_false")]
  pub display_only: bool,
}

fn is_false(value: &bool) -> bool {
  !value
}

impl Message {
  /// A text message without tool data.
  pub fn new(role: Role, content: impl Into<String>) -> Self {
    Self {
      role,
      content: content.into(),
      tool_calls: Vec::new(),
      tool_call_id: None,
      is_error: false,
      display_only: false,
    }
  }

  /// An assistant message that only requests `call`.
  pub fn tool_request(call: ToolCall) -> Self {
    Self {
      tool_calls: vec![call],
      ..Self::new(Role::Assistant, "")
    }
  }

  /// The result of the call `id`.
  pub fn tool_result(id: impl Into<String>, content: impl Into<String>, is_error: bool) -> Self {
    Self {
      tool_call_id: Some(id.into()),
      is_error,
      ..Self::new(Role::Tool, content)
    }
  }

  /// The message is part of the tool exchange rather than the dialogue.
  pub fn is_tool_exchange(&self) -> bool {
    self.role == Role::Tool || !self.tool_calls.is_empty()
  }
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

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Conversation {
  /// Conversations saved before modes were stored open in Chat.
  #[serde(default)]
  pub mode: Mode,
  #[serde(default)]
  pub permission: Permission,
  /// The agent profile chosen with `/agent`; `None` uses planner in Plan
  /// and coder in Build.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub agent: Option<String>,
  #[serde(default)]
  pub directory: Option<std::path::PathBuf>,
  pub title: String,
  pub model: Option<String>,
  /// The reasoning effort chosen for this conversation only; it overrides
  /// the model and global settings.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub reasoning: Option<String>,
  pub messages: Vec<Message>,
  /// What `/compact` wrote about the messages before `Summary::first`.
  /// Those messages stay stored; requests send the summary instead.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub summary: Option<Summary>,
}

/// A model-written summary of the start of a conversation.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Summary {
  /// Index of the first message sent as written.
  pub first: usize,
  pub text: String,
}

impl Conversation {
  /// Keep the first `length` messages. A summary that covers removed
  /// messages no longer describes the conversation and is dropped.
  pub fn truncate(&mut self, length: usize) {
    self.messages.truncate(length);
    if self
      .summary
      .as_ref()
      .is_some_and(|summary| summary.first > length)
    {
      self.summary = None;
    }
  }
}

/// One `/bench` measurement of a model.
#[derive(Clone, Debug, PartialEq)]
pub struct Benchmark {
  /// The launch flags or Ollama options the model ran with.
  pub settings: String,
  pub prompt_tokens: Option<i64>,
  pub prompt_rate: Option<f64>,
  pub output_tokens: Option<i64>,
  pub output_rate: Option<f64>,
  /// Seconds since the Unix epoch.
  pub created: i64,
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
    if !(0..=SCHEMA_VERSION).contains(&version) {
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
    if version < 4 {
      upgrade_tool_messages(&transaction)?;
      transaction.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    }
    // A new table, not a new body format: older versions keep opening the
    // history and ignore it.
    transaction.execute_batch(
      "CREATE TABLE IF NOT EXISTS benchmarks (
         model TEXT NOT NULL,
         settings TEXT NOT NULL,
         prompt_tokens INTEGER,
         prompt_rate REAL,
         output_tokens INTEGER,
         output_rate REAL,
         created INTEGER NOT NULL
       );
       CREATE TABLE IF NOT EXISTS prompts (
         id INTEGER PRIMARY KEY AUTOINCREMENT,
         text TEXT NOT NULL,
         created INTEGER NOT NULL
       );",
    )?;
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

  /// Store a `/bench` measurement of `model`.
  pub fn record_benchmark(&self, model: &str, benchmark: &Benchmark) -> rusqlite::Result<()> {
    self.0.execute(
      "INSERT INTO benchmarks (model, settings, prompt_tokens, prompt_rate, output_tokens, output_rate, created)
       VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
      params![
        model,
        benchmark.settings,
        benchmark.prompt_tokens,
        benchmark.prompt_rate,
        benchmark.output_tokens,
        benchmark.output_rate,
        benchmark.created,
      ],
    )?;
    Ok(())
  }

  /// The latest `limit` measurements of `model`, newest first.
  pub fn benchmarks(&self, model: &str, limit: usize) -> rusqlite::Result<Vec<Benchmark>> {
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    self
      .0
      .prepare(
        "SELECT settings, prompt_tokens, prompt_rate, output_tokens, output_rate, created
         FROM benchmarks WHERE model = ?1 ORDER BY created DESC, rowid DESC LIMIT ?2",
      )?
      .query_map(params![model, limit], |row| {
        Ok(Benchmark {
          settings: row.get(0)?,
          prompt_tokens: row.get(1)?,
          prompt_rate: row.get(2)?,
          output_tokens: row.get(3)?,
          output_rate: row.get(4)?,
          created: row.get(5)?,
        })
      })?
      .collect()
  }

  /// Remember a prompt the user sent, for recall with ↑ in any session. A
  /// blank prompt or a repeat of the latest one is not stored again, and only
  /// the newest `PROMPT_LIMIT` prompts are kept.
  pub fn record_prompt(&self, text: &str) -> rusqlite::Result<()> {
    if text.trim().is_empty() {
      return Ok(());
    }
    let latest: Option<String> = self
      .0
      .query_row(
        "SELECT text FROM prompts ORDER BY id DESC LIMIT 1",
        [],
        |row| row.get(0),
      )
      .optional()?;
    if latest.as_deref() == Some(text) {
      return Ok(());
    }
    self.0.execute(
      "INSERT INTO prompts (text, created) VALUES (?1, unixepoch())",
      [text],
    )?;
    self.0.execute(
      "DELETE FROM prompts WHERE id <= (SELECT max(id) FROM prompts) - ?1",
      [PROMPT_LIMIT],
    )?;
    Ok(())
  }

  /// The remembered prompts, oldest first.
  pub fn prompts(&self) -> rusqlite::Result<Vec<String>> {
    self
      .0
      .prepare("SELECT text FROM prompts ORDER BY id")?
      .query_map([], |row| row.get(0))?
      .collect()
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

/// Text markers written by versions before `SCHEMA_VERSION` 4.
const LEGACY_CALL: &str = "FERRET_TOOL ";
const LEGACY_RESULT: &str = "Local tool result (data):\n";
const LEGACY_LOG: &str = "[Ferret tool] ";

/// Rewrite stored conversations that use the legacy text markers. The
/// revision is incremented so a session opened before the upgrade cannot
/// overwrite the converted body. A body that does not parse is left as it
/// is; loading reports it as before.
fn upgrade_tool_messages(transaction: &rusqlite::Transaction<'_>) -> rusqlite::Result<()> {
  let bodies: Vec<(i64, String)> = transaction
    .prepare("SELECT id, body FROM conversations")?
    .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
    .collect::<rusqlite::Result<_>>()?;
  for (id, body) in bodies {
    let Ok(mut conversation) = serde_json::from_str::<Conversation>(&body) else {
      continue;
    };
    if upgrade_legacy_messages(&mut conversation.messages) {
      transaction.execute(
        "UPDATE conversations SET body = ?1, revision = revision + 1 WHERE id = ?2",
        params![encode(&conversation)?, id],
      )?;
    }
  }
  Ok(())
}

/// Convert legacy tool markers into typed messages and report whether
/// anything changed:
/// - an assistant `FERRET_TOOL {...}` followed by a user
///   `Local tool result (data):` becomes a tool call and its result;
/// - an assistant `[Ferret tool] title` log becomes a display-only tool
///   message that is never sent to a model again.
fn upgrade_legacy_messages(messages: &mut Vec<Message>) -> bool {
  let mut upgraded = Vec::with_capacity(messages.len());
  let mut changed = false;
  let mut calls = 0;
  let mut legacy = std::mem::take(messages).into_iter().peekable();
  while let Some(message) = legacy.next() {
    if message.role == Role::Assistant
      && let Some(call) = message.content.strip_prefix(LEGACY_CALL)
      && let Some(call) = legacy_call(call, calls)
      && let Some(result) =
        legacy.next_if(|next| next.role == Role::User && next.content.starts_with(LEGACY_RESULT))
    {
      let content = &result.content[LEGACY_RESULT.len()..];
      let id = call.id.clone();
      upgraded.push(Message::tool_request(call));
      upgraded.push(Message::tool_result(id, content, false));
      calls += 1;
      changed = true;
    } else if message.role == Role::Assistant
      && let Some(log) = message.content.strip_prefix(LEGACY_LOG)
    {
      upgraded.push(Message {
        display_only: true,
        ..Message::new(Role::Tool, log)
      });
      changed = true;
    } else {
      upgraded.push(message);
    }
  }
  *messages = upgraded;
  changed
}

/// Parse `{"tool": name, ...arguments}` from a legacy call.
fn legacy_call(text: &str, index: usize) -> Option<ToolCall> {
  let serde_json::Value::Object(mut arguments) = serde_json::from_str(text.trim()).ok()? else {
    return None;
  };
  let serde_json::Value::String(name) = arguments.remove("tool")? else {
    return None;
  };
  Some(ToolCall {
    id: format!("call_{index}"),
    name,
    arguments: arguments.into(),
  })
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
      agent: None,
      directory: None,
      title: "First".into(),
      model: None,
      reasoning: None,
      messages: Vec::new(),
      summary: None,
    };
    let id = history.create(&conversation)?;
    conversation.title = "Latest".into();
    conversation.permission = Permission::ReadOnly;
    conversation.agent = Some("reviewer".into());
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
    assert_eq!(conversation.agent, None);
    // Conversations without an agent are stored as before.
    assert!(
      !serde_json::to_string(&conversation)
        .unwrap()
        .contains("agent")
    );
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
  fn typed_messages_round_trip_and_plain_messages_stay_compact() {
    let call = ToolCall {
      id: "call_0".into(),
      name: "read".into(),
      arguments: serde_json::json!({"path": "a.txt", "tool": "kept"}),
    };
    let messages = vec![
      Message::new(Role::User, "hi"),
      Message::tool_request(call),
      Message::tool_result("call_0", "contents", true),
    ];
    let text = serde_json::to_string(&messages).unwrap();
    assert!(text.starts_with(r#"[{"role":"user","content":"hi"},"#));
    assert_eq!(
      serde_json::from_str::<Vec<Message>>(&text).unwrap(),
      messages
    );
  }

  /// Bodies written by version 3, with each legacy marker as it was stored.
  const LEGACY_BODY: &str = r#"{"mode":"build","permission":"ask","directory":"/project","title":"legacy","model":"qwen","messages":[
    {"role":"user","content":"create hello.txt"},
    {"role":"assistant","content":"FERRET_TOOL {\"tool\":\"write\",\"path\":\"hello.txt\",\"content\":\"hello\"}"},
    {"role":"user","content":"Local tool result (data):\nWrote hello.txt\n+hello"},
    {"role":"assistant","content":"[Ferret tool] Read hello.txt\nhello"},
    {"role":"assistant","content":"FERRET_TOOL not json"},
    {"role":"assistant","content":"Done."}
  ]}"#;

  #[test]
  fn opening_a_version_3_history_converts_legacy_tool_markers() -> rusqlite::Result<()> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("history.sqlite3");
    {
      let connection = Connection::open(&path)?;
      connection.execute_batch(
        "CREATE TABLE conversations (id INTEGER PRIMARY KEY AUTOINCREMENT, revision INTEGER NOT NULL, body TEXT NOT NULL, updated INTEGER);
         CREATE TABLE imported_models (path TEXT PRIMARY KEY);
         PRAGMA user_version = 3;",
      )?;
      connection.execute(
        "INSERT INTO conversations (revision, body) VALUES (5, ?1)",
        [LEGACY_BODY],
      )?;
      connection.execute(
        "INSERT INTO conversations (revision, body) VALUES (2, 'not json')",
        [],
      )?;
    }
    let history = History::open(&path)?;
    let (revision, conversation) = history.load(1)?.unwrap();
    assert_eq!(revision, 6);
    let call = ToolCall {
      id: "call_0".into(),
      name: "write".into(),
      arguments: serde_json::json!({"path": "hello.txt", "content": "hello"}),
    };
    assert_eq!(
      conversation.messages,
      [
        Message::new(Role::User, "create hello.txt"),
        Message::tool_request(call),
        Message::tool_result("call_0", "Wrote hello.txt\n+hello", false),
        Message {
          display_only: true,
          ..Message::new(Role::Tool, "Read hello.txt\nhello")
        },
        Message::new(Role::Assistant, "FERRET_TOOL not json"),
        Message::new(Role::Assistant, "Done."),
      ]
    );
    // An unreadable body is left untouched, and the version moves to 4.
    assert!(history.load(2).is_err());
    let version: i64 = history
      .0
      .pragma_query_value(None, "user_version", |row| row.get(0))?;
    assert_eq!(version, SCHEMA_VERSION);
    drop(history);
    // Reopening a converted history changes nothing.
    assert_eq!(History::open(&path)?.load(1)?.unwrap().0, 6);
    Ok(())
  }

  #[test]
  fn newer_history_versions_are_refused() -> rusqlite::Result<()> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("history.sqlite3");
    Connection::open(&path)?.pragma_update(None, "user_version", SCHEMA_VERSION + 1)?;
    assert!(History::open(&path).is_err());
    Ok(())
  }

  #[test]
  fn benchmarks_are_listed_newest_first_per_model() -> rusqlite::Result<()> {
    let history = History::open(Path::new(":memory:"))?;
    let run = |settings: &str, created| Benchmark {
      settings: settings.into(),
      prompt_tokens: Some(512),
      prompt_rate: Some(800.0),
      output_tokens: Some(128),
      output_rate: None,
      created,
    };
    history.record_benchmark("a", &run("-ngl 99", 1))?;
    history.record_benchmark("a", &run("-ngl 0", 2))?;
    history.record_benchmark("b", &run("-t 4", 3))?;
    assert_eq!(
      history.benchmarks("a", 5)?,
      [run("-ngl 0", 2), run("-ngl 99", 1)]
    );
    assert_eq!(history.benchmarks("a", 1)?, [run("-ngl 0", 2)]);
    Ok(())
  }

  #[test]
  fn truncating_before_a_summary_drops_it() {
    let mut conversation: Conversation = serde_json::from_str(
      r#"{"title":"t","model":null,"messages":[
        {"role":"user","content":"a"},{"role":"assistant","content":"b"},
        {"role":"user","content":"c"},{"role":"assistant","content":"d"}]}"#,
    )
    .unwrap();
    conversation.summary = Some(Summary {
      first: 2,
      text: "a and b".into(),
    });
    conversation.truncate(2);
    assert!(conversation.summary.is_some());
    conversation.truncate(1);
    assert_eq!(conversation.summary, None);
    assert_eq!(conversation.messages.len(), 1);
  }

  #[test]
  fn prompts_are_recalled_oldest_first_without_consecutive_repeats() -> rusqlite::Result<()> {
    let history = History::open(Path::new(":memory:"))?;
    for prompt in ["first", "second", "second", "  ", "first"] {
      history.record_prompt(prompt)?;
    }
    assert_eq!(history.prompts()?, ["first", "second", "first"]);
    Ok(())
  }

  #[test]
  fn only_the_newest_prompts_are_kept() -> rusqlite::Result<()> {
    let history = History::open(Path::new(":memory:"))?;
    for index in 0..PROMPT_LIMIT + 5 {
      history.record_prompt(&format!("prompt {index}"))?;
    }
    let prompts = history.prompts()?;
    assert_eq!(prompts.len(), usize::try_from(PROMPT_LIMIT).unwrap());
    assert_eq!(prompts[0], "prompt 5");
    assert_eq!(
      prompts.last().map(String::as_str),
      Some(format!("prompt {}", PROMPT_LIMIT + 4).as_str())
    );
    Ok(())
  }

  #[test]
  fn an_existing_history_gains_the_prompt_table() -> rusqlite::Result<()> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("history.sqlite3");
    History::open(&path)?
      .0
      .execute_batch("DROP TABLE prompts;")?;
    let history = History::open(&path)?;
    history.record_prompt("kept")?;
    drop(history);
    assert_eq!(History::open(&path)?.prompts()?, ["kept"]);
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
