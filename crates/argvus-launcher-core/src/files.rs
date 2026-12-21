//! Rebuildable name-only index and XDG recent-file reader.
use crate::{
  search::{self, Action, Entry},
  settings::Settings,
};
use rusqlite::{Connection, OptionalExtension};
use std::{
  env, fs,
  os::unix::{
    ffi::OsStrExt,
    fs::{MetadataExt, OpenOptionsExt},
  },
  path::{Path, PathBuf},
  sync::atomic::{AtomicBool, Ordering},
};

const INDEX_TTL_SECS: i64 = 15 * 60;
const GENERATED_DIRECTORIES: [&str; 8] = [
  "node_modules",
  "target",
  "vendor",
  "dist",
  "build",
  "__pycache__",
  ".venv",
  "venv",
];

fn now_secs() -> i64 {
  std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .unwrap_or_default()
    .as_secs() as i64
}

/// XDG state directories are never searched, even when hidden files are enabled.
const SYSTEM_HOME_DIRECTORIES: [&str; 3] = [".cache", ".config", ".local"];
const XDG_STATE_VARIABLES: [&str; 5] = [
  "XDG_CACHE_HOME",
  "XDG_CONFIG_HOME",
  "XDG_DATA_HOME",
  "XDG_STATE_HOME",
  "XDG_RUNTIME_DIR",
];

fn home_directory() -> Option<PathBuf> {
  env::var_os("HOME").map(PathBuf::from)
}

fn system_directories(home: Option<&Path>) -> Vec<PathBuf> {
  let mut paths = Vec::new();
  if let Some(home) = home {
    paths.extend(SYSTEM_HOME_DIRECTORIES.iter().map(|name| home.join(name)));
  }
  paths.extend(
    XDG_STATE_VARIABLES
      .iter()
      .filter_map(|key| env::var_os(key).map(PathBuf::from)),
  );
  paths
}

fn roots(settings: &Settings, home: Option<&Path>) -> Vec<PathBuf> {
  if settings.roots.is_empty() {
    home.into_iter().map(Path::to_path_buf).collect()
  } else {
    settings.roots.clone()
  }
}

fn is_generated_directory(path: &Path) -> bool {
  path.file_name().is_some_and(|name| {
    GENERATED_DIRECTORIES
      .iter()
      .any(|skip| name.to_string_lossy().eq_ignore_ascii_case(skip))
  })
}

fn allowed_with(path: &Path, settings: &Settings, roots: &[PathBuf], system: &[PathBuf]) -> bool {
  let relative = roots
    .iter()
    .find_map(|root| path.strip_prefix(root).ok())
    .unwrap_or(path);
  path.is_absolute()
    && !settings
      .exclusions
      .iter()
      .any(|root| path.starts_with(root))
    && !system.iter().any(|root| path.starts_with(root))
    && (settings.include_hidden
      || !relative
        .components()
        .any(|part| part.as_os_str().to_string_lossy().starts_with('.')))
}

pub fn cache_path() -> Result<PathBuf, String> {
  let base = env::var_os("XDG_CACHE_HOME")
    .map(PathBuf::from)
    .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
    .ok_or("HOME is unavailable")?;
  Ok(base.join("argvus/launcher/index.sqlite3"))
}

/// Serializes cache writes and clearing across the engine and Control Center.
fn cache_lock() -> Result<fs::File, String> {
  let path = cache_path()?.with_extension("lock");
  fs::create_dir_all(path.parent().ok_or("invalid cache path")?)
    .map_err(|error| error.to_string())?;
  let lock = fs::OpenOptions::new()
    .create(true)
    .truncate(false)
    .write(true)
    .mode(0o600)
    .open(path)
    .map_err(|error| error.to_string())?;
  lock.lock().map_err(|error| error.to_string())?;
  Ok(lock)
}

