use crate::{FIELDS, Form, choice_label};
use argvus_i18n::{Lang, tr};
use argvus_tui::{
  confirm::{ConfirmDialog, ConfirmOutcome, ConfirmState, draw_confirm},
  picker,
  terminal::{TerminalGuard, install_panic_hook},
  text_editor::{EditorOutcome, TextEditor},
};
use argvus_web_apps_core::{App, Error, Store};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{text::Line, widgets::Paragraph};
use std::{
  sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
  },
  thread::{self, JoinHandle},
  time::Duration,
};

enum Page {
  List,
  Form(Form, usize),
  Confirm(App, bool, ConfirmState),
}

enum Update {
  Apps(Vec<App>),
  Form(Box<Form>),
  Launched,
}

struct State {
  page: Page,
  editor: Option<TextEditor>,
  apps: Vec<App>,
  query: String,
  selected: Option<String>,
  status: &'static str,
}

pub(crate) fn run(store: Store, lang: Lang) -> Result<(), Error> {
  install_panic_hook();
  let stopped = Arc::new(AtomicBool::new(false));
  let mut signals = Vec::new();
  for signal in [
    signal_hook::consts::SIGINT,
    signal_hook::consts::SIGTERM,
    signal_hook::consts::SIGHUP,
  ] {
    signals.push(signal_hook::flag::register(signal, Arc::clone(&stopped))?);
  }
  let result = event_loop(store, lang, &stopped);
  for signal in signals {
    signal_hook::low_level::unregister(signal);
  }
  result
}

