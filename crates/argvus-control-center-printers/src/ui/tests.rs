use super::*;
use ratatui::{Terminal, backend::TestBackend};

fn printer(name: &str, state: PrinterState) -> Printer {
  Printer {
    name: name.into(),
    state,
    message: Some("Paused by an error".into()),
    address: format!("ipp://{name}/ipp/print"),
    is_default: name == "Office",
  }
}

fn app() -> PrintersApp {
  let mut app = PrintersApp::new(Lang::for_locale("en-US"), Theme::load());
  app.overview = Some(Overview {
    service: Service::Running,
    printers: vec![
      printer("Office", PrinterState::Ready),
      printer("Home", PrinterState::Paused),
    ],
    jobs: vec![PrintJob {
      id: "Home-7".into(),
      user: "ana".into(),
      bytes: 2048,
      time: "10:30".into(),
    }],
  });
  app
}

fn press(app: &mut PrintersApp, code: KeyCode) -> bool {
  app.handle_key(KeyEvent::from(code))
}

fn screen(app: &mut PrintersApp) -> String {
  let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
  terminal
    .draw(|frame| app.draw_in(frame, frame.area()))
    .unwrap();
  let buffer = terminal.backend().buffer();
  buffer.content.iter().map(|cell| cell.symbol()).collect()
}

fn labels(app: &PrintersApp) -> Vec<String> {
  app
    .rows()
    .iter()
    .map(|row| row.label().to_owned())
    .collect()
}

#[test]
fn printers_show_their_state_and_queue_and_open_their_page() {
  let mut app = app();
  let text = screen(&mut app);
  assert!(text.contains("Office") && text.contains("Ready"));
  assert!(text.contains("Paused · 1 in the queue"));
  press(&mut app, KeyCode::Down);
  press(&mut app, KeyCode::Enter);
  assert_eq!(app.page, Page::Printer("Home".into()));
  let text = screen(&mut app);
  assert!(text.contains("#7 · ana") && text.contains("Paused by an error"));
  assert!(text.contains("Resume printing"));
  assert!(!press(&mut app, KeyCode::Esc), "Esc returns to the list");
  assert!(press(&mut app, KeyCode::Esc), "Esc leaves the first page");
}

#[test]
fn the_page_tells_what_is_missing_before_printing() {
  let mut app = app();
  app.overview = Some(Overview {
    service: Service::Missing,
    ..Overview::default()
  });
  assert!(app.rows().iter().all(|row| !row.is_selectable()));
  app.overview = Some(Overview::default());
  assert!(labels(&app).contains(&"Start the printing service".to_owned()));
  app.overview = Some(Overview {
    service: Service::Running,
    ..Overview::default()
  });
  assert!(labels(&app).contains(&"No printers yet".to_owned()));
}

#[test]
fn removing_asks_first_and_keeps_the_chosen_printer() {
  let mut app = app();
  app.show(Page::Printer("Home".into()));
  app.activate(Item::Remove);
  // The focus starts on Cancel.
  press(&mut app, KeyCode::Enter);
  assert!(app.confirmation.is_none() && app.action.is_none());
  app.activate(Item::Remove);
  let pending = app.confirmation.as_ref().map(|(_, pending)| pending);
  assert_eq!(pending, Some(&Pending::Remove("Home".into())));
  assert!(app.captures_text(), "y and n must not be global keys here");
  assert!(screen(&mut app).contains("Home will be removed"));
}

#[test]
fn canceling_a_print_uses_the_identifier_of_the_job() {
  let mut app = app();
  app.show(Page::Printer("Home".into()));
  app.activate(Item::Job(0));
  let pending = app.confirmation.as_ref().map(|(_, pending)| pending);
  assert_eq!(pending, Some(&Pending::CancelJob("Home-7".into())));
  press(&mut app, KeyCode::Char('y'));
  assert!(app.action.is_some());
}

#[test]
fn an_invalid_address_is_refused_before_asking_for_the_password() {
  let mut app = app();
  app.activate(Item::Address);
  assert!(app.captures_text());
  app.paste("file:///etc/passwd");
  press(&mut app, KeyCode::Enter);
  assert!(app.action.is_none());
  assert_eq!(app.status.as_ref().unwrap().kind, StatusKind::Error);
}

#[test]
fn known_errors_say_what_to_do() {
  let app = app();
  let text = app.explain(&format!("{}: Host is down", helper::NO_ANSWER));
  assert!(text.starts_with("The printer did not answer"));
  assert_eq!(app.explain("client-error"), "client-error");
  assert!(app.explain(helper::NO_DRIVER).contains("ipp-usb"));
}

#[test]
fn breadcrumb_starts_at_the_hardware_card() {
  let mut app = app();
  assert_eq!(app.breadcrumb(), "Hardware & Connectivity > Printers");
  app.show(Page::Search);
  assert_eq!(
    app.breadcrumb(),
    "Hardware & Connectivity > Printers > Find printers"
  );
}

#[test]
fn a_click_opens_the_row_under_the_pointer() {
  let mut app = app();
  let row_of = |screen: &str, text: &str| {
    let cells: Vec<char> = screen.chars().collect();
    let line = cells
      .chunks(100)
      .position(|line| line.iter().collect::<String>().contains(text));
    u16::try_from(line.unwrap()).unwrap()
  };
  let heading = row_of(&screen(&mut app), "Installed printers");
  app.click(10, heading);
  assert_eq!(app.page, Page::Home);
  app.click(10, heading + 2);
  assert_eq!(app.page, Page::Printer("Home".into()));

  let remove = row_of(&screen(&mut app), "Remove printer");
  app.click(10, remove);
  assert!(app.confirmation.is_some());
  // The question only takes keys, so a second click cannot answer it.
  app.click(10, remove);
  assert!(app.confirmation.is_some() && app.action.is_none());
}