fn file_policy(settings: &Settings) -> Result<String, String> {
  let home = home_directory();
  serde_json::to_string(&(
    roots(settings, home.as_deref()),
    &settings.exclusions,
    settings.include_hidden,
    system_directories(home.as_deref()),
  ))
  .map_err(|error| error.to_string())
}

fn open_index(path: &Path) -> rusqlite::Result<Connection> {
  let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
  db.execute_batch("PRAGMA cache_size=-4096; PRAGMA mmap_size=0;")?;
  Ok(db)
}

pub fn identity() -> Option<(u64, u64)> {
  let metadata = fs::metadata(cache_path().ok()?).ok()?;
  Some((metadata.dev(), metadata.ino()))
}

pub fn status() -> (usize, u64) {
  cache_path()
    .ok()
    .and_then(|path| {
      open_index(&path)
        .ok()?
        .query_row("SELECT file_count, scanned FROM snapshot", [], |row| {
          Ok((row.get::<_, i64>(0)? as usize, row.get::<_, i64>(1)? as u64))
        })
        .ok()
    })
    .unwrap_or_default()
}

fn invalidate_locked(path: &Path) -> Result<(), String> {
  let epoch_path = path.with_extension("epoch");
  let next = epoch(path).wrapping_add(1);
  fs::write(epoch_path, next.to_string()).map_err(|error| error.to_string())?;
  for expired in [path.to_path_buf(), path.with_file_name("index.json")] {
    match fs::remove_file(expired) {
      Ok(()) => {}
      Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
      Err(error) => return Err(error.to_string()),
    }
  }
  Ok(())
}

fn epoch(path: &Path) -> u64 {
  fs::read_to_string(path.with_extension("epoch"))
    .ok()
    .and_then(|text| text.parse().ok())
    .unwrap_or(0)
}

pub fn clear() -> Result<(), String> {
  let _lock = cache_lock()?;
  invalidate_locked(&cache_path()?)
}

pub fn search_policy_changed(before: &Settings, after: &Settings) -> bool {
  before.enabled("files") != after.enabled("files")
    || before.index_enabled != after.index_enabled
    || before.index_paused != after.index_paused
    || before.recent_files != after.recent_files
    || before.include_hidden != after.include_hidden
    || before.roots != after.roots
    || before.exclusions != after.exclusions
}

pub fn eligible(settings: &Settings) -> bool {
  settings.enabled("files") && settings.index_enabled && !settings.index_paused
}

pub fn stale(settings: &Settings) -> bool {
  let compatible_timestamp = || {
    let db = open_index(&cache_path().ok()?).ok()?;
    db.query_row(
      "SELECT scanned FROM snapshot WHERE policy = ?1",
      [file_policy(settings).ok()?],
      |row| row.get::<_, i64>(0),
    )
    .ok()
  };
  compatible_timestamp().is_none_or(|scanned| now_secs().saturating_sub(scanned) >= INDEX_TTL_SECS)
}

pub fn rebuild(settings: &Settings, force: bool, stop: &AtomicBool) -> Result<(), String> {
  if !eligible(settings) {
    return Ok(());
  }
  let path = cache_path()?;
  let started_epoch = {
    let _lock = cache_lock()?;
    epoch(&path)
  };
  let build_lock = fs::OpenOptions::new()
    .create(true)
    .truncate(false)
    .write(true)
    .mode(0o600)
    .open(path.with_extension("build.lock"))
    .map_err(string_error)?;
  if force {
    build_lock.lock().map_err(string_error)?;
  } else if build_lock.try_lock().is_err() {
    return Ok(());
  }
  if !force && !stale(settings) {
    return Ok(());
  }
  let temporary = path.with_extension("staging");
  match fs::remove_file(&temporary) {
    Ok(()) => {}
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
    Err(error) => return Err(error.to_string()),
  }
  let result = (|| {
    fs::OpenOptions::new()
      .create_new(true)
      .write(true)
      .mode(0o600)
      .open(&temporary)
      .map_err(string_error)?;
    let policy = file_policy(settings)?;
    build_snapshot(&temporary, settings, &policy, stop).map_err(string_error)?;
    let _lock = cache_lock()?;
    let effective = Settings::load()?;
    if !stop.load(Ordering::Relaxed)
      && eligible(&effective)
      && file_policy(&effective)? == policy
      && epoch(&path) == started_epoch
    {
      fs::rename(&temporary, &path).map_err(string_error)?;
      let _ = fs::remove_file(path.with_file_name("index.json"));
    }
    Ok(())
  })();
  let _ = fs::remove_file(&temporary);
  result
}

