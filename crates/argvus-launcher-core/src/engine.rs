//! JSON-lines session. Input, provider refresh and activation never block QML.
use crate::{
  files, providers,
  search::{self, Action, Entry},
  settings::{SOURCES, Settings},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
  collections::BTreeMap,
  io::{self, BufRead, Write},
  os::unix::fs::MetadataExt,
  process::ExitCode,
  sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc,
  },
  thread::JoinHandle,
  time::{Duration, Instant},
};

const CHECK_INTERVAL: Duration = Duration::from_secs(2);
const REFRESH_INTERVAL: Duration = Duration::from_secs(30);

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct Request {
  op: String,
  sequence: u64,
  query: String,
  category: String,
  entries: Vec<Entry>,
  id: String,
}
enum Message {
  Request(Request),
  Provider(String, Vec<Entry>),
  Failure(String, String),
  Done,
  IndexDone(Result<(), String>),
  FileResults(u64, Result<Vec<Entry>, String>),
  Activated(Result<(), String>),
  CategoryNotSaved(String),
  End,
}

fn emit(value: Value) {
  println!("{value}");
  let _ = io::stdout().flush();
}
fn response(sequence: u64, entries: &[Entry], error: Option<String>) {
  emit(json!({"event":"results","sequence":sequence,"entries":entries,"error":error}));
}

fn ready(settings: &Settings, language: argvus_i18n::Lang) {
  emit(json!({
    "event": "ready",
    "suspend": true,
    "settings": settings,
    "locale": language.locale(),
    "rtl": language.direction() == argvus_i18n::TextDirection::RightToLeft,
  }));
}

fn refresh_builtin(sources: &mut BTreeMap<String, Vec<Entry>>, language: argvus_i18n::Lang) {
  sources.remove("actions");
  sources.remove("help");
  for entry in providers::builtin(language) {
    sources
      .entry(entry.category.clone())
      .or_default()
      .push(entry);
  }
}

fn refresh(sender: mpsc::Sender<Message>, settings: Settings, stop: Arc<AtomicBool>) {
  std::thread::spawn(move || {
    for source in ["settings", "projects", "ssh"] {
      if stop.load(Ordering::Relaxed) {
        break;
      }
      let result =
        if !(settings.enabled(source) || source == "settings" && settings.enabled("help")) {
          Ok(Vec::new())
        } else {
          match source {
            "settings" => providers::settings(),
            "projects" => providers::projects(),
            _ => providers::ssh(),
          }
        };
      let message = match result {
        Ok(entries) => Message::Provider(source.into(), entries),
        Err(error) => Message::Failure(source.into(), error),
      };
      if sender.send(message).is_err() {
        return;
      }
    }
    let _ = sender.send(Message::Done);
  });
}

/// Saves the selected category on its own thread. A save rewrites and syncs the
/// whole configuration, which takes far longer than a search, so the search of
/// the new category must not wait for it.
struct CategorySaver {
  categories: Option<mpsc::Sender<String>>,
  unsaved: Arc<AtomicUsize>,
  worker: Option<JoinHandle<()>>,
}

impl CategorySaver {
  fn start(
    save: impl Fn(&str) -> Result<(), String> + Send + 'static,
    failed: impl Fn(String) + Send + 'static,
  ) -> Self {
    let (categories, pending) = mpsc::channel::<String>();
    let unsaved = Arc::new(AtomicUsize::new(0));
    let remaining = Arc::clone(&unsaved);
    let worker = std::thread::spawn(move || {
      while let Ok(mut category) = pending.recv() {
        let mut received = 1;
        // Only the last of several quick changes is worth a write.
        while let Ok(newer) = pending.try_recv() {
          category = newer;
          received += 1;
        }
        if let Err(error) = save(&category) {
          failed(error);
        }
        remaining.fetch_sub(received, Ordering::Release);
      }
    });
    Self {
      categories: Some(categories),
      unsaved,
      worker: Some(worker),
    }
  }

  fn save(&self, category: String) {
    if let Some(categories) = &self.categories {
      self.unsaved.fetch_add(1, Ordering::Relaxed);
      let _ = categories.send(category);
    }
  }

