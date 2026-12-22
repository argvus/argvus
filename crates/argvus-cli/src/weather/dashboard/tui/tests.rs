use super::*;

/// Application whose files do not exist and that has not requested anything.
pub(super) fn app() -> App {
  let missing = Path::new("/nonexistent/argvus-weather-test");
  app_in(missing)
}

fn app_in(directory: &Path) -> App {
  App::new(Dashboard {
    files: Files {
      location: directory.join("location"),
      recent: directory.join("recent.json"),
      temperature_unit: directory.join("unit"),
    },
    locale: "en-US".into(),
    lang: Lang::for_domain("en-US", "control-panel"),
    location: String::new(),
    data: None,
    job: None,
    error: false,
    logs_errors: true,
    last_request: Instant::now(),
  })
}

#[track_caller]
fn press(app: &mut App, code: KeyCode) {
  assert!(!app.press(code).unwrap(), "{code:?} closed the application");
}

fn page(app: &App) -> &Locations {
  app.locations.as_ref().unwrap()
}

fn place(name: &str) -> Place {
  Place {
    id: None,
    name: name.into(),
    location: name.into(),
    used: None,
  }
}

#[test]
fn tab_and_arrows_go_around_the_views_and_reset_the_selection() {
  let mut app = app();
  for (code, expected) in [
    (KeyCode::Tab, Tab::Hourly),
    (KeyCode::Right, Tab::Daily),
    (KeyCode::Tab, Tab::Now),
    (KeyCode::BackTab, Tab::Daily),
    (KeyCode::Left, Tab::Hourly),
    (KeyCode::Left, Tab::Now),
  ] {
    press(&mut app, KeyCode::Down);
    assert_eq!(app.table.selected(), Some(1));
    press(&mut app, code);
    assert_eq!((app.tab, app.table.selected()), (expected, Some(0)));
  }
  press(&mut app, KeyCode::Up);
  assert_eq!(app.table.selected(), Some(0));
  assert!(app.press(KeyCode::Esc).unwrap());
}

#[test]
fn typing_edits_the_query_and_shortcuts_wait_for_it_to_end() {
  let mut app = app();
  press(&mut app, KeyCode::Char('l'));
  press(&mut app, KeyCode::Char('/'));
  for character in "aul/".chars() {
    press(&mut app, KeyCode::Char(character));
  }
  press(&mut app, KeyCode::Backspace);
  press(&mut app, KeyCode::Delete);
  assert_eq!(page(&app).query, "aul");
  assert!(page(&app).job.is_none() && !page(&app).is_confirming_clear);
  for _ in 0..200 {
    press(&mut app, KeyCode::Char('x'));
  }
  assert_eq!(page(&app).query.len(), MAX_QUERY);
  press(&mut app, KeyCode::Esc);
  assert!(!page(&app).is_typing);
  press(&mut app, KeyCode::Esc);
  assert!(app.locations.is_none());
}

#[test]
fn location_page_changes_the_unit_and_clears_the_recent_places() {
  let directory = tempfile::tempdir().unwrap();
  let mut app = app_in(directory.path());
  app.dashboard.files.remember(place("Lins")).unwrap();
  press(&mut app, KeyCode::Char('L'));
  assert_eq!(page(&app).results.len(), 1);

  press(&mut app, KeyCode::Char('u'));
  assert!(app.reading().fahrenheit);
  assert_eq!(page(&app).notice, Notice::UnitChanged);
  press(&mut app, KeyCode::Char('u'));
  assert!(!app.reading().fahrenheit);

  press(&mut app, KeyCode::Delete);
  press(&mut app, KeyCode::Esc);
  assert_eq!(app.dashboard.files.recent().unwrap().len(), 1);
  press(&mut app, KeyCode::Delete);
  press(&mut app, KeyCode::Enter);
  assert!(app.dashboard.files.recent().unwrap().is_empty());
  assert!(page(&app).results.is_empty() && !page(&app).is_confirming_clear);
}

#[test]
fn search_answers_replace_the_results() {
  let mut app = app();
  app.locations = Some(Locations::default());
  for (answer, notice, count) in [
    (Ok(vec![place("Lins"), place("Paris")]), Notice::None, 2),
    (Err("offline".to_owned()), Notice::RequestFailed, 2),
    (Ok(Vec::new()), Notice::NoResults, 0),
  ] {
    let (sender, receiver) = mpsc::channel();
    sender.send(SearchJob::Cities(answer)).unwrap();
    app.locations.as_mut().unwrap().job = Some(receiver);
    app.poll_search().unwrap();
    assert!(page(&app).job.is_none());
    assert_eq!(
      (page(&app).notice, page(&app).results.len()),
      (notice, count)
    );
  }
}

#[test]
fn selection_covers_the_field_and_the_results() {
  let mut app = app();
  app.locations = Some(Locations {
    results: vec![place("Lins"), place("Paris")],
    ..Locations::default()
  });
  for _ in 0..5 {
    press(&mut app, KeyCode::Down);
  }
  assert_eq!(page(&app).selected_place().unwrap().name, "Paris");
  for _ in 0..5 {
    press(&mut app, KeyCode::Up);
  }
  assert!(page(&app).selected_place().is_none());
  press(&mut app, KeyCode::Enter);
  assert!(page(&app).is_typing);
}