fn string_error(error: impl std::fmt::Display) -> String {
  error.to_string()
}

fn build_snapshot(
  path: &Path,
  settings: &Settings,
  policy: &str,
  stop: &AtomicBool,
) -> rusqlite::Result<()> {
  let mut db = Connection::open(path)?;
  db.execute_batch(
    "PRAGMA cache_size=-8192; PRAGMA temp_store=FILE; PRAGMA journal_mode=OFF;
     CREATE TABLE snapshot(policy TEXT NOT NULL, scanned INTEGER NOT NULL, file_count INTEGER NOT NULL);
     CREATE TABLE files(path BLOB NOT NULL UNIQUE, title TEXT NOT NULL, description TEXT NOT NULL);
     CREATE TABLE directories(path BLOB PRIMARY KEY, visited INTEGER NOT NULL DEFAULT 0) WITHOUT ROWID;
     CREATE INDEX pending_dirs ON directories(path) WHERE visited=0;",
  )?;
  let transaction = db.transaction()?;
  let home = home_directory();
  let configured = canonical_roots(settings, home.as_deref());
  let system = system_directories(home.as_deref());
  {
    let mut enqueue = transaction.prepare("INSERT OR IGNORE INTO directories(path) VALUES (?1)")?;
    for root in &configured {
      enqueue.execute([root.as_os_str().as_bytes()])?;
    }
    let mut pending =
      transaction.prepare("SELECT path FROM directories WHERE visited=0 LIMIT 1")?;
    let mut visited = transaction.prepare("UPDATE directories SET visited=1 WHERE path=?1")?;
    let mut insert = transaction
      .prepare("INSERT OR IGNORE INTO files(path,title,description) VALUES (?1,?2,?3)")?;
    while !stop.load(Ordering::Relaxed) {
      let Some(directory) = pending
        .query_row([], |row| row.get::<_, Vec<u8>>(0))
        .optional()?
      else {
        break;
      };
      visited.execute([&directory])?;
      let directory = Path::new(std::ffi::OsStr::from_bytes(&directory));
      if !allowed_with(directory, settings, &configured, &system)
        || !fs::canonicalize(directory).is_ok_and(|resolved| resolved == directory)
      {
        continue;
      }
      let Ok(children) = fs::read_dir(directory) else {
        continue;
      };
      for child in children.flatten() {
        if stop.load(Ordering::Relaxed) {
          return Ok(());
        }
        let path = child.path();
        if !allowed_with(&path, settings, &configured, &system) {
          continue;
        }
        let Ok(kind) = child.file_type() else {
          continue;
        };
        if kind.is_dir() && !is_generated_directory(&path) {
          enqueue.execute([path.as_os_str().as_bytes()])?;
        } else if kind.is_file() {
          insert.execute(rusqlite::params![
            path.as_os_str().as_bytes(),
            search::normalize(&child.file_name().to_string_lossy()),
            search::normalize(&path.to_string_lossy()),
          ])?;
        }
      }
    }
  }
  if stop.load(Ordering::Relaxed) {
    return Ok(());
  }
  transaction.execute_batch(
    "DROP TABLE directories;
     CREATE INDEX by_title ON files(title,path);
     CREATE VIRTUAL TABLE file_terms USING fts5(title,description,content='files',tokenize='trigram case_sensitive 1');
     INSERT INTO file_terms(file_terms) VALUES ('rebuild');",
  )?;
  transaction.execute(
    "INSERT INTO snapshot SELECT ?1, ?2, count(*) FROM files",
    rusqlite::params![policy, now_secs()],
  )?;
  transaction.commit()
}

