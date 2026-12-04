//! Themed Snippets picker using the same configuration as the graphical picker.
use argvus_config_core::ConfigStore;
use argvus_i18n::{Lang, tr};
use argvus_tui::{
  picker,
  terminal::{TerminalGuard, install_panic_hook},
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
  style::Style,
  text::{Line, Span},
  widgets::Paragraph,
};
use serde::Deserialize;
use std::{
  env, fs,
  io::{self, Write},
  path::PathBuf,
  process::{Command, Stdio},
  thread::{self, JoinHandle},
  time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Deserialize)]
struct Snippet {
  name: String,
  content: String,
}

#[derive(Deserialize)]
pub(crate) struct Window {
  address: String,
  #[serde(default, rename = "initialClass")]
  initial_class: String,
}

impl Window {
  pub(crate) fn valid_address(self) -> Option<String> {
    address_is_valid(&self.address).then_some(self.address)
  }
}

pub(crate) fn active_window() -> Option<Window> {
  let result = Command::new("hyprctl")
    .args(["-j", "activewindow"])
    .output()
    .ok()?;
  if result.status.success() {
    serde_json::from_slice(&result.stdout).ok()
  } else {
    None
  }
}

fn address_is_valid(address: &str) -> bool {
  address != "0x0"
    && address.strip_prefix("0x").is_some_and(|digits| {
      !digits.is_empty()
        && digits.len() <= 16
        && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
        && digits.bytes().any(|byte| byte != b'0')
    })
}

fn read_snippets() -> Result<Vec<Snippet>, Box<dyn std::error::Error>> {
  let document = ConfigStore::from_environment()?.load_effective()?;
  match document
    .get("/snippets/items")
    .filter(|value| !value.is_null())
  {
    Some(value) => Ok(serde_json::from_value(value.clone())?),
    None => Ok(Vec::new()),
  }
}

fn search(snippets: &[Snippet], query: &str) -> Vec<usize> {
  let query = gtk::glib::casefold(query);
  snippets
    .iter()
    .enumerate()
    .filter_map(|(index, snippet)| {
      let name = gtk::glib::casefold(&snippet.name);
      query
        .split_whitespace()
        .all(|term| name.contains(term))
        .then_some(index)
    })
    .collect()
}

fn send(mut command: Command, content: &str) -> io::Result<()> {
  let mut tool = command
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()?;
  let written = tool
    .stdin
    .take()
    .ok_or_else(|| io::Error::other("no subprocess stdin"))?
    .write_all(content.as_bytes());
  let status = tool.wait()?;
  written?;
  if status.success() {
    Ok(())
  } else {
    Err(io::Error::other(status.to_string()))
  }
}

fn insertion_stamp() -> Option<(PathBuf, String)> {
  let root = env::var_os("ARGVUS_CACHE_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .or_else(|| {
      env::var_os("XDG_CACHE_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".cache")))
        .map(|cache| cache.join("argvus"))
    })?;
  let directory = root.join("hypr");
  fs::create_dir_all(&directory).ok()?;
  let path = directory.join("keyboard-layout-notify.suppress");
  let stamp = format!(
    "{}\n",
    SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs()
  );
  fs::write(&path, &stamp).ok()?;
  Some((path, stamp))
}