fn event_loop(store: Store, lang: Lang, stopped: &AtomicBool) -> Result<(), Error> {
  let mut terminal = TerminalGuard::new()?;
  let mut state = State {
    page: Page::List,
    editor: None,
    apps: Vec::new(),
    query: String::new(),
    selected: None,
    status: "loading",
  };
  let mut job = Some(start(&store, |store| store.list().map(Update::Apps)));
  let mut theme = argvus_theme::LiveTheme::default();
  while !stopped.load(Ordering::Relaxed) {
    theme.refresh();
    if job.as_ref().is_some_and(|job| job.is_finished())
      && let Some(job) = job.take()
    {
      state.status = "";
      match job.join() {
        Ok(Ok(Update::Apps(apps))) => {
          state.apps = apps;
          state.page = Page::List;
        }
        Ok(Ok(Update::Form(form))) => state.page = Page::Form(*form, 0),
        Ok(Ok(Update::Launched)) => state.status = "launched",
        Ok(Err(error)) => state.status = error.key(),
        Err(_) => state.status = "error.storage",
      }
    }
    let visible: Vec<_> = state
      .apps
      .iter()
      .filter(|app| app.matches(&state.query))
      .cloned()
      .collect();
    let index = visible
      .iter()
      .position(|app| Some(&app.id) == state.selected.as_ref())
      .unwrap_or_default();
    state.selected = visible.get(index).map(|app| app.id.clone());
    terminal.terminal_mut().draw(|frame| {
      let Some(view) = picker::layout(
        frame,
        &theme,
        tr(lang, "title"),
        2,
        tr(lang, "small_terminal"),
      ) else {
        return;
      };
      match &state.page {
        Page::List | Page::Confirm(..) => {
          frame.render_widget(
            Paragraph::new(picker::search(&theme, tr(lang, "search"), &state.query)),
            view.controls,
          );
          picker::results(
            frame,
            view.results,
            &theme,
            visible.iter().map(|app| Line::from(app.name.as_str())),
            state.selected.as_ref().map(|_| index),
          );
          if let Some(app) = visible.get(index) {
            picker::preview(
              frame,
              view.preview,
              &theme,
              vec![
                Line::from(app.url.as_str()),
                Line::from(choice_label(lang, app.browser.as_deref().unwrap_or("auto"))),
              ],
            );
          } else if state.status.is_empty() {
            picker::preview(
              frame,
              view.preview,
              &theme,
              vec![Line::from(tr(
                lang,
                if state.apps.is_empty() {
                  "empty"
                } else {
                  "no_results"
                },
              ))],
            );
          }
          picker::footer(
            frame,
            view.footer,
            &theme,
            &[
              ("Enter", tr(lang, "launch")),
              ("Ctrl+N", tr(lang, "new")),
              ("Ctrl+E", tr(lang, "edit")),
              ("Ctrl+Del", tr(lang, "remove")),
              ("Esc", tr(lang, "cancel")),
            ],
          );
        }
        Page::Form(form, field) => {
          let rows = FIELDS
            .iter()
            .zip(&form.values)
            .enumerate()
            .map(|(index, (key, value))| {
              let value = if form.choices(index).is_empty() || value.is_empty() {
                value.clone()
              } else {
                choice_label(lang, value)
              };
              Line::from(format!("{}  {}", tr(lang, key), value))
            });
          picker::results(frame, view.results, &theme, rows, Some(*field));
          picker::footer(
            frame,
            view.footer,
            &theme,
            &[
              ("Tab", tr(lang, "navigate")),
              ("Enter", tr(lang, "change")),
              ("Ctrl+S", tr(lang, "save")),
              ("Esc", tr(lang, "cancel")),
            ],
          );
        }
      }
      if !state.status.is_empty() {
        frame.render_widget(Paragraph::new(tr(lang, state.status)), view.controls);
      }
      if let Page::Confirm(app, purge, confirm) = &state.page {
        let message = format!(
          "{}\n{}",
          tr(
            lang,
            if *purge {
              "confirm_profile"
            } else if app.isolated {
              "confirm_remove_isolated"
            } else {
              "confirm_remove"
            }
          ),
          app.name
        );
        draw_confirm(
          frame,
          frame.area(),
          &theme,
          ConfirmDialog {
            title: tr(lang, "remove"),
            message: &message,
            confirm: tr(lang, if *purge { "remove_profile" } else { "remove" }),
            cancel: tr(lang, "cancel"),
            danger: true,
            deadline: None,
          },
          confirm,
        );
      }
      if let Some(editor) = &state.editor {
        editor.draw(frame, frame.area(), &theme, tr(lang, "editor_hint"));
      }
    })?;
    if !event::poll(Duration::from_millis(100))? {
      continue;
    }
    let input = event::read()?;
    if job.is_some() {
      continue;
    }
    if let Event::Paste(text) = &input {
      if let Some(editor) = &mut state.editor {
        editor.paste(text);
      } else if matches!(state.page, Page::List) {
        state.query.extend(text.chars().filter(|c| !c.is_control()));
      }
      continue;
    }
    let Event::Key(key) = input else {
      continue;
    };
    if key.kind == KeyEventKind::Release {
      continue;
    }
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    if control && key.code == KeyCode::Char('c') && state.editor.is_none() {
      return Ok(());
    }
    if let Some(editor) = &mut state.editor {
      match editor.handle(key) {
        EditorOutcome::Saved(value) => {
          if let Page::Form(form, field) = &mut state.page {
            form.values[*field] = value;
          }
          state.editor = None;
        }
        EditorOutcome::Cancelled => state.editor = None,
        _ => {}
      }
      continue;
    }
    state.status = "";
    match &mut state.page {
      Page::List => match key.code {
        KeyCode::Esc => return Ok(()),
        KeyCode::Up | KeyCode::BackTab => {
          state.selected = visible
            .get(index.saturating_sub(1))
            .map(|app| app.id.clone())
        }
        KeyCode::Down | KeyCode::Tab => {
          state.selected = visible
            .get((index + 1).min(visible.len().saturating_sub(1)))
            .map(|app| app.id.clone())
        }
        KeyCode::Char('n') if control => {
          job = Some(start(&store, |_| {
            Ok(Update::Form(Box::new(Form::new(None))))
          }))
        }
        KeyCode::Char('e') if control => {
          if let Some(app) = visible.get(index).cloned() {
            job = Some(start(&store, move |_| {
              Ok(Update::Form(Box::new(Form::new(Some(app)))))
            }));
          }
        }
        KeyCode::Delete if control => {
          if let Some(app) = visible.get(index).cloned() {
            state.page = Page::Confirm(app, false, ConfirmState::new());
          }
        }
        KeyCode::Enter => {
          if let Some(id) = state.selected.clone() {
            job = Some(start(&store, move |store| {
              store.launch(&id).map(|()| Update::Launched)
            }));
          }
        }
        KeyCode::Backspace => {
          state.query.pop();
        }
        KeyCode::Char(character) if !control && !key.modifiers.contains(KeyModifiers::ALT) => {
          state.query.push(character)
        }
        _ => {}
      },
      Page::Form(form, field) => match key.code {
        KeyCode::Esc => state.page = Page::List,
        KeyCode::Tab | KeyCode::Down => *field = (*field + 1) % FIELDS.len(),
        KeyCode::BackTab | KeyCode::Up => *field = (*field + FIELDS.len() - 1) % FIELDS.len(),
        KeyCode::Char('s') if control => {
          let form = form.clone();
          job = Some(start(&store, move |store| {
            form.save(&store)?;
            store.list().map(Update::Apps)
          }));
        }
        KeyCode::Enter | KeyCode::Left | KeyCode::Right => {
          let choices = form.choices(*field);
          if choices.is_empty() {
            state.editor = Some(TextEditor::single_line(
              tr(lang, FIELDS[*field]),
              &form.values[*field],
            ));
          } else {
            let current = choices
              .iter()
              .position(|choice| *choice == form.values[*field])
              .unwrap_or_default();
            let step = if key.code == KeyCode::Left {
              choices.len() - 1
            } else {
              1
            };
            form.values[*field] = choices[(current + step) % choices.len()].into();
          }
        }
        _ => {}
      },
      Page::Confirm(app, purge, confirm) => {
        if app.isolated && !*purge && control && key.code == KeyCode::Delete {
          *purge = true;
          *confirm = ConfirmState::new();
          continue;
        }
        match confirm.handle(key.code) {
          ConfirmOutcome::Confirmed => {
            let id = app.id.clone();
            let purge = *purge;
            job = Some(start(&store, move |store| {
              store.remove(&id, purge)?;
              store.list().map(Update::Apps)
            }));
          }
          ConfirmOutcome::Cancelled => state.page = Page::List,
          _ => {}
        }
      }
    }
    if job.is_some() {
      state.status = "loading";
    }
  }
  Ok(())
}

fn start(
  store: &Store,
  operation: impl FnOnce(Store) -> Result<Update, Error> + Send + 'static,
) -> JoinHandle<Result<Update, Error>> {
  let store = store.clone();
  thread::spawn(move || operation(store))
}
