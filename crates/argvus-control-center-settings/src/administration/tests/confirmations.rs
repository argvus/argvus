//! Confirmations and drafts: cancel by default, danger style and rendering sizes.

use super::*;

#[test]
fn destructive_actions_default_to_cancel_and_never_run_on_selection() {
  let mut app = app(Page::User);
  // Save, Cancel, then Delete user.
  press(&mut app, KeyCode::Right);
  press(&mut app, KeyCode::Right);
  press(&mut app, KeyCode::Right);
  assert!(
    app.confirm.is_none(),
    "moving the focus does not run anything"
  );
  press(&mut app, KeyCode::Enter);
  assert_eq!(
    app.page(),
    Page::UserDelete,
    "Delete asks Keep or Delete home first"
  );
  select(&mut app, Item::DeleteUserAndHome);
  press(&mut app, KeyCode::Enter);
  assert!(app.confirm.is_some());
  assert!(!app.confirm_focus.is_confirm_focused());
  assert!(!app.admin.busy());
  press(&mut app, KeyCode::Enter);
  assert!(app.confirm.is_none(), "Enter right after opening cancels");
  assert!(app.admin.pending.is_none());
  assert!(!app.admin.busy());
}

#[test]
fn multiline_editor_moves_between_lines_and_accepts_paste() {
  let mut app = app(Page::User);
  app.admin.editor = Some(Editor::new(
    "Text".into(),
    "abc\nxy".into(),
    EditTarget::Group,
    true,
  ));
  app.admin_input(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
  assert_eq!(app.admin.editor.as_ref().unwrap().cursor, 2);
  app.admin_paste("q?\nsecond line");
  assert!(
    app
      .admin
      .editor
      .as_ref()
      .unwrap()
      .value
      .iter()
      .collect::<String>()
      .contains("q?\nsecond")
  );
  app.admin_input(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
  assert!(app.admin.editor.is_none());
  assert!(app.admin.pending.is_none());
}

#[test]
fn save_and_delete_rows_confirm_without_running() {
  for (page, item) in [
    (Page::User, Item::SaveUser),
    (Page::User, Item::ToggleAutoLogin),
    (Page::UserDelete, Item::DeleteUser),
    (Page::UserDelete, Item::DeleteUserAndHome),
  ] {
    let mut app = app(page);
    app.admin.user["name"] = json!("Alice Liddell");
    app.admin_activate(item);
    assert!(app.confirm.is_some(), "{item:?} asks first");
    assert!(!app.admin.busy());
  }
}

#[test]
fn confirmation_uses_the_single_component_keys() {
  let mut app = app(Page::User);
  app.admin.user["name"] = json!("Changed");
  press(&mut app, KeyCode::Esc);
  assert!(app.confirm.is_some());
  press(&mut app, KeyCode::Char('n'));
  assert!(app.confirm.is_none(), "n cancels");
  press(&mut app, KeyCode::Esc);
  press(&mut app, KeyCode::Down);
  assert!(
    !app.confirm_focus.is_confirm_focused(),
    "Cancel is the lower row"
  );
  press(&mut app, KeyCode::Char('k'));
  assert!(app.confirm_focus.is_confirm_focused());
  press(&mut app, KeyCode::Tab);
  assert!(!app.confirm_focus.is_confirm_focused());
  press(&mut app, KeyCode::Up);
  press(&mut app, KeyCode::Enter);
  assert!(app.confirm.is_none());
  assert_eq!(
    app.page(),
    Page::Main,
    "Enter on Confirm discards and leaves"
  );
  assert_eq!(text(&app.admin.user, "name"), "Alice");
}

#[test]
fn deletions_use_the_danger_style_and_other_actions_do_not() {
  let mut user = app(Page::User);
  for (item, danger) in [(Item::DeleteUser, true), (Item::DeleteUserAndHome, true)] {
    user.admin_activate(item);
    let (_, message, confirm, is_danger) = user.confirm_dialog().unwrap();
    assert_eq!(is_danger, danger, "{item:?}");
    if danger {
      assert!(message.contains("irreversible"), "{message}");
      assert_eq!(confirm, tr(user.lang, "control_center.yes"));
    } else {
      assert!(message.ends_with("alice?"), "{message}");
    }
    user.cancel_modal();
  }
  let mut group = app(Page::Group);
  group.admin.group = json!({"name":"wheel","original":"wheel","gid":998,"members":[]});
  group.admin_activate(Item::DeleteGroup);
  assert!(group.confirm_dialog().unwrap().3);
}

#[test]
fn confirmation_renders_vertical_rows_without_button_labels() {
  use ratatui::{Terminal, backend::TestBackend};
  let mut app = app(Page::User);
  app.admin_activate(Item::DeleteUser);
  let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
  terminal
    .draw(|frame| crate::ui::draw(&mut app, frame))
    .unwrap();
  let rendered: String = terminal
    .backend()
    .buffer()
    .content
    .iter()
    .map(|cell| cell.symbol())
    .collect();
  assert!(rendered.contains(tr(app.lang, "control_center.yes")));
  assert!(rendered.contains(tr(app.lang, "control_center.no")));
  assert!(rendered.contains("irreversible"));
  // The page behind keeps its own action bar, so only the answers are checked.
  for answer in ["control_center.yes", "control_center.no"] {
    assert!(!rendered.contains(&format!("[ {} ]", tr(app.lang, answer))));
  }
}

#[test]
fn group_create_and_password_drafts_ask_before_leaving() {
  let mut group = app(Page::GroupList);
  group.admin_activate(Item::GroupEntry(0));
  group.admin_activate(Item::Members);
  group.admin_activate(Item::Member(0));
  press(&mut group, KeyCode::Esc);
  assert_eq!(group.page(), Page::Group, "members share the group draft");
  assert!(group.confirm.is_none());
  press(&mut group, KeyCode::Esc);
  assert!(matches!(group.confirm, Some(PendingAction::DiscardDraft)));

  let mut create = app(Page::Users);
  create.admin_activate(Item::CreateUser);
  let create_row = |app: &App| {
    app
      .rows()
      .into_iter()
      .find(|row| row.id() == Some(&Item::CreateAccount))
      .unwrap()
      .is_selectable()
  };
  assert!(
    create_row(&create),
    "Create is always reachable; an empty name is refused"
  );
  press(&mut create, KeyCode::Esc);
  assert_eq!(create.page(), Page::Users);
  create.admin_activate(Item::CreateUser);
  create.admin.user["user"] = json!("bob");
  assert!(create_row(&create));
  press(&mut create, KeyCode::Esc);
  assert!(matches!(create.confirm, Some(PendingAction::DiscardDraft)));

  let mut password = app(Page::User);
  password.admin_activate(Item::ChangePassword);
  password.admin.passwords[1] = "secret".into();
  press(&mut password, KeyCode::Esc);
  assert!(matches!(
    password.confirm,
    Some(PendingAction::DiscardDraft)
  ));
  press(&mut password, KeyCode::Char('y'));
  assert_eq!(password.page(), Page::User);
  assert!(!password.admin.passwords_changed());
}