fn insert(content: &str, target: &str, picker: &str) -> Result<(), &'static str> {
  if !address_is_valid(target)
    || !address_is_valid(picker)
    || target == picker
    || active_window().is_none_or(|window| {
      window.address != picker || window.initial_class != "argvus-snippets-tui"
    })
  {
    return Err("error.snippet_focus");
  }
  crate::control_center::focus_window(target);
  for _ in 0..12 {
    if active_window().is_some_and(|window| window.address == target) {
      let stamp = insertion_stamp();
      let result = if active_window().is_some_and(|window| window.address == target) {
        let mut command = Command::new("wtype");
        command.arg("-");
        send(command, content).map_err(|_| "insert_error")
      } else {
        Err("error.snippet_focus")
      };
      if let Some((path, stamp)) = stamp {
        thread::sleep(Duration::from_secs(1));
        if fs::read_to_string(&path).ok().as_ref() == Some(&stamp) {
          let _ = fs::remove_file(path);
        }
      }
      if result.is_err() && active_window().is_some_and(|window| window.address == target) {
        crate::control_center::focus_window(picker);
      }
      return result;
    }
    thread::sleep(Duration::from_millis(25));
  }
  Err("error.snippet_focus")
}

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
  let locale = argvus_i18n::user_locale();
  let lang = Lang::for_domain(&locale, "launcher");
  let controls = Lang::for_domain(&locale, "control-center");
  let clipboard = Lang::for_domain(&locale, "clipboard");
  let emoji = Lang::for_domain(&locale, "emoji");
  let snippets = read_snippets()?;
  let dedicated = env::var("ARGVUS_SNIPPETS_TARGET")
    .ok()
    .filter(|target| address_is_valid(target))
    .zip(
      active_window()
        .filter(|window| window.initial_class == "argvus-snippets-tui")
        .and_then(Window::valid_address),
    );
  let mut query = String::new();
  let mut selected = None;
  let mut status = None;
  let mut job = None::<JoinHandle<Result<(), &'static str>>>;
  let mut theme = argvus_theme::LiveTheme::default();
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    theme.refresh();
    if job.as_ref().is_some_and(JoinHandle::is_finished)
      && let Some(finished) = job.take()
    {
      match finished.join().unwrap_or(Err("error.copy")) {
        Ok(()) => return Ok(()),
        Err(error) => status = Some(error),
      }
    }
    let matches = search(&snippets, &query);
    let index = matches
      .iter()
      .position(|entry| Some(*entry) == selected)
      .unwrap_or(0);
    selected = matches.get(index).copied();
    terminal.terminal_mut().draw(|frame| {
      let Some(view) = picker::layout(
        frame,
        &theme,
        tr(lang, "picker.snippets"),
        2,
        tr(controls, "control_center.terminal_window_is_too_small"),
      ) else {
        return;
      };
      frame.render_widget(
        Paragraph::new(vec![
          Line::default(),
          picker::search(&theme, tr(clipboard, "search_hint"), &query),
        ]),
        view.controls,
      );
      picker::results(
        frame,
        view.results,
        &theme,
        matches
          .iter()
          .map(|entry| Line::from(snippets[*entry].name.as_str())),
        selected.map(|_| index),
      );
      let mut detail = Vec::new();
      if let Some(status) = status {
        let message = match status {
          "error.copy" => tr(clipboard, status),
          "insert_error" => tr(emoji, status),
          _ => tr(lang, status),
        };
        detail.push(Line::styled(message, Style::new().fg(theme.error)));
      }
      if let Some(snippet) = selected.map(|entry| &snippets[entry]) {
        detail.push(Line::from(Span::styled(
          snippet.name.as_str(),
          picker::accent(&theme),
        )));
        detail.extend(
          snippet
            .content
            .lines()
            .take(usize::from(view.preview.height))
            .map(Line::from),
        );
      } else {
        detail.push(Line::from(if snippets.is_empty() {
          tr(controls, "control_center.snippets_empty")
        } else {
          tr(clipboard, "no_matches")
        }));
      }
      picker::preview(frame, view.preview, &theme, detail);
      let mut actions = vec![("↑↓", tr(clipboard, "navigate"))];
      if dedicated.is_some() {
        actions.extend([
          ("Enter", tr(emoji, "insert")),
          ("Ctrl+C", tr(clipboard, "copy")),
        ]);
      } else {
        actions.push(("Enter", tr(clipboard, "copy")));
      }
      actions.push(("Esc", tr(clipboard, "close")));
      picker::footer(frame, view.footer, &theme, &actions);
    })?;
    if !event::poll(Duration::from_millis(100))? {
      continue;
    }
    match event::read()? {
      Event::Paste(text) if job.is_none() => {
        query.extend(text.chars().filter(|character| !character.is_control()))
      }
      Event::Key(key) if key.kind != KeyEventKind::Release && job.is_none() => {
        status = None;
        match (key.code, key.modifiers) {
          (KeyCode::Esc, _) => return Ok(()),
          (KeyCode::Up, _) => selected = matches.get(index.saturating_sub(1)).copied(),
          (KeyCode::Down, _) => {
            selected = matches
              .get((index + 1).min(matches.len().saturating_sub(1)))
              .copied()
          }
          (KeyCode::Backspace, _) => {
            query.pop();
          }
          (KeyCode::Char(character), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
            query.push(character)
          }
          (KeyCode::Enter, _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
            if let Some(snippet) = selected.map(|entry| &snippets[entry]) {
              let content = snippet.content.clone();
              let target = dedicated.clone().filter(|_| key.code == KeyCode::Enter);
              job = Some(thread::spawn(move || {
                if let Some((target, picker)) = target {
                  insert(&content, &target, &picker)
                } else {
                  send(Command::new("wl-copy"), &content).map_err(|_| "error.copy")
                }
              }));
            }
          }
          _ => {}
        }
      }
      _ => {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn search_matches_names_without_exposing_content() {
    let snippet = Snippet {
      name: "Café de teste".into(),
      content: "secret".into(),
    };
    assert_eq!(search(std::slice::from_ref(&snippet), "CAFÉ TESTE"), [0]);
    assert!(search(&[snippet], "secret").is_empty());
  }

  #[test]
  fn invalid_focus_addresses_cannot_be_dispatched() {
    for value in ["", "0x0", "0x000", "0x1\"}", "0x00123456789abcdef1"] {
      assert!(!address_is_valid(value));
    }
    assert!(address_is_valid("0xAbCd1234"));
  }
}
