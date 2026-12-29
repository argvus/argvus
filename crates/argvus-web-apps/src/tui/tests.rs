use super::*;
use ratatui::layout::Rect;

pub(super) fn app(id: &str, name: &str, isolated: bool) -> App {
  serde_json::from_value(serde_json::json!({
    "version": 1,
    "id": id,
    "name": name,
    "url": format!("https://{id}.example.org/"),
    "browser": null,
    "isolated": isolated,
    "icon": "Automatic",
    "installed_icon": "web-browser",
    "window_class": null,
  }))
  .unwrap()
}

/// A state with `count` apps whose first one has a dedicated profile.
pub(super) fn state(count: usize) -> State {
  let apps = (0..count)
    .map(|index| app(&format!("app{index}"), &format!("Site {index}"), index == 0))
    .collect();
  let mut state = State::new();
  state.apply(Ok(Update::Apps(apps)));
  state
}

pub(super) fn lang() -> Lang {
  Lang::for_domain("en-US", "web-apps")
}

fn chord(state: &mut State, code: KeyCode, modifiers: KeyModifiers) -> Request {
  state.press(KeyEvent::new(code, modifiers), lang())
}

fn press(state: &mut State, code: KeyCode) -> Request {
  chord(state, code, KeyModifiers::NONE)
}

fn open_form(state: &mut State, app: Option<App>) {
  state.apply(Ok(Update::Form(Box::new(Form::new(app)))));
}

fn form(state: &State) -> &FormPage {
  match &state.page {
    Page::Form(page) => page,
    _ => panic!("the form is not open"),
  }
}

#[test]
fn tab_goes_around_the_list_and_the_buttons() {
  let mut state = state(2);
  let stops = [
    Focus::Button(Action::Launch),
    Focus::Button(Action::New),
    Focus::Button(Action::Edit),
    Focus::Button(Action::Remove),
    Focus::List,
  ];
  for expected in stops {
    press(&mut state, KeyCode::Tab);
    assert_eq!(state.focus, expected);
  }
  press(&mut state, KeyCode::BackTab);
  assert_eq!(state.focus, Focus::Button(Action::Remove));
  press(&mut state, KeyCode::Char('s'));
  assert_eq!(state.focus, Focus::List);
}

#[test]
fn enter_runs_the_focused_action() {
  let mut state = state(2);
  press(&mut state, KeyCode::Down);
  assert!(matches!(press(&mut state, KeyCode::Enter), Request::Launch(id) if id == "app1"));
  press(&mut state, KeyCode::Tab);
  press(&mut state, KeyCode::Tab);
  assert!(matches!(
    press(&mut state, KeyCode::Enter),
    Request::Open(None)
  ));
  press(&mut state, KeyCode::Tab);
  assert!(
    matches!(press(&mut state, KeyCode::Enter), Request::Open(Some(app)) if app.id == "app1")
  );
}

#[test]
fn enter_creates_only_when_there_are_no_apps() {
  let mut empty = state(0);
  assert!(matches!(
    press(&mut empty, KeyCode::Enter),
    Request::Open(None)
  ));
  let mut unmatched = state(2);
  unmatched.paste("zzz");
  assert!(matches!(
    press(&mut unmatched, KeyCode::Enter),
    Request::None
  ));
}

#[test]
fn shortcuts_act_on_the_selected_app() {
  let mut state = state(2);
  let control = KeyModifiers::CONTROL;
  assert!(matches!(
    chord(&mut state, KeyCode::Char('n'), control),
    Request::Open(None)
  ));
  assert!(matches!(
    chord(&mut state, KeyCode::Char('e'), control),
    Request::Open(Some(_))
  ));
  assert!(state.query.is_empty());
  assert!(matches!(
    chord(&mut state, KeyCode::Char('c'), control),
    Request::Close
  ));
  assert!(matches!(press(&mut state, KeyCode::Esc), Request::Close));
}

#[test]
fn search_keeps_the_selected_app_while_it_matches() {
  let mut state = state(12);
  state.select(11);
  press(&mut state, KeyCode::Char('1'));
  assert_eq!(state.results, [1, 10, 11]);
  assert_eq!(state.selected().unwrap().id, "app11");
  press(&mut state, KeyCode::Char('0'));
  assert_eq!(state.selected().unwrap().id, "app10");
  press(&mut state, KeyCode::Backspace);
  assert_eq!(state.selected().unwrap().id, "app10");
}

