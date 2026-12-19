//! Group pages: members, rename and delete.

use super::*;

#[test]
fn group_page_has_save_in_the_bar_and_delete_in_the_danger_zone() {
  let mut app = app(Page::Group);
  app.lang = Lang::for_locale("pt-BR");
  let rows = app.rows();
  assert_eq!(
    items(&app),
    vec![
      None,
      Some(Item::GroupName),
      None,
      Some(Item::Members),
      None,
      Some(Item::DeleteGroup),
    ]
  );
  assert!(rows[4].is_section());
  assert_eq!(rows[5].kind(), RowKind::Destructive);
  let actions = app.action_rows();
  assert_eq!(actions.len(), 1);
  assert_eq!(actions[0].id(), Some(&Item::SaveGroup));
  assert_eq!(actions[0].label(), "Salvar alterações");
}

#[test]
fn group_open_keeps_original_name_for_rename_and_delete() {
  let mut app = app(Page::GroupList);
  app.admin.accounts = json!({
    "users": [],
    "groups": [{"name":"dev","gid":1000,"members":["alice"]}],
    "group_details": [{"name":"dev","gid":1000,"members":["alice"]}]
  });
  select(&mut app, Item::GroupEntry(0));
  press(&mut app, KeyCode::Enter);
  assert_eq!(app.page(), Page::Group);
  assert_eq!(text(&app.admin.group, "original"), "dev");
}

#[test]
/// Without administration rights the group pages are read-only: no row can run.
fn group_writes_are_disabled_for_non_administrators() {
  let mut app = app(Page::Group);
  app.admin.accounts["actor_is_admin"] = json!(false);
  assert!(
    app.rows().iter().all(|row| !row.is_selectable()),
    "no group row is selectable"
  );
}
