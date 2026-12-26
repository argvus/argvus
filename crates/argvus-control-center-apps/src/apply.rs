//! Default-application persistence of the Default applications page.
//! nudge the running Argvus session to re-read the state.

use std::path::Path;
use std::process::Stdio;

use crate::catalog::{Category, find_app};
use crate::detect::{self, DesktopFile};
use argvus_control_center_core::{
  files::{read_or_empty, write_atomic},
  i18n::label,
  paths,
};

/// What `apply` did, so the CLI/GUI can report useful feedback.
#[derive(Debug, Default)]
pub struct ApplyReport {
  /// `.desktop` id used for XDG/MIME registration (if any).
  pub desktop_id: Option<String>,
  /// `mimeapps.list` was updated (path).
  pub mimeapps_updated: Option<std::path::PathBuf>,
  /// `xdg-settings set default-web-browser` attempted (browser only).
  pub xdg_settings: bool,
  /// `hyprctl reload` requested so Argvus re-reads the state.
  pub hyprctl_reloaded: bool,
  /// Notification posted to the session.
  pub notified: bool,
}

/// Entry point: persist + apply a category value.
///
/// `desktops` is the desktop-file index (used to resolve a `.desktop` id when
/// the catalog does not ship one for the picked binary).
pub fn apply(cat: Category, binary: &str, desktops: &[DesktopFile]) -> Result<ApplyReport, String> {
  let mut report = ApplyReport::default();

  let desktop_id = resolve_desktop_id(cat, binary, desktops);

  if cat.uses_xdg() {
    let Some(id) = &desktop_id else {
      return Err(format!(
        "cannot apply {}: no .desktop id known for '{binary}'",
        cat.key()
      ));
    };
    report.desktop_id = Some(id.clone());

    let associations: Vec<(String, String)> = associated_mimes(cat, id, desktops)
      .into_iter()
      .map(|mime| (mime.to_string(), id.clone()))
      .collect();

    let path = paths::mimeapps_list();
    // Before anything changes: `xdg-settings` edits the same file.
    read_mimeapps(&path)?;
    if cat == Category::Browser {
      report.xdg_settings = run_xdg_settings(id);
    }
    report.mimeapps_updated = update_mimeapps(&path, &associations)?.then_some(path);
  }

  report.hyprctl_reloaded = refresh_argvus();
  let category_label = match cat {
    Category::Terminal => "control_center.terminal",
    Category::FileManager => "control_center.file_manager",
    Category::TextEditor => "control_center.text_editor",
    Category::TerminalEditor => "control_center.terminal_editor",
    Category::Browser => "control_center.browser",
    Category::ImageViewer => "control_center.image_viewer",
    Category::PdfViewer => "control_center.pdf_viewer",
    Category::VideoPlayer => "control_center.video_player",
    Category::AudioPlayer => "control_center.audio_player",
    Category::Archive => "control_center.archive",
    Category::Launcher => "control_center.launcher",
  };
  report.notified = notify_user(&format!("{} → {binary}", label(category_label)));

  Ok(report)
}

/// The types of the category that the application takes over.
///
/// A viewer only gets the types it says it opens, so a DjVu document or a raw
/// photo stays with the application that reads it. Some viewers declare none of
/// them, because their plugins do; those get the whole category.
fn associated_mimes(cat: Category, id: &str, desktops: &[DesktopFile]) -> Vec<&'static str> {
  let all = cat.mimes();
  let desktop = desktops.iter().find(|desktop| desktop.id == id);
  if let (Category::ImageViewer | Category::PdfViewer, Some(desktop)) = (cat, desktop) {
    let declared: Vec<_> = all
      .iter()
      .copied()
      .filter(|mime| desktop.mimes.iter().any(|known| known == mime))
      .collect();
    if !declared.is_empty() {
      return declared;
    }
  }
  all.to_vec()
}

/// `xdg-settings set default-web-browser <desktop-id>`.
fn run_xdg_settings(desktop_id: &str) -> bool {
  if !detect::command_exists("xdg-settings") {
    return false;
  }
  argvus_control_center_core::process::command("xdg-settings")
    .args(["set", "default-web-browser", desktop_id])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .status()
    .map(|s| s.success())
    .unwrap_or(false)
}

