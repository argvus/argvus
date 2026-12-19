//! What the Settings pages show around their list: filter and status.
use argvus_tui::components::{StatusKind as MessageKind, StatusMessage};
use argvus_tui::screen::Filter;

use crate::app::{App, StatusKind};
use crate::i18n::tr;
use crate::navigation::Page;

/// The filter of the current page, or `None` where the page has no filter.
pub fn filter(app: &App) -> Option<Filter<'_>> {
  app.search_on_top().then(|| Filter {
    label: tr(app.lang, "control_center.filter"),
    query: &app.search,
    focused: app.searching,
    cursor: None,
  })
}

/// The result of the last operation. Without one, the account form warns while
/// any edit waits for Save.
pub fn status(app: &App) -> Option<StatusMessage> {
  if let Some(status) = &app.status {
    let kind = match status.kind {
      StatusKind::Success => MessageKind::Success,
      StatusKind::Error => MessageKind::Error,
    };
    return Some(StatusMessage {
      kind,
      text: status.text.clone(),
    });
  }
  let has_unsaved_changes =
    crate::administration::is_user_form(app.page()) && app.admin.any_user_draft_changed();
  has_unsaved_changes.then(|| StatusMessage {
    kind: MessageKind::Warning,
    text: tr(app.lang, "control_center.unsaved_changes").to_owned(),
  })
}

/// Context shown next to the title: what the action bar is about to apply, such
/// as an unsaved draft, or the size that `−/+` change on the font lists.
pub fn context(app: &App) -> String {
  let actions = app.action_rows();
  if let Some(pending) = actions.iter().find_map(|row| row.detail_text()) {
    return pending.to_owned();
  }
  if !matches!(app.page(), Page::FontSelector(_)) {
    return String::new();
  }
  // The label already ends with a colon in most catalogs.
  let label = tr(app.lang, "control_center.size").trim_end_matches([':', '：', ' ']);
  format!("−/+  {label}: {}  (8–32)", app.pending_size)
}
