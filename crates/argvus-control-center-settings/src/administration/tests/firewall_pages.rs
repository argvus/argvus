//! Firewall page: the summary, the switches that confirm before running and the way into the app.

use super::*;

fn snapshot() -> Value {
  json!({
    "active": true, "running": "on", "enabled": false,
    "backend": "nftables", "profile": "public", "incoming": "block",
    "rules": { "enabled": 5, "total": 6 },
    "warnings": []
  })
}

fn firewall_app(firewall: Value) -> App {
  let mut app = app(Page::Firewall);
  app.admin.firewall = firewall;
  app
}

#[test]
fn summary_shows_what_the_application_reports() {
  let app = firewall_app(snapshot());
  let rows = app.rows();
  let detail = |key: &str| {
    rows
      .iter()
      .find(|row| row.label() == tr(app.lang, key))
      .and_then(Row::detail_text)
      .map(str::to_owned)
  };
  assert_eq!(
    detail("control_center.firewall_backend").as_deref(),
    Some("nftables")
  );
  assert_eq!(
    detail("control_center.firewall_profile").as_deref(),
    Some("Public network")
  );
  assert_eq!(
    detail("control_center.firewall_incoming").as_deref(),
    Some("Block")
  );
  assert_eq!(
    detail("control_center.firewall_rules").as_deref(),
    Some("5 / 6")
  );
  let kind = |item: Item| {
    rows
      .iter()
      .find(|row| row.id() == Some(&item))
      .unwrap()
      .kind()
  };
  assert_eq!(kind(Item::FirewallService), RowKind::Toggle { on: true });
  assert_eq!(kind(Item::FirewallBoot), RowKind::Toggle { on: false });
}

#[test]
fn long_warnings_fit_the_narrowest_terminal() {
  let mut firewall = snapshot();
  let warning = "Another program changed the firewall rules. Turn it off and on again.";
  firewall["warnings"] = json!([warning]);
  let app = firewall_app(firewall);
  let rows = app.rows();
  let title = tr(app.lang, "control_center.warning");
  let lines: Vec<&str> = rows
    .iter()
    .skip_while(|row| row.label() != title)
    .skip(1)
    .map(Row::label)
    .take_while(|label| *label != tr(app.lang, "control_center.reload"))
    .collect();
  assert_eq!(lines.join(" "), warning);
  assert!(
    lines.len() > 1,
    "one line would be cut in a 60-column terminal"
  );
  assert!(
    !firewall_app(snapshot())
      .rows()
      .iter()
      .any(|row| row.label() == title)
  );
}

#[test]
fn switches_ask_with_the_text_of_what_they_do() {
  for (item, state, action, question) in [
    (
      Item::FirewallService,
      true,
      "stop",
      "control_center.firewall_turn_off",
    ),
    (
      Item::FirewallService,
      false,
      "start",
      "control_center.firewall_turn_on",
    ),
    (
      Item::FirewallBoot,
      true,
      "disable",
      "control_center.firewall_boot_off",
    ),
    (
      Item::FirewallBoot,
      false,
      "enable",
      "control_center.firewall_boot_on",
    ),
  ] {
    let mut firewall = snapshot();
    firewall["active"] = json!(state);
    firewall["enabled"] = json!(state);
    let mut app = firewall_app(firewall);
    app.admin_activate(item);
    assert_eq!(app.admin.pending, Some((true, json!({ "action": action }))));
    let Some(PendingAction::Administration { message, danger }) = app.confirm.clone() else {
      panic!("{item:?} must ask first");
    };
    assert_eq!(message, tr(app.lang, question));
    assert!(!danger);
    assert!(!app.admin.busy(), "nothing runs before the answer");
    app.cancel_modal();
    assert!(app.admin.pending.is_none());
  }
}

#[test]
fn application_can_be_opened_even_when_the_state_is_not_available() {
  let mut app = firewall_app(Value::Null);
  assert!(app.admin.firewall.is_null());
  select(&mut app, Item::OpenFirewall);
  assert_eq!(items(&app).first(), Some(&Some(Item::OpenFirewall)));
}

#[test]
fn reload_is_the_only_page_action_and_leaving_never_asks() {
  let mut app = firewall_app(snapshot());
  let actions: Vec<_> = app
    .action_rows()
    .iter()
    .filter_map(|row| row.id().copied())
    .collect();
  assert_eq!(actions, [Item::LoadFirewall]);
  press(&mut app, KeyCode::Esc);
  assert_ne!(app.page(), Page::Firewall);
  assert!(app.confirm.is_none());
}
