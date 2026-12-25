use super::*;

/// Cards named after `labels`. A label with a `+` is a theme with two wallpapers.
fn gallery(labels: &[&str]) -> State {
  let mut cards = vec![Card {
    label: "Choose file".into(),
    active: false,
    image: None,
    action: Action::ChooseFile,
  }];
  cards.extend(labels.iter().map(|label| {
    let path = PathBuf::from(format!("/images/{label}.png"));
    Card {
      label: (*label).into(),
      active: false,
      image: Some(path.clone()),
      action: if label.ends_with('+') {
        Action::OpenCollection {
          default: Some(path.clone()),
          paths: vec![path, "/images/extra.png".into()],
        }
      } else {
        Action::Apply(path)
      },
    }
  }));
  let mut themes = Page::new(None, cards);
  themes.select(1);
  State {
    themes,
    collection: None,
    focus: Focus::Search,
    status: "",
    busy: false,
    right_to_left: false,
    default_label: "Default",
    active_wallpaper: None,
  }
}

fn regions(columns: usize) -> Regions {
  let mut regions = Regions::default();
  regions.columns = columns;
  regions.rows = 2;
  regions
}

fn press(state: &mut State, code: KeyCode, columns: usize) -> Outcome {
  state.press(KeyEvent::new(code, KeyModifiers::NONE), &regions(columns))
}

fn walk(state: &mut State, keys: &[(KeyCode, usize)], columns: usize) {
  for (step, &(code, expected)) in keys.iter().enumerate() {
    assert_eq!(press(state, code, columns), Outcome::Stay);
    assert_eq!(state.page().index, expected, "step {step}, {code:?}");
  }
}

fn labels(page: &Page) -> Vec<&str> {
  page
    .results
    .iter()
    .map(|&index| page.cards[index].label.as_str())
    .collect()
}

#[test]
fn arrows_follow_the_grid_and_its_short_last_row() {
  use KeyCode::{Down, End, Home, Left, PageUp, Right, Up};
  let names = ["a", "b", "c", "d", "e", "f", "g"];
  // Eight cards: rows 0-2, 3-5 and 6-7.
  let mut state = gallery(&names);
  let keys = [
    (Down, 1),
    (Right, 2),
    (Right, 3),
    (Left, 2),
    (Down, 5),
    (Down, 7),
    (Down, 7),
    (Right, 7),
    (Up, 4),
    (End, 7),
    (PageUp, 1),
    (Home, 0),
    (Left, 0),
  ];
  walk(&mut state, &keys, 3);
  let mut state = gallery(&names);
  walk(&mut state, &[(Down, 1), (Down, 3), (Right, 4), (Up, 2)], 2);
  let mut state = gallery(&names);
  walk(&mut state, &[(Down, 1), (Down, 2), (Right, 3), (Up, 2)], 1);
}

#[test]
fn horizontal_arrows_are_mirrored_in_right_to_left_languages() {
  let mut state = gallery(&["a", "b"]);
  state.right_to_left = true;
  walk(&mut state, &[(KeyCode::Left, 2), (KeyCode::Right, 1)], 3);
}

#[test]
fn the_focus_moves_between_the_search_and_the_grid() {
  let mut state = gallery(&["a", "b", "c"]);
  assert_eq!(state.focus, Focus::Search);
  press(&mut state, KeyCode::Down, 3);
  assert_eq!((state.focus, state.page().index), (Focus::Grid, 1));
  press(&mut state, KeyCode::Up, 3);
  assert_eq!(state.focus, Focus::Search);
  press(&mut state, KeyCode::Tab, 3);
  assert_eq!(state.focus, Focus::Grid);
  press(&mut state, KeyCode::Char('/'), 3);
  assert_eq!(
    (state.focus, state.page().query.as_str()),
    (Focus::Search, "")
  );
  press(&mut state, KeyCode::Char('/'), 3);
  assert_eq!(state.page().query, "/");
}

#[test]
fn the_search_keeps_the_selection_and_the_file_card() {
  let mut state = gallery(&["Nord", "Dracula", "Nordic"]);
  state.page_mut().select(3);
  state.type_text("nor\n");
  assert_eq!(state.page().query, "nor");
  assert_eq!(labels(state.page()), ["Choose file", "Nord", "Nordic"]);
  assert_eq!(state.page().selected().unwrap().label, "Nordic");
  state.page_mut().search(|query| *query = "DRAC".into());
  assert_eq!(state.page().selected().unwrap().label, "Dracula");
  assert!(!state.page().is_empty());
  state.type_text("zzz");
  assert_eq!(labels(state.page()), ["Choose file"]);
  assert!(state.page().is_empty());
}

#[test]
fn enter_applies_a_single_wallpaper_and_opens_a_collection() {
  let mut state = gallery(&["one", "many+"]);
  assert_eq!(
    press(&mut state, KeyCode::Enter, 3),
    Outcome::Apply(Some("/images/one.png".into()))
  );
  press(&mut state, KeyCode::Right, 3);
  assert_eq!(press(&mut state, KeyCode::Enter, 3), Outcome::Stay);
  assert_eq!(state.page().theme.as_deref(), Some("many+"));
  assert_eq!(labels(state.page()), ["Default", "extra"]);
  press(&mut state, KeyCode::Right, 3);
  assert_eq!(
    press(&mut state, KeyCode::Enter, 3),
    Outcome::Apply(Some("/images/extra.png".into()))
  );
}

#[test]
fn the_file_card_asks_for_a_file() {
  let mut state = gallery(&["one"]);
  press(&mut state, KeyCode::Home, 3);
  assert_eq!(press(&mut state, KeyCode::Enter, 3), Outcome::Apply(None));
}

#[test]
fn escape_goes_back_one_step_at_a_time() {
  let mut state = gallery(&["many+"]);
  press(&mut state, KeyCode::Enter, 3);
  state.type_text("ext");
  assert_eq!(press(&mut state, KeyCode::Esc, 3), Outcome::Stay);
  assert_eq!(state.page().query, "");
  assert!(state.collection.is_some());
  assert_eq!(press(&mut state, KeyCode::Esc, 3), Outcome::Stay);
  assert!(state.collection.is_none());
  assert_eq!(state.page().selected().unwrap().label, "many+");
  assert_eq!(press(&mut state, KeyCode::Esc, 3), Outcome::Close);
}

#[test]
fn a_failure_is_shown_and_keeps_the_gallery_open() {
  let mut state = gallery(&["one"]);
  state.busy = true;
  let job = thread::spawn(|| {
    Err(Failure {
      message_key: "wallpapers.invalid",
      detail: String::new(),
    })
  });
  assert!(!finish(&mut state, job));
  assert_eq!((state.status, state.busy), ("wallpapers.invalid", false));
  assert!(!finish(&mut state, thread::spawn(|| Ok(false))));
  assert!(finish(&mut state, thread::spawn(|| Ok(true))));
}
