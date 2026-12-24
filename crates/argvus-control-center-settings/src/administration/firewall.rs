//! Firewall page: a summary of ARGVUS Firewall, its switches and the way into
//! the application. Rules and options are edited only there.

use std::os::unix::process::CommandExt;

use super::*;
use argvus_tui::text::wrap_words;

/// Columns of a warning line: what is left of the narrowest supported
/// terminal (60 columns) beside the borders and the row margins.
const WARNING_WIDTH: usize = 48;

/// Opens the application in the interface chosen in Appearance. It gets its
/// own process group, so that closing the Control Center does not close it.
fn open_application() -> Result<(), String> {
  let mut child = argvus_control_center_core::process::command("argvus")
    .arg("firewall")
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .process_group(0)
    .spawn()
    .map_err(|error| format!("argvus firewall: {error}"))?;
  // Collects the exit status, so that a closed application leaves no zombie.
  std::thread::spawn(move || child.wait());
  Ok(())
}

impl Administration {
  pub(super) fn firewall_rows(&self, lang: Lang) -> Vec<Row<Item>> {
    let label = |key: &str| tr(lang, key);
    let open = Row::action(Item::OpenFirewall, label("control_center.firewall_open"))
      .icon(icons::SHIELD)
      .detail("argvus firewall");
    // A page action, drawn in the action bar.
    let reload =
      Row::action(Item::LoadFirewall, label("control_center.reload")).icon(icons::REFRESH);
    if self.firewall.is_null() {
      return vec![open, reload];
    }

    let firewall = &self.firewall;
    let profile = match firewall["profile"].as_str() {
      Some("home") => "control_center.firewall_profile_home",
      Some("public") => "control_center.firewall_profile_public",
      _ => "control_center.firewall_profile_custom",
    };
    let incoming = if firewall["incoming"] == "allow" {
      "control_center.firewall_incoming_allow"
    } else {
      "control_center.firewall_incoming_block"
    };
    let rules = &firewall["rules"];
    let mut rows = vec![
      open,
      Row::section(label("control_center.service")),
      Row::toggle(
        Item::FirewallService,
        label("control_center.firewall"),
        firewall["active"] == true,
      )
      .icon(icons::SHIELD),
      Row::toggle(
        Item::FirewallBoot,
        label("control_center.start_at_boot"),
        firewall["enabled"] == true,
      )
      .icon(icons::AUTOSTART),
      Row::section(label("control_center.summary")),
      Row::info(
        label("control_center.firewall_backend"),
        text(firewall, "backend"),
      ),
      Row::info(label("control_center.firewall_profile"), label(profile)),
      Row::info(label("control_center.firewall_incoming"), label(incoming)),
      Row::info(
        label("control_center.firewall_rules"),
        format!(
          "{} / {}",
          rules["enabled"].as_u64().unwrap_or(0),
          rules["total"].as_u64().unwrap_or(0)
        ),
      ),
    ];
    let warnings = strings(&firewall["warnings"]);
    if !warnings.is_empty() {
      rows.push(Row::section(label("control_center.warning")));
      for warning in warnings {
        // A row has one line, so a long warning takes several.
        let lines = wrap_words(&warning, WARNING_WIDTH);
        rows.extend(lines.into_iter().enumerate().map(|(index, line)| {
          let row = Row::info(line, "");
          if index == 0 {
            row.icon(icons::WARNING)
          } else {
            row
          }
        }));
      }
    }
    rows.push(reload);
    rows
  }
}

impl App {
  /// Runs a row of the Firewall page. The switches ask first, because they
  /// decide which computers reach this one.
  pub(super) fn activate_firewall_row(&mut self, item: Item) {
    let is_on = |key: &str| self.admin.firewall[key] == true;
    let (action, question) = match item {
      Item::FirewallService if is_on("active") => ("stop", "control_center.firewall_turn_off"),
      Item::FirewallService => ("start", "control_center.firewall_turn_on"),
      Item::FirewallBoot if is_on("enabled") => ("disable", "control_center.firewall_boot_off"),
      Item::FirewallBoot => ("enable", "control_center.firewall_boot_on"),
      Item::OpenFirewall => {
        if let Err(error) = open_application() {
          self.fail(error);
        }
        return;
      }
      // `admin_activate` routes only this page's rows here.
      _ => return self.admin.load(true),
    };
    let question = tr(self.lang, question).to_owned();
    self.admin_confirm(true, json!({ "action": action }), question);
  }
}
