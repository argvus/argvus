//! Local universal search. Preferences live in argvus-config; indexes are derived.
mod engine;
mod files;
mod providers;
pub mod search;
pub mod settings;
mod usage;

pub use engine::run_command;

/// Clears derived data and pauses indexing until explicitly resumed.
pub fn clear_index() -> Result<(), String> {
  let mut settings = settings::Settings::load()?;
  let previous = settings.clone();
  settings.index_paused = true;
  settings.save_changes(&previous)?;
  files::clear()
}

/// Count and timestamp from the rebuildable cache, for the settings page.
pub fn index_status() -> (usize, u64) {
  files::status()
}

/// Rebuilds the name cache on the caller's background worker.
pub fn rebuild_index() -> Result<(), String> {
  let settings = settings::Settings::load()?;
  files::rebuild(&settings, true, &std::sync::atomic::AtomicBool::new(false))
}

/// Removes the local application usage history used by search ranking.
pub fn clear_usage_history() -> Result<(), String> {
  usage::clear()
}