fn canonical_roots(settings: &Settings, home: Option<&Path>) -> Vec<PathBuf> {
  roots(settings, home)
    .iter()
    .filter_map(|root| fs::canonicalize(root).ok())
    .collect()
}

fn valid_path(path: &Path, settings: &Settings, roots: &[PathBuf], system: &[PathBuf]) -> bool {
  roots.iter().any(|root| path.starts_with(root))
    && allowed_with(path, settings, roots, system)
    && fs::canonicalize(path).is_ok_and(|resolved| resolved == path)
    && path.is_file()
}

pub fn validate_activation(action: &str, settings: &Settings) -> Option<PathBuf> {
  if !settings.enabled("files") {
    return None;
  }
  let path = if action.starts_with("file:") {
    url::Url::parse(action).ok()?.to_file_path().ok()?
  } else {
    PathBuf::from(action)
  };
  let home = home_directory();
  valid_path(
    &path,
    settings,
    &canonical_roots(settings, home.as_deref()),
    &system_directories(home.as_deref()),
  )
  .then_some(path)
}

fn file_entry(path: PathBuf) -> Entry {
  let action = path
    .to_str()
    .map(str::to_owned)
    .or_else(|| {
      url::Url::from_file_path(&path)
        .ok()
        .map(|url| url.to_string())
    })
    .unwrap_or_else(|| path.to_string_lossy().into_owned());
  Entry {
    id: format!("file:{action}"),
    title: path
      .file_name()
      .unwrap_or_default()
      .to_string_lossy()
      .into_owned(),
    description: path.to_string_lossy().into_owned(),
    category: "files".into(),
    icon: "text-x-generic".into(),
    keywords: Vec::new(),
    is_active: false,
    usage_id: String::new(),
    action: Action::File(action),
  }
}