#[test]
fn removal_asks_first_and_browser_data_needs_a_second_step() {
  let mut state = state(1);
  let control = KeyModifiers::CONTROL;
  chord(&mut state, KeyCode::Delete, control);
  assert!(matches!(press(&mut state, KeyCode::Enter), Request::None));
  assert!(matches!(state.page, Page::List), "Cancel has the focus");

  chord(&mut state, KeyCode::Delete, control);
  assert!(matches!(
    press(&mut state, KeyCode::Char('y')),
    Request::Remove { purge: false, .. }
  ));
  chord(&mut state, KeyCode::Delete, control);
  assert!(matches!(
    press(&mut state, KeyCode::Char('y')),
    Request::Remove { purge: true, .. }
  ));
}

#[test]
fn failed_removal_returns_to_the_list_with_the_message() {
  let mut state = state(1);
  chord(&mut state, KeyCode::Delete, KeyModifiers::CONTROL);
  state.apply(Err(Error::Profile));
  assert!(matches!(state.page, Page::List));
  assert_eq!(state.status, Some(Status::Failed("error.profile")));
}

#[test]
fn removing_the_last_app_drops_the_focus_of_its_buttons() {
  let mut state = state(1);
  state.focus = Focus::Button(Action::Remove);
  state.apply(Ok(Update::Apps(Vec::new())));
  assert_eq!(state.focus, Focus::List);
}

#[test]
fn form_edits_text_and_goes_around_choices() {
  let mut state = state(0);
  open_form(&mut state, None);
  press(&mut state, KeyCode::Enter);
  state.paste("Example");
  // The editor owns Ctrl+C while it is open.
  assert!(matches!(
    chord(&mut state, KeyCode::Char('c'), KeyModifiers::CONTROL),
    Request::None
  ));
  press(&mut state, KeyCode::Enter);
  assert_eq!(form(&state).form.values[0], "Example");
  for _ in 0..3 {
    press(&mut state, KeyCode::Tab);
  }
  press(&mut state, KeyCode::Right);
  assert_eq!(form(&state).form.values[3], "isolated");
  press(&mut state, KeyCode::Left);
  assert_eq!(form(&state).form.values[3], "shared");
}

#[test]
fn form_buttons_save_and_cancel() {
  let mut state = state(0);
  open_form(&mut state, None);
  press(&mut state, KeyCode::BackTab);
  assert_eq!(form(&state).focus, FormFocus::Cancel);
  press(&mut state, KeyCode::Left);
  assert_eq!(form(&state).focus, FormFocus::Save);
  assert!(matches!(
    press(&mut state, KeyCode::Enter),
    Request::Save(_)
  ));
  state.apply(Err(Error::Name));
  assert_eq!(
    form(&state).focus,
    FormFocus::Save,
    "an error keeps the form"
  );
  press(&mut state, KeyCode::Tab);
  assert!(matches!(press(&mut state, KeyCode::Enter), Request::None));
  assert!(matches!(state.page, Page::List));
}

#[test]
fn input_is_ignored_while_an_operation_runs() {
  let mut state = state(2);
  state.is_busy = true;
  assert!(matches!(press(&mut state, KeyCode::Enter), Request::None));
  press(&mut state, KeyCode::Down);
  state.paste("text");
  assert_eq!((state.index, state.query.as_str()), (0, ""));
}

#[test]
fn pointer_selects_scrolls_and_activates() {
  let mut state = state(9);
  let mut regions = Regions::default();
  regions.list = Rect::new(0, 0, 10, 5);
  let wheel = MouseEvent {
    kind: MouseEventKind::ScrollDown,
    column: 2,
    row: 2,
    modifiers: KeyModifiers::NONE,
  };
  state.point(wheel, &regions, lang());
  assert_eq!(state.index, 3);
  assert!(matches!(state.click(Target::Row(1), lang()), Request::None));
  assert!(
    matches!(state.click(Target::Button(Action::Launch), lang()), Request::Launch(id) if id == "app1")
  );

  open_form(&mut state, None);
  let profile = Target::Form(FormFocus::Field(3));
  state.click(profile, lang());
  assert_eq!(form(&state).form.values[3], "shared");
  state.click(profile, lang());
  assert_eq!(form(&state).form.values[3], "isolated");
  state.click(Target::Form(FormFocus::Cancel), lang());
  assert!(matches!(state.page, Page::List));
}
