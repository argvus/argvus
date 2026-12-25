//! Reading the data of a page only when the page, or the search, needs it.

use super::*;
use crate::app::page_data::PageData;

#[test]
fn starting_on_the_home_reads_no_page() {
  let app = app(Page::Main);
  assert!(app.requested_data.is_empty());
  assert!(app.fonts_job.is_none() && app.apps_job.is_none() && app.input_load_job.is_none());
}

#[test]
fn opening_a_page_reads_its_data_once() {
  let mut app = app(Page::Main);
  app.navigation.push(Page::KeyboardLayout);
  app.poll();
  assert_eq!(app.requested_data, [PageData::Keyboard]);
  assert!(!app.open_page_is_loading());

  app.keyboard_info.x11_layout = "kept".into();
  app.keyboard_last_refresh = Instant::now();
  app.poll();
  assert_eq!(app.requested_data, [PageData::Keyboard]);
  assert_eq!(app.keyboard_info.x11_layout, "kept");
}

#[test]
fn a_page_still_loading_offers_nothing_to_act_on() {
  let mut app = app(Page::WindowRules);
  let (release, wait) = std::sync::mpsc::channel::<()>();
  let job = app.jobs.spawn(move |_| {
    let _ = wait.recv();
    Ok(Box::new(|_: &mut App| {}) as crate::app::jobs::Completion)
  });
  app.page_data_jobs.push((PageData::WindowRules, job));

  let rows = app.rows();
  assert_eq!(rows.len(), 1);
  assert_eq!(rows[0].label(), "Loading...");
  assert!(!rows[0].is_selectable());
  assert!(app.moved_action_rows().is_empty());

  release.send(()).unwrap();
  while app.open_page_is_loading() {
    app.poll_page_data();
  }
  assert!(app.rows().iter().any(|row| row.is_selectable()));
}

#[test]
fn the_search_reads_every_page_without_dropping_a_time_zone_pick() {
  let mut app = timezone_app();
  app.timezone_draft = "America/Sao_Paulo".into();
  app.load_all_pages();
  while !app.page_data_jobs.is_empty() {
    app.poll_page_data();
    std::thread::sleep(Duration::from_millis(1));
  }
  assert_eq!(app.requested_data.len(), 12);
  assert_eq!(app.timezone_draft, "America/Sao_Paulo");
}

#[test]
fn the_layout_in_use_is_read_without_holding_the_screen() {
  let mut app = keyboard_layout_app();
  let (release, wait) = std::sync::mpsc::channel::<()>();
  app.keyboard_live_job = Some(app.jobs.spawn(move |_| {
    let _ = wait.recv();
    Ok("us".to_string())
  }));
  app.poll();
  assert_eq!(app.keyboard_info.x11_layout, "br");

  release.send(()).unwrap();
  let deadline = Instant::now() + Duration::from_secs(5);
  while app.keyboard_info.x11_layout != "us" && Instant::now() < deadline {
    app.keyboard_last_refresh = Instant::now();
    app.poll();
  }
  assert_eq!(app.keyboard_info.x11_layout, "us");
}