pub fn search_files(
  settings: &Settings,
  query: &str,
  category: &str,
  stop: &AtomicBool,
) -> Result<Vec<Entry>, String> {
  if !settings.enabled("files") || (!category.is_empty() && category != "files") {
    return Ok(Vec::new());
  }
  let home = home_directory();
  let configured = canonical_roots(settings, home.as_deref());
  let system = system_directories(home.as_deref());
  let mut best = Vec::new();
  if settings.recent_files {
    let recents = recent_with(settings, home.as_deref(), &configured, &system);
    best = search::rank(
      &recents.into_iter().map(file_entry).collect::<Vec<_>>(),
      query,
      category,
      settings,
    );
  }
  if !settings.index_enabled {
    return Ok(best);
  }
  let Ok(db) = open_index(&cache_path()?) else {
    return Ok(best);
  };
  let compatible = db
    .query_row("SELECT policy FROM snapshot", [], |row| {
      row.get::<_, String>(0)
    })
    .map_err(string_error)?;
  if compatible != file_policy(settings)? {
    return Ok(best);
  }
  let normalized = search::normalize(query);
  if normalized.is_empty() {
    for id in &settings.favorites {
      let Some(action) = id.strip_prefix("file:") else {
        continue;
      };
      let Some(path) = validate_activation(action, settings) else {
        continue;
      };
      let indexed = db
        .query_row(
          "SELECT 1 FROM files WHERE path=?1",
          [path.as_os_str().as_bytes()],
          |_| Ok(()),
        )
        .optional()
        .map_err(string_error)?;
      if indexed.is_some() {
        best.push(file_entry(path));
      }
    }
    best = search::rank(&best, query, category, settings);
    if category.is_empty() {
      return Ok(best);
    }
  }

  let terms = normalized
    .split_whitespace()
    .filter(|term| term.chars().count() >= 3)
    .map(|term| format!(r#""{}""#, term.replace('"', r#""""#)))
    .collect::<Vec<_>>()
    .join(" AND ");
  // Without a query the favorites are already in the results, so the files can
  // be read in order up to the last one that fits.
  let has_file_favorites =
    !normalized.is_empty() && settings.favorites.iter().any(|id| id.starts_with("file:"));
  let mut batch = Vec::with_capacity(100);
  let mut collect = |best: &mut Vec<Entry>,
                     sql: &str,
                     parameters: &[&dyn rusqlite::ToSql],
                     fuzzy_only: bool,
                     alphabetical: bool|
   -> rusqlite::Result<()> {
    let mut statement = db.prepare(sql)?;
    let mut rows = statement.query(parameters)?;
    let mut weakest = weakest_result(best, settings, &normalized);
    while let Some(row) = rows.next()? {
      if stop.load(Ordering::Relaxed) {
        break;
      }
      let title: &str = row.get_ref(1)?.as_str().map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(1, rusqlite::types::Type::Text, Box::new(error))
      })?;
      let score = if fuzzy_only {
        if !search::fuzzy_match(title, &normalized) {
          continue;
        }
        6
      } else {
        let description = row.get_ref(2)?.as_str().map_err(|error| {
          rusqlite::Error::FromSqlConversionFailure(2, rusqlite::types::Type::Text, Box::new(error))
        })?;
        let Some(score) = search::score_normalized(title, description, &[], &normalized) else {
          continue;
        };
        score
      };
      if !has_file_favorites
        && weakest
          .as_ref()
          .is_some_and(|(weak_score, _, weak_title, _)| {
            (score, title) > (*weak_score, weak_title.as_str())
          })
      {
        if alphabetical {
          break;
        }
        continue;
      }
      let bytes = row.get_ref(0)?.as_blob().map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Blob, Box::new(error))
      })?;
      let path = Path::new(std::ffi::OsStr::from_bytes(bytes));
      let entry = file_entry(path.to_path_buf());
      let key = (
        score,
        !settings.favorites.contains(&entry.id),
        title,
        entry.id.as_str(),
      );
      if weakest
        .as_ref()
        .is_some_and(|(score, non_favorite, title, id)| {
          key >= (*score, *non_favorite, title.as_str(), id.as_str())
        })
      {
        continue;
      }
      if valid_path(path, settings, &configured, &system) {
        batch.push(entry);
      }
      if batch.len() == 100 {
        best.append(&mut batch);
        *best = search::rank(best, query, category, settings);
        weakest = weakest_result(best, settings, &normalized);
      }
    }
    best.append(&mut batch);
    *best = search::rank(best, query, category, settings);
    Ok(())
  };
  if normalized.is_empty() {
    collect(
      &mut best,
      "SELECT path,title,description FROM files ORDER BY title,path",
      &[],
      false,
      true,
    )
    .map_err(string_error)?;
    return Ok(best);
  }
  if !has_file_favorites && let Some(end) = prefix_end(&normalized) {
    collect(
      &mut best,
      "SELECT path,title,description FROM files WHERE title >= ?1 AND title < ?2 ORDER BY title,path",
      &[&normalized, &end], false, true,
    ).map_err(string_error)?;
    if best.len() == 100
      && best
        .last()
        .is_some_and(|entry| search::score(entry, &normalized).is_some_and(|score| score <= 1))
    {
      return Ok(best);
    }
  }
  let can_have_many_title_matches = || -> rusqlite::Result<bool> {
    if terms.is_empty() {
      return Ok(true);
    }
    db.query_row(
      "SELECT count(*) FROM (SELECT rowid FROM file_terms WHERE file_terms MATCH ?1 LIMIT 100)",
      [&terms],
      |row| Ok(row.get::<_, i64>(0)? == 100),
    )
  };
  if !has_file_favorites
    && !normalized.is_empty()
    && !normalized.contains(' ')
    && can_have_many_title_matches().map_err(string_error)?
  {
    // A common word can occur in nearly every trigram hit. Read the best
    // title matches in alphabetical order before considering weaker hits.
    for (sql, maximum_score) in [
      (
        "SELECT path,title,description FROM files
        WHERE instr(' ' || title || ' ', ' ' || ?1 || ' ') > 0 ORDER BY title,path",
        2,
      ),
      (
        "SELECT path,title,description FROM files
        WHERE instr(title, ?1) > 0 ORDER BY title,path",
        3,
      ),
    ] {
      collect(&mut best, sql, &[&normalized], false, true).map_err(string_error)?;
      if best.len() == 100
        && best.last().is_some_and(|entry| {
          search::score(entry, &normalized).is_some_and(|score| score <= maximum_score)
        })
      {
        return Ok(best);
      }
    }
  }
  if !terms.is_empty() {
    collect(&mut best, "SELECT path,files.title,files.description FROM file_terms JOIN files ON files.rowid=file_terms.rowid WHERE file_terms MATCH ?1", &[&terms], false, false).map_err(string_error)?;
  }
  if terms.is_empty() {
    collect(
      &mut best,
      "SELECT path,title,description FROM files",
      &[],
      false,
      false,
    )
    .map_err(string_error)?;
  } else if best.len() < 100
    || best
      .last()
      .is_some_and(|entry| search::score(entry, &normalized) == Some(6))
  {
    // The trigram pass already considered every stronger match.
    let sql = if has_file_favorites {
      "SELECT path,title FROM files"
    } else {
      "SELECT path,title FROM files ORDER BY title,path"
    };
    collect(&mut best, sql, &[], true, !has_file_favorites).map_err(string_error)?;
  }

  Ok(best)
}