  /// Loads the stored settings. A category still being saved is newer than the
  /// stored one, so it stays.
  fn load_settings(&self, current: &Settings) -> Result<Settings, String> {
    let unsaved = self.unsaved.load(Ordering::Acquire) > 0;
    let mut settings = Settings::load()?;
    if unsaved {
      settings
        .selected_category
        .clone_from(&current.selected_category);
    }
    Ok(settings)
  }
}

impl Drop for CategorySaver {
  /// Waits for the pending save, so closing the launcher keeps the category.
  fn drop(&mut self) {
    self.categories = None;
    if let Some(worker) = self.worker.take() {
      let _ = worker.join();
    }
  }
}

/// Runs the launcher engine with the host's desktop metadata resolver.
pub fn run_command(arguments: Vec<String>, localize: fn(&mut [Entry], &str)) -> ExitCode {
  if arguments.first().map(String::as_str) != Some("serve") {
    eprintln!("usage: argvus launcher-engine serve");
    return ExitCode::FAILURE;
  }
  match serve(localize) {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      eprintln!("launcher engine: {error}");
      ExitCode::FAILURE
    }
  }
}

fn serve(localize: fn(&mut [Entry], &str)) -> Result<(), String> {
  let executable_path = std::env::current_exe().ok();
  let running_executable = std::fs::metadata("/proc/self/exe").ok();
  let mut settings = Settings::load()?;
  let (sender, receiver) = mpsc::channel();
  let input = sender.clone();
  let failures = sender.clone();
  let category_saver = CategorySaver::start(Settings::save_selected_category, move |error| {
    let _ = failures.send(Message::CategoryNotSaved(error));
  });
  std::thread::spawn(move || {
    for line in io::stdin().lock().lines() {
      let Ok(line) = line else {
        break;
      };
      if line.len() > 4 * 1024 * 1024 {
        continue;
      }
      match serde_json::from_str(&line) {
        Ok(request) => {
          if input.send(Message::Request(request)).is_err() {
            return;
          }
        }
        Err(error) => {
          let _ = input.send(Message::Failure("protocol".into(), error.to_string()));
        }
      }
    }
    let _ = input.send(Message::End);
  });
  let mut sources: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
  let mut raw_applications = Vec::new();
  let mut language = providers::language();
  refresh_builtin(&mut sources, language);
  let mut active_stop = Arc::new(AtomicBool::new(false));
  let mut busy = false;
  let mut pending = true;
  let mut suspended = false;
  let mut index_busy = false;
  let mut index_stop = Arc::new(AtomicBool::new(false));
  let mut force_index = false;
  let mut index_checked = None::<Instant>;
  let mut index_identity = files::identity();
  let mut search_busy = false;
  let mut search_pending = false;
  let mut search_generation = 0;
  let mut search_stop = Arc::new(AtomicBool::new(false));
  let mut file_results = Vec::new();
  let mut recent_order = crate::usage::recent_order().unwrap_or_default();
  let mut last = Instant::now();
  // `None` asks for the update and language check on the next turn: a resumed
  // engine may have slept through a package upgrade or a language change.
  let mut checked = Some(Instant::now());
  let mut current = Request::default();
  let mut devices: Option<Vec<Entry>> = None;
  let mut visible: Vec<Entry> = Vec::new();
  let mut reported_sequence = None;
  ready(&settings, language);
  loop {
    if !suspended && checked.is_none_or(|checked| checked.elapsed() > CHECK_INTERVAL) {
      // Pacman replaces the executable while the old process is still running.
      // Wait for the replacement to exist before asking Quickshell to restart us.
      if let (Some(path), Some(running)) = (&executable_path, &running_executable)
        && let Ok(installed) = std::fs::metadata(path)
        && (running.dev(), running.ino()) != (installed.dev(), installed.ino())
      {
        active_stop.store(true, Ordering::Relaxed);
        break;
      }
      if !suspended && index_identity != files::identity() {
        index_identity = files::identity();
        index_checked = None;
        search_generation += 1;
        search_stop.store(true, Ordering::Relaxed);
        search_pending = true;
      }
      checked = Some(Instant::now());
      let next_language = providers::language();
      if next_language != language {
        language = next_language;
        active_stop.store(true, Ordering::Relaxed);
        pending = true;
        sources.remove("settings");
        sources.remove("ssh");
        let mut applications = raw_applications.clone();
        localize(&mut applications, &language.locale());
        sources.insert("applications".into(), applications);
        refresh_builtin(&mut sources, language);
        ready(&settings, language);
      }
    }
    // Provider commands start only after the first answer of an opening, so
    // they do not compete with the first frame for the CPU.
    if !suspended
      && !busy
      && reported_sequence.is_some()
      && (pending || last.elapsed() > REFRESH_INTERVAL)
    {
      active_stop = Arc::new(AtomicBool::new(false));
      refresh(sender.clone(), settings.clone(), Arc::clone(&active_stop));
      pending = false;
      busy = true;
      last = Instant::now();
    }
    let needs_files = !suspended
      && devices.is_none()
      && current.op == "query"
      && settings.enabled("files")
      && (current.category == "files"
        || (current.category.is_empty()
          && (!current.query.trim().is_empty()
            || settings.favorites.iter().any(|id| id.starts_with("file:")))));
    if !index_busy
      && files::eligible(&settings)
      && (force_index
        || needs_files
          && index_checked.is_none_or(|checked| checked.elapsed() >= Duration::from_secs(900)))
    {
      index_checked = Some(Instant::now());
      if force_index || files::stale(&settings) {
        let worker_settings = settings.clone();
        let tx = sender.clone();
        let force = std::mem::take(&mut force_index);
        index_busy = true;
        index_stop = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&index_stop);
        std::thread::spawn(move || {
          let result = files::rebuild(&worker_settings, force, &stop);
          let _ = tx.send(Message::IndexDone(result));
        });
      }
    }
    if !search_busy && search_pending {
      search_pending = false;
      if needs_files {
        search_busy = true;
        search_stop = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&search_stop);
        let worker_settings = settings.clone();
        let request = current.clone();
        let tx = sender.clone();
        let generation = search_generation;
        std::thread::spawn(move || {
          let results =
            files::search_files(&worker_settings, &request.query, &request.category, &stop);
          let _ = tx.send(Message::FileResults(generation, results));
        });
      }
    }
    // A suspended engine stays resident for the next opening and sleeps until
    // a message arrives; the periodic checks only matter while it is visible.
    let message = if suspended {
      match receiver.recv() {
        Ok(message) => message,
        Err(_) => break,
      }
    } else {
      match receiver.recv_timeout(Duration::from_millis(100)) {
        Ok(message) => message,
        Err(mpsc::RecvTimeoutError::Timeout) => continue,
        Err(_) => break,
      }
    };
    let mut redraw = current.op == "query" && !suspended;
    match message {
      Message::End => {
        index_stop.store(true, Ordering::Relaxed);
        active_stop.store(true, Ordering::Relaxed);
        break;
      }
      Message::Done => {
        busy = false;
        redraw = false;
      }
      Message::IndexDone(result) => {
        index_busy = false;
        index_identity = files::identity();
        if index_stop.load(Ordering::Relaxed) {
          index_checked = None;
        }
        if let Err(error) = result {
          eprintln!("launcher file index: {error}");
        }
        search_generation += 1;
        search_stop.store(true, Ordering::Relaxed);
        search_pending = needs_files;
        redraw = false;
      }
      Message::FileResults(generation, result) => {
        search_busy = false;
        if generation == search_generation && needs_files {
          match result {
            Ok(entries) => file_results = entries,
            Err(error) => eprintln!("launcher file search: {error}"),
          }
        } else {
          redraw = false;
        }
      }
      Message::Failure(source, error) => {
        eprintln!("launcher provider {source}: {error}");
        if source != "protocol" {
          sources.remove(&source);
        }
        emit(
          json!({"event":"error","source":source,"message":argvus_i18n::tr(providers::language(),"universal.provider_error")}),
        );
      }
      Message::Provider(source, entries) => {
        if !active_stop.load(Ordering::Relaxed) {
          if sources.get(&source) == Some(&entries) {
            redraw = false;
          }
          sources.insert(source, entries);
        } else {
          redraw = false;
        }
      }
      Message::Activated(result) => {
        match result {
          Ok(()) => emit(json!({"event":"close"})),
          Err(error) => {
            eprintln!("launcher action: {error}");
            emit(
              json!({"event":"error","message":argvus_i18n::tr(providers::language(),"universal.action_error")}),
            );
          }
        }
        redraw = false;
      }
      Message::CategoryNotSaved(error) => {
        eprintln!("launcher preferences: {error}");
        emit(
          json!({"event":"error","message":argvus_i18n::tr(providers::language(),"universal.action_error")}),
        );
        redraw = false;
      }
      Message::Request(request) => match request.op.as_str() {
        "select_category" => {
          if request.category.is_empty() || settings.enabled(&request.category) {
            settings.selected_category.clone_from(&request.category);
            category_saver.save(request.category);
            ready(&settings, language);
          }
          // The query of the new category follows.
          redraw = false;
        }
        "query" => {
          if suspended {
            suspended = false;
            checked = None;
          }
          redraw = true;
          current = request;
          file_results.clear();
          search_stop.store(true, Ordering::Relaxed);
          search_generation += 1;
          search_pending = true;
        }
        "suspend" => {
          suspended = true;
          reported_sequence = None;
          current = Request::default();
          active_stop.store(true, Ordering::Relaxed);
          search_stop.store(true, Ordering::Relaxed);
          search_generation += 1;
          file_results.clear();
          visible.clear();
          devices = None;
          redraw = false;
        }
        "clients" => {
          let mut changed = false;
          for source in ["applications", "windows"] {
            let mut entries: Vec<_> = request
              .entries
              .iter()
              .filter(|entry| {
                entry.category == source
                  && matches!(
                    (&entry.action, source),
                    (Action::Application(_), "applications") | (Action::Window(_), "windows")
                  )
              })
              .take(20000)
              .cloned()
              .collect();
            if source == "applications" {
              if entries == raw_applications {
                continue;
              }
              raw_applications.clone_from(&entries);
              localize(&mut entries, &language.locale());
            }
            if sources.get(source) != Some(&entries) {
              sources.insert(source.into(), entries);
              changed = true;
            }
          }
          redraw &= changed;
        }
        "refresh" => {
          let previous = settings;
          settings = category_saver.load_settings(&previous)?;
          let new_order = crate::usage::recent_order().unwrap_or_default();
          let changed = previous != settings || new_order != recent_order;
          recent_order = new_order;
          if files::search_policy_changed(&previous, &settings) {
            index_stop.store(true, Ordering::Relaxed);
            reported_sequence = None;
            file_results.clear();
            visible.retain(|entry| entry.category != "files");
            index_checked = None;
            search_generation += 1;
            search_stop.store(true, Ordering::Relaxed);
            search_pending = true;
          }
          if previous.sources != settings.sources {
            active_stop.store(true, Ordering::Relaxed);
            pending = true;
          }
          if previous != settings {
            ready(&settings, language);
          }
          redraw &= changed;
        }
        "rebuild" => {
          force_index = true;
          redraw = false;
        }
        "clear_index" => {
          index_stop.store(true, Ordering::Relaxed);
          reported_sequence = None;
          crate::clear_index()?;
          settings = category_saver.load_settings(&settings)?;
          file_results.clear();
          visible.retain(|entry| entry.category != "files");
          search_generation += 1;
          search_stop.store(true, Ordering::Relaxed);
          search_pending = true;
          ready(&settings, language);
        }
        "back" => {
          devices = None;
          current.query.clear();
        }
        "configure" => {
          let tx = sender.clone();
          std::thread::spawn(move || {
            let _ = tx.send(Message::Activated(providers::activate(&Action::Configure)));
          });
          redraw = false;
        }
        "favorite" => {
          let previous = settings.clone();
          if settings.favorites.contains(&request.id) {
            settings.favorites.retain(|id| id != &request.id);
          } else if visible.iter().any(|entry| entry.id == request.id) {
            settings.favorites.push(request.id);
          }
          settings.save_changes(&previous)?;
          search_generation += 1;
          search_stop.store(true, Ordering::Relaxed);
          search_pending = true;
          ready(&settings, language);
        }
        "activate" => {
          if let Some(entry) = visible.iter().find(|entry| entry.id == request.id) {
            match &entry.action {
              Action::AudioOutputs => match providers::audio_outputs() {
                Ok(entries) => {
                  devices = Some(entries);
                  current.query.clear();
                  emit(json!({"event":"submenu"}));
                }
                Err(error) => {
                  let _ = sender.send(Message::Failure("audio".into(), error));
                }
              },
              Action::Application(_) => {
                let application_id = match &entry.action {
                  Action::Application(id) => Some(id.as_str()),
                  Action::Window(_) if !entry.usage_id.is_empty() => Some(entry.usage_id.as_str()),
                  _ => None,
                };
                // The frontend launches the application as soon as it reads
                // this event; the durable history write follows it. The
                // environment carries the language saved now, which the
                // long-running frontend did not inherit when the language
                // changed during the session.
                let environment: serde_json::Map<String, serde_json::Value> =
                  argvus_i18n::user_gettext_environment()
                    .into_iter()
                    .map(|(name, value)| (name, value.into()))
                    .collect();
                emit(json!({
                  "event": "activate",
                  "action": entry.action,
                  "environment": environment,
                }));
                if let Some(application_id) = application_id
                  && let Err(error) = crate::usage::record(application_id)
                {
                  eprintln!("launcher usage history: {error}");
                }
                redraw = false;
              }
              Action::Window(_) => {
                let action = entry.action.clone();
                let usage_id = entry.usage_id.clone();
                let tx = sender.clone();
                std::thread::spawn(move || {
                  let result = providers::activate(&action);
                  if result.is_ok()
                    && !usage_id.is_empty()
                    && let Err(error) = crate::usage::record(&usage_id)
                  {
                    eprintln!("launcher usage history: {error}");
                  }
                  let _ = tx.send(Message::Activated(result));
                });
                redraw = false;
              }
              Action::File(path) => {
                let tx = sender.clone();
                let path = path.clone();
                std::thread::spawn(move || {
                  let result = Settings::load().and_then(|effective| {
                    let path = files::validate_activation(&path, &effective)
                      .ok_or("file no longer available in the selected roots")?;
                    providers::open_file(&path)
                  });
                  let _ = tx.send(Message::Activated(result));
                });
                redraw = false;
              }
              action => {
                let action = action.clone();
                let tx = sender.clone();
                std::thread::spawn(move || {
                  let _ = tx.send(Message::Activated(providers::activate(&action)));
                });
                redraw = false;
              }
            }
          } else if request.sequence != 0 {
            emit(json!({
              "event": "error",
              "message": argvus_i18n::tr(language, "universal.action_error"),
            }));
            redraw = false;
          }
        }
        _ => {
          redraw = false;
        }
      },
    }
    // The Files category has no other entries: an answer before its search ends
    // would report that there are no files.
    let awaiting_files = devices.is_none()
      && current.category == "files"
      && settings.enabled("files")
      && (search_busy || search_pending)
      && reported_sequence != Some(current.sequence);
    if redraw && !awaiting_files {
      let previous = std::mem::take(&mut visible);
      if let Some(entries) = &devices {
        let mut device_settings = settings.clone();
        device_settings.sources = SOURCES.iter().map(|s| (*s).into()).collect();
        visible = if current.query.trim().is_empty() {
          entries.clone()
        } else {
          search::rank(entries, &current.query, "actions", &device_settings)
        };
      } else {
        let entries = sources.values().flatten().chain(file_results.iter());
        visible = search::rank_with_recent_order(
          entries,
          &current.query,
          &current.category,
          &settings,
          &recent_order,
        );
      }
      if reported_sequence != Some(current.sequence) || visible != previous {
        response(current.sequence, &visible, None);
        reported_sequence = Some(current.sequence);
      }
    }
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::Mutex;

  #[test]
  fn quick_category_changes_do_not_wait_and_the_last_one_is_saved() {
    let saved = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&saved);
    let (release, blocked) = mpsc::channel::<()>();
    let saver = CategorySaver::start(
      move |category| {
        let _ = blocked.recv();
        log.lock().unwrap().push(category.to_owned());
        Ok(())
      },
      |_| {},
    );
    for category in ["windows", "settings", "actions", "files"] {
      saver.save(category.into());
    }
    assert!(saved.lock().unwrap().is_empty());
    drop(release);
    drop(saver);
    let saved = saved.lock().unwrap();
    assert_eq!(saved.last().map(String::as_str), Some("files"));
    assert!(saved.len() <= 2, "{saved:?}");
  }

  #[test]
  fn a_failed_save_is_reported() {
    let (failed, failures) = mpsc::channel();
    let saver = CategorySaver::start(
      |_| Err("read-only".into()),
      move |error| failed.send(error).unwrap(),
    );
    saver.save("windows".into());
    drop(saver);
    assert_eq!(failures.recv().as_deref(), Ok("read-only"));
  }
}
