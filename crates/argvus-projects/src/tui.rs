//! The terminal interface of the project list.

use crate::messages;
use argvus_i18n::{Lang, tr};
use argvus_projects_core::projects;
use argvus_tui::{
  clipboard, icons,
  search_picker::{self, Action, Entry, Labels, SearchPicker},
};
use std::io;
use std::path::Path;

/// Position of the button that opens the project; the other one copies its path.
const OPEN: usize = 0;

/// Shows the projects on the current terminal and returns the one to open.
/// `None` means that nothing is left to do: the user closed the list or copied
/// a path. With a `prompt`, another tool asked for a path, so the list only
/// offers to choose one.
pub fn choose(paths: &[String], prompt: Option<&str>) -> io::Result<Option<String>> {
  let locale = argvus_i18n::user_locale();
  let picker = picker(paths, prompt, &locale);
  let Some(choice) = search_picker::run(picker)? else {
    return Ok(None);
  };
  let Some(path) = paths.get(choice.entry) else {
    return Ok(None);
  };
  if choice.action == OPEN {
    return Ok(Some(path.clone()));
  }
  if clipboard::copy(path).is_err() {
    messages::report_error(tr(Lang::for_domain(&locale, "clipboard"), "error.copy"));
  }
  Ok(None)
}

fn picker(paths: &[String], prompt: Option<&str>, locale: &str) -> SearchPicker {
  let lang = Lang::for_domain(locale, "launcher");
  let text = |key| tr(lang, key).to_owned();
  let entries = paths
    .iter()
    .enumerate()
    .map(|(index, path)| {
      let directory = Path::new(path);
      let mut details = vec![(text("project.path"), path.clone())];
      if let Some(branch) = projects::git_branch(directory) {
        details.push((text("project.branch"), branch));
      }
      if index < projects::MAX_PROJECTS {
        let shortcut = format!("Super + Ctrl + {}", index + 1);
        details.push((text("project.shortcut"), shortcut));
      }
      let title = directory
        .file_name()
        .map_or_else(|| path.clone(), |name| name.to_string_lossy().into_owned());
      Entry { title, details }
    })
    .collect();
  let mut actions = vec![Action {
    icon: "↵",
    label: text("project.open"),
  }];
  if prompt.is_none() {
    actions.push(Action {
      icon: icons::COPY,
      label: text("project.copy_path"),
    });
  }
  let search = prompt
    .filter(|prompt| !prompt.is_empty())
    .unwrap_or_else(|| tr(lang, "project.picker_search"));
  SearchPicker {
    labels: Labels::localized(
      locale,
      tr(lang, "project.picker_title"),
      search,
      tr(lang, "project.picker_empty"),
      tr(lang, "project.picker_no_results"),
    ),
    icon: icons::PROJECTS,
    entries,
    actions,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn projects_show_their_path_and_the_shortcut_of_their_position() {
    let paths = ["/x/one".to_owned(), "/y/two".to_owned()];
    let picker = picker(&paths, None, "en-US");
    assert_eq!(picker.labels.title, "Projects");
    assert_eq!(picker.labels.search, "Search by name or path");
    assert_eq!(picker.entries[1].title, "two");
    let details = [("Path", "/y/two"), ("Shortcut", "Super + Ctrl + 2")];
    let details = details.map(|(label, value)| (label.to_owned(), value.to_owned()));
    assert_eq!(picker.entries[1].details, details);
    assert_eq!(picker.actions.len(), 2);
    assert_eq!(picker.actions[OPEN].label, "Open");
  }

  #[test]
  fn other_tools_only_choose_and_may_bring_their_own_prompt() {
    let paths = ["/x/one".to_owned()];
    let with_prompt = picker(&paths, Some("Git: choose"), "en-US");
    assert_eq!(with_prompt.labels.search, "Git: choose");
    assert_eq!(with_prompt.actions.len(), 1);
    let without_text = picker(&paths, Some(""), "en-US");
    assert_eq!(without_text.labels.search, "Search by name or path");
    assert_eq!(without_text.actions.len(), 1);
  }
}
