use super::super::{
  Update,
  tests::{lang, state},
};
use super::*;
use crate::Form;
use argvus_tui::{confirm::ConfirmState, text_editor::TextEditor};
use argvus_web_apps_core::Error;
use ratatui::{Terminal, backend::TestBackend};

const LOCALES: [&str; 18] = [
  "ar", "bn-BD", "de-DE", "en-US", "es-ES", "fr-FR", "hi-IN", "id-ID", "it-IT", "ja-JP", "ko-KR",
  "pt-BR", "pt-PT", "ru-RU", "tr-TR", "ur-PK", "vi-VN", "zh-CN",
];
/// Grid close to the one of the default window.
const WINDOW: (u16, u16) = (106, 30);
const SIZES: [(u16, u16); 6] = [(20, 6), (28, 12), (42, 16), (76, 19), (92, 24), WINDOW];

fn render(state: &State, locale: &str, size: (u16, u16)) -> (String, Regions) {
  let theme = Theme::load_for_theme_name("argvus-dark");
  let labels = Labels::new(locale, Lang::for_domain(locale, "web-apps"));
  render_with(&theme, labels, state, size)
}

fn render_with(
  theme: &Theme,
  labels: Labels,
  state: &State,
  size: (u16, u16),
) -> (String, Regions) {
  let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
  let mut regions = Regions::default();
  terminal
    .draw(|frame| regions = draw(frame, theme, state, labels))
    .unwrap();
  let buffer = terminal.backend().buffer();
  let screen = buffer
    .area
    .rows()
    .map(|row| {
      let cells = row.positions().map(|position| buffer[position].symbol());
      cells.collect::<String>() + "\n"
    })
    .collect();
  (screen, regions)
}

fn assert_shows(screen: &str, expected: &[&str]) {
  for text in expected {
    assert!(screen.contains(text), "{text:?} in\n{screen}");
  }
}

fn with_form(focus: FormFocus) -> State {
  let mut state = state(1);
  let app = state.apps[0].clone();
  state.apply(Ok(Update::Form(Box::new(Form::new(Some(app))))));
  if let Page::Form(page) = &mut state.page {
    page.focus = focus;
  }
  state
}

fn with_confirmation() -> State {
  let mut state = state(1);
  state.page = Page::Confirm(Removal {
    app: state.apps[0].clone(),
    purge: false,
    confirm: ConfirmState::new(),
  });
  state
}

#[test]
fn default_window_shows_every_section() {
  let (screen, regions) = render(&state(3), "en-US", WINDOW);
  assert_shows(
    &screen,
    &[
      " ARGVUS   Web Apps",
      "Search by name or URL",
      "│ Web Apps",
      "│ Details",
      &format!(" › {}  Site 0", icons::WEB),
      "1 / 3",
      "https://app0.example.org/",
      "Automatic",
      "Isolated",
      "Icon source",
      " Ctrl+Del  Remove",
      " Esc  Close",
    ],
  );
  for action in [Action::Launch, Action::New, Action::Edit, Action::Remove] {
    let area = regions.area_of(Target::Button(action)).unwrap();
    assert_eq!(area.height, 3, "{action:?}");
  }
}

#[test]
fn portuguese_labels_are_not_cut_in_the_default_window() {
  let (screen, _) = render(&state(1), "pt-BR", WINDOW);
  assert_shows(&screen, &["Perfil do navegador  Isolado"]);
}

#[test]
fn messages_replace_the_rows_of_the_list() {
  let (screen, regions) = render(&state(0), "en-US", WINDOW);
  assert_shows(&screen, &["No web apps. Create one to get started."]);
  assert!(regions.area_of(Target::Button(Action::New)).is_some());
  assert!(regions.area_of(Target::Button(Action::Launch)).is_none());
  assert!(!screen.contains("Ctrl+E"));

  let mut unmatched = state(3);
  unmatched.paste("zzz");
  let (screen, _) = render(&unmatched, "en-US", WINDOW);
  assert_shows(&screen, &["No matching web apps.", "zzz"]);
}

