//! A failed `hyprctl` is not a disconnected monitor. Test builds never start
//! external programs, so every real read of the monitors fails here.

use super::*;

/// Polls until the running snapshot and hotplug checks have been handled.
fn settle(app: &mut DisplaysApp) {
  while app.job.is_some() || app.hotplug.is_some() {
    app.poll();
    std::thread::yield_now();
  }
}

#[test]
fn a_failed_refresh_keeps_the_monitors_and_reports_the_error() {
  let mut app = app_with(false);
  app.version = (0, 57);
  app.page = DisplayPage::Detail(0);
  app.refresh();
  settle(&mut app);
  assert_eq!(app.monitors, vec![monitor("eDP-1")]);
  assert_eq!(app.version, (0, 57), "the known version is kept too");
  assert_eq!(app.page, DisplayPage::Detail(0));
  assert_eq!(
    app.status.map(|status| status.kind),
    Some(StatusKind::Error)
  );
}

#[test]
fn a_first_read_that_fails_calls_no_saved_monitor_disconnected() {
  let mut app = app_with(false);
  app.monitors.clear();
  app.monitors_read = false;
  app
    .config
    .set_monitor("HDMI-A-1", PersistedMonitor::default());
  assert!(!ids(&app).contains(&Some(Item::Stale(0))));
  // Hyprland answers the next check: the page loads everything again.
  app.hotplug = Some(
    app
      .manager
      .spawn(|_| Ok(JobData::Hotplug(vec![monitor("eDP-1")]))),
  );
  while app.hotplug.is_some() {
    app.poll();
    std::thread::yield_now();
  }
  assert!(app.job.is_some(), "a full refresh started");
  // An empty list that was really read still means disconnected.
  app.monitors_read = true;
  assert!(ids(&app).contains(&Some(Item::Stale(0))));
}

#[test]
fn an_unreadable_profiles_file_is_announced() {
  let mut app = app_with(false);
  app.page = DisplayPage::Profiles;
  let state = crate::model::DisplayState {
    unreadable: true,
    ..Default::default()
  };
  app.job = Some(app.manager.spawn(move |_| {
    Ok(JobData::Snapshot {
      monitors: Ok(vec![monitor("eDP-1")]),
      config: PersistedConfig::default(),
      state,
      version: (0, 57),
      night_light: Default::default(),
    })
  }));
  settle(&mut app);
  let warning = tr(app.lang, "control_center.monitors_profiles_unreadable");
  assert_eq!(app.rows()[0].label(), warning);
  let status = app.status.expect("a warning is shown");
  assert_eq!(status.kind, StatusKind::Warning);
  assert_eq!(status.text, warning);
}

#[test]
fn a_failed_hotplug_check_changes_nothing() {
  let mut app = app_with(false);
  app.page = DisplayPage::Detail(0);
  app.visible = true;
  app.last_hotplug = Instant::now().checked_sub(HOTPLUG_INTERVAL * 2).unwrap();
  app.poll();
  assert!(app.hotplug.is_some(), "the check started");
  settle(&mut app);
  assert_eq!(app.monitors, vec![monitor("eDP-1")]);
  assert_eq!(app.page, DisplayPage::Detail(0));
  assert!(app.status.is_none(), "no false hotplug message");
}

#[test]
fn the_monitors_are_not_checked_while_the_pages_are_closed() {
  let mut app = app_with(false);
  app.last_hotplug = Instant::now().checked_sub(HOTPLUG_INTERVAL * 2).unwrap();
  app.poll();
  assert!(app.hotplug.is_none());
}

#[test]
fn the_first_read_starts_the_cursor_on_the_first_monitor() {
  let mut app = app_with(false);
  app.monitors.clear();
  app.monitors_read = false;
  let rows = app.rows();
  app.menu.normalize(&rows);
  assert_eq!(selected(&app), Some(Item::NightLight));
  app.job = Some(app.manager.spawn(|_| {
    Ok(JobData::Snapshot {
      monitors: Ok(vec![monitor("eDP-1")]),
      config: PersistedConfig::default(),
      state: Default::default(),
      version: (0, 57),
      night_light: Default::default(),
    })
  }));
  settle(&mut app);
  assert_eq!(selected(&app), Some(Item::Monitor(0)));
}