fn prefix_end(value: &str) -> Option<String> {
  for (offset, character) in value.char_indices().rev() {
    let codepoint = u32::from(character);
    let successor = if codepoint == 0xD7FF {
      0xE000
    } else {
      codepoint + 1
    };
    if let Some(next) = char::from_u32(successor) {
      let mut upper = value[..offset].to_owned();
      upper.push(next);
      return Some(upper);
    }
  }
  None
}

fn weakest_result(
  best: &[Entry],
  settings: &Settings,
  query: &str,
) -> Option<(u8, bool, String, String)> {
  if best.len() < 100 {
    return None;
  }
  let entry = best.last()?;
  Some((
    search::score(entry, query)?,
    !settings.favorites.contains(&entry.id),
    search::normalize(&entry.title),
    entry.id.clone(),
  ))
}

fn recent_with(
  settings: &Settings,
  home: Option<&Path>,
  roots: &[PathBuf],
  system: &[PathBuf],
) -> Vec<PathBuf> {
  let Some(data) = env::var_os("XDG_DATA_HOME")
    .map(PathBuf::from)
    .or_else(|| home.map(|home| home.join(".local/share")))
    .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
  else {
    return Vec::new();
  };
  recent_bookmarks(&data.join("recently-used.xbel"))
    .into_iter()
    .filter(|path| valid_path(path, settings, roots, system))
    .collect()
}

/// The parsed bookmark list of one `recently-used.xbel`, with the file
/// metadata it was read from.
struct RecentBookmarks {
  source: PathBuf,
  modified: Option<std::time::SystemTime>,
  length: u64,
  paths: Vec<PathBuf>,
}

