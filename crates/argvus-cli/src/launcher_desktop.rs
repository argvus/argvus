//! Resolve desktop labels without changing the locale inherited by launched apps.
use argvus_launcher_core::search::{Action, Entry};
use gtk::glib;
use std::{
  collections::HashMap,
  path::{Path, PathBuf},
};

pub(crate) fn localize(entries: &mut [Entry], locale: &str) {
  let locale = locale.replace('-', "_");
  let mut desktop_files = HashMap::new();
  for root in std::iter::once(glib::user_data_dir()).chain(glib::system_data_dirs()) {
    let applications = root.join("applications");
    collect_desktop_files(&applications, &applications, &mut desktop_files);
  }
  for entry in entries {
    let Action::Application(id) = &entry.action else {
      continue;
    };
    // Quickshell omits the extension, while GIO includes it.
    let desktop_id = if id.ends_with(".desktop") {
      id.clone()
    } else {
      format!("{id}.desktop")
    };
    let Some(path) = desktop_files.get(&desktop_id) else {
      continue;
    };
    let key_file = glib::KeyFile::new();
    if key_file
      .load_from_file(path, glib::KeyFileFlags::KEEP_TRANSLATIONS)
      .is_ok()
    {
      apply_labels(entry, &key_file, &locale);
    }
  }
}

// Desktop IDs flatten paths beneath applications/, with user data taking priority.
fn collect_desktop_files(root: &Path, directory: &Path, files: &mut HashMap<String, PathBuf>) {
  let Ok(children) = std::fs::read_dir(directory) else {
    return;
  };
  let mut subdirectories = Vec::new();
  for child in children.flatten() {
    let path = child.path();
    if child.file_type().is_ok_and(|kind| kind.is_dir()) {
      subdirectories.push(path);
    } else if path
      .extension()
      .is_some_and(|extension| extension == "desktop")
      && let Ok(relative) = path.strip_prefix(root)
      && let Some(relative) = relative.to_str()
    {
      files.entry(relative.replace('/', "-")).or_insert(path);
    }
  }
  subdirectories.sort();
  for subdirectory in subdirectories {
    collect_desktop_files(root, &subdirectory, files);
  }
}

fn apply_labels(entry: &mut Entry, key_file: &glib::KeyFile, locale: &str) {
  let label = |key| {
    key_file
      .locale_string("Desktop Entry", key, Some(locale))
      .ok()
      .filter(|value| !value.is_empty())
      .map(|value| value.to_string())
  };
  if let Some(title) = label("Name") {
    entry.title = title;
  }
  entry.description = label("Comment")
    .or_else(|| label("GenericName"))
    .unwrap_or_default();
  entry.keywords = key_file
    .locale_string_list("Desktop Entry", "Keywords", Some(locale))
    .map(|values| values.iter().map(ToString::to_string).collect())
    .unwrap_or_default();
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn labels_follow_locale_in_both_directions() {
    let key_file = glib::KeyFile::new();
    key_file
      .load_from_data(
        "[Desktop Entry]\nName=Files\nName[pt]=Arquivos\nComment=Browse files\nComment[pt_BR]=Procurar arquivos\n",
        glib::KeyFileFlags::KEEP_TRANSLATIONS,
      )
      .unwrap();
    let mut entry = Entry {
      id: "app:files.desktop".into(),
      title: "Arquivos".into(),
      description: "Procurar arquivos".into(),
      category: "applications".into(),
      icon: "folder".into(),
      keywords: Vec::new(),
      is_active: false,
      usage_id: String::new(),
      action: Action::Application("files.desktop".into()),
    };
    for (locale, title, description) in [
      ("en_US", "Files", "Browse files"),
      ("pt_BR", "Arquivos", "Procurar arquivos"),
      ("en_US", "Files", "Browse files"),
      ("fr_FR", "Files", "Browse files"),
    ] {
      apply_labels(&mut entry, &key_file, locale);
      assert_eq!(entry.title, title);
      assert_eq!(entry.description, description);
      assert_eq!(entry.action, Action::Application("files.desktop".into()));
    }
  }
}