#[test]
fn loading_does_not_claim_that_there_are_no_apps() {
  let mut state = State::new();
  state.is_busy = true;
  let (screen, regions) = render(&state, "en-US", WINDOW);
  assert_shows(&screen, &["Working…"]);
  assert!(!screen.contains("No web apps"));
  assert!(regions.targets.is_empty());
}

#[test]
fn errors_keep_the_search_field_visible() {
  let mut state = state(2);
  state.paste("Site");
  state.apply(Err(Error::SelectedBrowser));
  let (screen, _) = render(&state, "en-US", WINDOW);
  assert_shows(
    &screen,
    &["Search by name or URL", "selected browser is", "Site 0"],
  );
}

#[test]
fn list_scrolls_to_the_selection() {
  let mut state = state(60);
  state.select(59);
  let (screen, regions) = render(&state, "en-US", WINDOW);
  assert_shows(&screen, &["Site 59", "60 / 60"]);
  assert!(regions.scroll > 0);
  assert!(regions.area_of(Target::Row(59)).is_some());
}

#[test]
fn form_shows_fields_choices_and_buttons() {
  let (screen, regions) = render(&with_form(FormFocus::Field(0)), "en-US", WINDOW);
  assert_shows(
    &screen,
    &[
      "│ Edit",
      "› Name",
      "Site 0",
      "‹ Automatic ›",
      "‹ Isolated ›",
      "—",
      "Save",
      " Enter  Change",
    ],
  );
  for field in 0..FIELDS.len() {
    let target = Target::Form(FormFocus::Field(field));
    assert!(regions.area_of(target).is_some());
  }
  let mut failed = with_form(FormFocus::Save);
  failed.apply(Err(Error::Url));
  let (screen, _) = render(&failed, "en-US", WINDOW);
  assert_shows(
    &screen,
    &[
      "Enter a valid HTTP or HTTPS URL.",
      "› Save ‹",
      " Enter  Save",
    ],
  );
}

#[test]
fn short_form_keeps_the_focused_field_visible() {
  for field in 0..FIELDS.len() {
    let focus = FormFocus::Field(field);
    let (screen, regions) = render(&with_form(focus), "en-US", MIN_FRAME);
    assert!(
      regions.area_of(Target::Form(focus)).is_some(),
      "field {field}\n{screen}"
    );
  }
}

#[test]
fn dialogs_open_over_their_page() {
  let (screen, _) = render(&with_confirmation(), "en-US", WINDOW);
  assert_shows(
    &screen,
    &["keep its browser data?", "Ctrl+Delete", "Cancel"],
  );

  let mut editing = with_form(FormFocus::Field(1));
  if let Page::Form(page) = &mut editing.page {
    page.editor = Some(TextEditor::single_line(tr(lang(), "url"), "https://a.b/"));
  }
  let (screen, _) = render(&editing, "en-US", WINDOW);
  assert_shows(&screen, &["https://a.b/", "Enter Save"]);
}

#[test]
fn every_page_fits_every_size_and_locale() {
  let mut failed = state(3);
  failed.apply(Err(Error::Collision));
  let pages = [
    state(0),
    state(40),
    failed,
    with_form(FormFocus::Field(5)),
    with_form(FormFocus::Cancel),
    with_confirmation(),
  ];
  let theme = Theme::load_for_theme_name("argvus-dark");
  for locale in LOCALES {
    let labels = Labels::new(locale, Lang::for_domain(locale, "web-apps"));
    for size in SIZES {
      for page in &pages {
        let (screen, regions) = render_with(&theme, labels, page, size);
        assert!(!screen.trim().is_empty(), "{locale} {size:?}");
        let frame = Rect::new(0, 0, size.0, size.1);
        for (area, target) in &regions.targets {
          assert_eq!(area.intersection(frame), *area, "{locale} {target:?}");
          assert!(!area.is_empty(), "{locale} {size:?} {target:?}");
        }
      }
    }
  }
}