fn resolve_desktop_id(cat: Category, binary: &str, desktops: &[DesktopFile]) -> Option<String> {
  // Prefer the desktop file actually installed on this system, then fall back
  // to the catalog. Distros may ship a different id than upstream examples.
  let detected_id = detect::desktop_id_for_binary(binary, desktops);
  let catalog_id = find_app(cat, binary)
    .filter(|a| !a.desktop_id.is_empty())
    .map(|a| a.desktop_id.to_string());

  detected_id.or(catalog_id)
}

/// Merge `(mime, desktop_id)` associations into the user `mimeapps.list`.
///
/// Returns whether the file changed.
fn update_mimeapps(path: &Path, associations: &[(String, String)]) -> Result<bool, String> {
  let existing = read_mimeapps(path)?;
  let updated = update_default_applications(&existing, associations);
  if updated == existing {
    return Ok(false);
  }
  write_atomic(path, updated).map_err(|error| format!("{}: {error}", path.display()))?;
  Ok(true)
}

fn read_mimeapps(path: &Path) -> Result<String, String> {
  read_or_empty(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// Pure function updating the `[Default Applications]` section of a
/// `mimeapps.list` content string. Existing entries for the same mime types are
/// replaced in place; other sections are preserved verbatim.
pub fn update_default_applications(content: &str, associations: &[(String, String)]) -> String {
  const HEADER: &str = "[Default Applications]";

  let mut lines: Vec<String> = content.lines().map(str::to_string).collect();

  // Locate the header and the end of its section.
  let mut header_idx: Option<usize> = None;
  let mut section_end = lines.len();
  let mut cur = String::new();
  for (i, l) in lines.iter().enumerate() {
    let t = l.trim();
    if t.starts_with('[') {
      if cur == HEADER {
        section_end = i;
        break;
      }
      cur = t.to_string();
      if t == HEADER {
        header_idx = Some(i);
      }
    }
  }

  // Keep pre-existing lines inside the section that we do not override.
  let mut keep: Vec<String> = Vec::new();
  if let Some(h) = header_idx {
    for l in lines.iter().take(section_end).skip(h + 1) {
      let replaced = l
        .split_once('=')
        .is_some_and(|(m, _)| associations.iter().any(|(a, _)| a == m.trim()));
      if !replaced {
        keep.push(l.clone());
      }
    }
  }

  // Assemble the new section block.
  let mut block: Vec<String> = Vec::new();
  block.push(HEADER.to_string());
  block.extend(keep);
  for (mime, id) in associations {
    let already = block.iter().any(|l| {
      l.split_once('=')
        .is_some_and(|(k, _)| k.trim() == mime.as_str())
    });
    if !already {
      block.push(format!("{mime}={id};"));
    }
  }

  match header_idx {
    Some(h) => {
      lines.splice(h..section_end, block);
    }
    None => {
      lines.push(HEADER.to_string());
      block.iter().skip(1).for_each(|l| lines.push(l.clone()));
    }
  }

  lines.join("\n") + "\n"
}

/// Tell the running Argvus session to re-read the defaults state.
///
/// Hyprland reloads `hyprland.lua` (terminal/file manager/launcher/browser
/// bindings). Consumer shell scripts read the state lazily on each run, so
/// they always see the newest values without an explicit callback.
pub fn refresh_argvus() -> bool {
  if !detect::command_exists("hyprctl") {
    return false;
  }
  argvus_control_center_core::process::command("hyprctl")
    .args(["reload"])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .status()
    .map(|s| s.success())
    .unwrap_or(false)
}

/// A user-facing notification about the change (best effort).
fn notify_user(body: &str) -> bool {
  if !detect::command_exists("notify-send") {
    return false;
  }
  argvus_control_center_core::process::command("notify-send")
    .args([
      "-a",
      "ARGVUS",
      "-i",
      "preferences-desktop-default-applications",
    ])
    .args(["Default Programs", body])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .status()
    .map(|s| s.success())
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn assoc(mime: &str, id: &str) -> (String, String) {
    (mime.to_string(), id.to_string())
  }

  #[test]
  fn adds_section_when_missing() {
    let input = "# comment\nsome=thing\n";
    let result = update_default_applications(input, &[assoc("application/pdf", "x.desktop")]);
    assert!(result.contains("[Default Applications]"));
    assert!(result.contains("application/pdf=x.desktop;"));
    assert!(result.contains("some=thing"));
  }

  #[test]
  fn replaces_existing_entry() {
    let input =
      "[Default Applications]\napplication/pdf=old.desktop;\n\n[Added Associations]\nfoo=bar\n";
    let result = update_default_applications(input, &[assoc("application/pdf", "new.desktop")]);
    assert!(result.contains("application/pdf=new.desktop;"));
    assert!(!result.contains("old.desktop"));
    assert!(result.contains("[Added Associations]"));
    assert!(result.contains("foo=bar"));
  }

  #[test]
  fn one_section_per_mime() {
    let input = "[Default Applications]\n";
    let result = update_default_applications(
      input,
      &[
        assoc("video/mp4", "player.desktop"),
        assoc("audio/mpeg", "player.desktop"),
      ],
    );
    assert_eq!(result.matches("player.desktop").count(), 2);
  }

  #[test]
  fn preserves_other_sections() {
    let input =
      "[Default Applications]\naudio/mpeg=old.desktop;\n\n[Removed Associations]\nx=kill;\n";
    let result = update_default_applications(input, &[assoc("audio/mpeg", "new.desktop")]);
    assert!(result.contains("audio/mpeg=new.desktop;"));
    assert!(result.contains("[Removed Associations]\nx=kill;"));
  }

  #[test]
  fn noop_when_unchanged() {
    let input = "[Default Applications]\ntext/plain=e.desktop;\n";
    let result = update_default_applications(input, &[assoc("text/plain", "e.desktop")]);
    assert_eq!(trimmable(&result), trimmable(input));
  }

  #[test]
  fn an_unreadable_mimeapps_list_is_never_rewritten() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("mimeapps.list");
    let original = b"[Added Associations]\nfoo/bar=caf\xe9.desktop;\n";
    std::fs::write(&path, original).unwrap();
    assert!(update_mimeapps(&path, &[assoc("application/pdf", "x.desktop")]).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), original);
  }

  #[test]
  fn a_missing_mimeapps_list_is_created_and_then_left_alone() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("new/mimeapps.list");
    let associations = [assoc("application/pdf", "x.desktop")];
    assert_eq!(update_mimeapps(&path, &associations), Ok(true));
    assert!(
      std::fs::read_to_string(&path)
        .unwrap()
        .contains("application/pdf=x.desktop;")
    );
    assert_eq!(update_mimeapps(&path, &associations), Ok(false));
  }

  #[test]
  fn installed_desktop_id_wins_over_catalog() {
    let desktops = vec![DesktopFile {
      id: "org.example.Ristretto.desktop".to_string(),
      name: "Ristretto".to_string(),
      exec_binary: Some("ristretto".to_string()),
      mimes: Vec::new(),
    }];

    assert_eq!(
      resolve_desktop_id(Category::ImageViewer, "ristretto", &desktops).as_deref(),
      Some("org.example.Ristretto.desktop")
    );
  }

  fn trimmable(s: &str) -> String {
    s.lines().map(str::trim_end).collect::<Vec<_>>().join("\n")
  }

  #[test]
  fn a_viewer_only_takes_the_types_it_opens() {
    let desktop = |id: &str, mimes: &[&str]| DesktopFile {
      id: id.into(),
      name: id.into(),
      exec_binary: None,
      mimes: mimes.iter().map(|&mime| mime.into()).collect(),
    };
    let desktops = [
      desktop("viewer.desktop", &["image/png", "application/pdf"]),
      desktop("plugins.desktop", &["application/x-archive"]),
    ];
    let mimes = |cat, id| associated_mimes(cat, id, &desktops);
    assert_eq!(
      mimes(Category::PdfViewer, "viewer.desktop"),
      ["application/pdf"]
    );
    assert_eq!(
      mimes(Category::ImageViewer, "viewer.desktop"),
      ["image/png"]
    );
    for id in ["plugins.desktop", "unknown.desktop"] {
      assert_eq!(
        mimes(Category::PdfViewer, id),
        Category::PdfViewer.mimes(),
        "{id}"
      );
    }
    // Other categories are not narrowed.
    assert_eq!(
      mimes(Category::VideoPlayer, "viewer.desktop"),
      Category::VideoPlayer.mimes()
    );
  }
}