/// Local paths listed in `recently-used.xbel`, in file order. The file is
/// parsed again only when its modification time or size changes, because a
/// search runs on every typed character.
fn recent_bookmarks(source: &Path) -> Vec<PathBuf> {
  static CACHE: std::sync::Mutex<Option<RecentBookmarks>> = std::sync::Mutex::new(None);
  let Ok(metadata) = fs::metadata(source) else {
    return Vec::new();
  };
  let modified = metadata.modified().ok();
  let length = metadata.len();
  let mut cache = CACHE
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner);
  if let Some(cached) = cache.as_ref()
    && cached.source == source
    && cached.modified.is_some()
    && cached.modified == modified
    && cached.length == length
  {
    return cached.paths.clone();
  }
  let Ok(contents) = fs::read(source) else {
    return Vec::new();
  };
  let paths = parse_bookmarks(&contents);
  *cache = Some(RecentBookmarks {
    source: source.to_path_buf(),
    modified,
    length,
    paths: paths.clone(),
  });
  paths
}

fn parse_bookmarks(contents: &[u8]) -> Vec<PathBuf> {
  let mut reader = quick_xml::Reader::from_reader(contents);
  let mut paths = Vec::new();
  loop {
    match reader.read_event() {
      Ok(quick_xml::events::Event::Start(event)) if event.name().as_ref() == b"bookmark" => {
        for attribute in event
          .attributes()
          .flatten()
          .filter(|attribute| attribute.key.as_ref() == b"href")
        {
          if let Ok(value) = attribute
            .decoded_and_normalized_value(quick_xml::XmlVersion::default(), reader.decoder())
            && let Ok(url) = url::Url::parse(&value)
            && let Ok(path) = url.to_file_path()
          {
            paths.push(path);
          }
        }
      }
      Ok(quick_xml::events::Event::Eof) | Err(_) => break,
      _ => {}
    }
  }
  paths
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn snapshot_covers_more_than_ten_thousand_paths() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path().join("documents");
    fs::create_dir(&root).unwrap();
    for index in 0..10_010 {
      fs::write(root.join(format!("document-{index:05}.txt")), "").unwrap();
    }
    for directory in ["node_modules", ".hidden", "excluded"] {
      fs::create_dir(root.join(directory)).unwrap();
      fs::write(root.join(directory).join("ignored.txt"), "").unwrap();
    }
    std::os::unix::fs::symlink(root.join("document-00000.txt"), root.join("link.txt")).unwrap();
    let settings = Settings {
      roots: vec![root.clone()],
      exclusions: vec![root.join("excluded")],
      ..Settings::default()
    };
    let path = temporary.path().join("index.sqlite3");
    build_snapshot(&path, &settings, "fixture", &AtomicBool::new(false)).unwrap();
    let db = open_index(&path).unwrap();
    let count = db
      .query_row("SELECT file_count FROM snapshot", [], |row| {
        row.get::<_, i64>(0)
      })
      .unwrap();
    assert_eq!(count, 10_010);
    let matches = db
      .query_row(
        "SELECT count(*) FROM file_terms WHERE file_terms MATCH '10009'",
        [],
        |row| row.get::<_, i64>(0),
      )
      .unwrap();
    assert_eq!(matches, 1);
  }

  #[test]
  fn recent_bookmarks_follow_changes_to_the_bookmark_file() {
    let temporary = tempfile::tempdir().unwrap();
    let source = temporary.path().join("recently-used.xbel");
    let bookmark = |href: &str| {
      format!("<?xml version=\"1.0\"?><xbel><bookmark href=\"{href}\"></bookmark></xbel>")
    };
    fs::write(&source, bookmark("file:///tmp/first.txt")).unwrap();
    assert_eq!(recent_bookmarks(&source), [PathBuf::from("/tmp/first.txt")]);
    fs::write(&source, bookmark("file:///tmp/second-file.txt")).unwrap();
    assert_eq!(
      recent_bookmarks(&source),
      [PathBuf::from("/tmp/second-file.txt")]
    );
    fs::remove_file(&source).unwrap();
    assert!(recent_bookmarks(&source).is_empty());
  }
}
