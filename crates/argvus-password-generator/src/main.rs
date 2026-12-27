//! Keyboard-first password generator.
mod clipboard;
mod generator;
mod gtk_view;
mod view;

use argvus_i18n::Lang;
#[cfg(test)]
use argvus_theme::Theme;
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use generator::Mode;
use std::{
  io::{self, IsTerminal},
  process::ExitCode,
  thread::{self, JoinHandle},
  time::Duration,
};

const MODES: [&str; 3] = ["random", "words", "pin"];

struct Generator {
  tab: usize,
  focus: usize,
  lengths: [usize; 3],
  options: [[bool; 2]; 2],
  value: Option<String>,
  status: &'static str,
  copy: Option<JoinHandle<io::Result<()>>>,
}

impl Generator {
  fn new() -> Self {
    let mut state = Self {
      tab: 0,
      focus: 0,
      lengths: [20, 8, 6],
      options: [[false; 2]; 2],
      value: None,
      status: "",
      copy: None,
    };
    state.generate();
    state
  }

  fn mode(&self) -> Mode {
    match self.tab {
      0 => Mode::Random {
        numbers: self.options[0][0],
        symbols: self.options[0][1],
      },
      1 => Mode::Words {
        capitalize: self.options[1][0],
        full: self.options[1][1],
      },
      _ => Mode::Pin,
    }
  }

  fn generate(&mut self) {
    self.value = self.mode().generate(self.lengths[self.tab]);
    self.status = if self.value.is_some() {
      ""
    } else {
      "generation_error"
    };
  }

  fn last_row(&self) -> usize {
    if self.tab == 2 { 1 } else { 3 }
  }

  fn select(&mut self, delta: isize) {
    self.focus = self.focus.saturating_add_signed(delta).min(self.last_row());
  }

  fn adjust(&mut self, delta: isize) {
    match self.focus {
      0 => self.tab = (self.tab as isize + delta).rem_euclid(MODES.len() as isize) as usize,
      1 => {
        let (min, max) = self.mode().limits();
        let length = &mut self.lengths[self.tab];
        let next = length.saturating_add_signed(delta).clamp(min, max);
        if next == *length {
          return;
        }
        *length = next;
      }
      _ => return,
    }
    self.generate();
  }

  fn copy_password(&mut self) {
    if self.copy.is_none()
      && let Some(value) = self.value.clone()
    {
      self.copy = thread::Builder::new()
        .spawn(move || clipboard::copy_sensitive(&value))
        .ok();
      self.status = if self.copy.is_some() {
        ""
      } else {
        "copy_error"
      };
    }
  }

  fn update_copy(&mut self) {
    if self.copy.as_ref().is_some_and(JoinHandle::is_finished)
      && let Some(copy) = self.copy.take()
    {
      self.status = if matches!(copy.join(), Ok(Ok(()))) {
        "copied"
      } else {
        "copy_error"
      };
    }
  }

  fn handle(&mut self, key: KeyCode) {
    match key {
      KeyCode::Up | KeyCode::Char('k') => self.select(-1),
      KeyCode::Down | KeyCode::Char('j') => self.select(1),
      KeyCode::Tab => self.focus = (self.focus + 1) % (self.last_row() + 1),
      KeyCode::BackTab => self.focus = (self.focus + self.last_row()) % (self.last_row() + 1),
      KeyCode::Left => self.adjust(-1),
      KeyCode::Right => self.adjust(1),
      KeyCode::Enter | KeyCode::Char(' ') if self.focus >= 2 => {
        let option = &mut self.options[self.tab][self.focus - 2];
        *option = !*option;
        self.generate();
      }
      KeyCode::Char('r' | 'R') => self.generate(),
      KeyCode::Char('c' | 'C') => self.copy_password(),
      _ => {}
    }
  }
}

fn main() -> ExitCode {
  match std::env::args_os().nth(1).as_deref() {
    Some(argument) if argument == "--gtk" => return ExitCode::from(gtk_view::run().get()),
    None => {}
    _ => {
      eprintln!("usage: argvus password-generator");
      return ExitCode::FAILURE;
    }
  }
  if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
    eprintln!("usage: argvus password-generator");
    return ExitCode::FAILURE;
  }
  if let Err(error) = run() {
    eprintln!("argvus password-generator: {error}");
    return ExitCode::FAILURE;
  }
  ExitCode::SUCCESS
}

fn run() -> io::Result<()> {
  let locale = argvus_i18n::user_locale();
  let lang = Lang::for_domain(&locale, "password-generator");
  let hints = Lang::for_domain(&locale, "clipboard");
  let settings = Lang::for_domain(&locale, "control-center");
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  let mut generator = Generator::new();
  let mut theme = argvus_theme::LiveTheme::default();
  let mut dirty = true;
  loop {
    dirty |= theme.refresh();
    if dirty {
      terminal
        .terminal_mut()
        .draw(|frame| generator.render(frame, &theme, lang, hints, settings))?;
      dirty = false;
    }
    if generator.copy.as_ref().is_some_and(JoinHandle::is_finished) {
      generator.update_copy();
      dirty = true;
    }
    if event::poll(Duration::from_millis(100))? {
      match event::read()? {
        Event::Key(key) if key.kind != KeyEventKind::Release => {
          if key.code == KeyCode::Esc
            || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
          {
            return Ok(());
          }
          if !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER)
          {
            generator.handle(key.code);
            dirty = true;
          }
        }
        Event::Resize(_, _) => dirty = true,
        _ => {}
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn keyboard_navigation_retains_settings_and_limits() {
    let mut state = Generator::new();
    state.handle(KeyCode::Down);
    for _ in 0..100 {
      state.handle(KeyCode::Right);
    }
    assert_eq!(state.lengths[0], 100);
    assert_eq!(state.value.as_ref().unwrap().len(), 100);
    state.handle(KeyCode::Down);
    state.handle(KeyCode::Char(' '));
    assert!(state.options[0][0]);
    state.handle(KeyCode::BackTab);
    state.handle(KeyCode::BackTab);
    state.handle(KeyCode::Left);
    assert_eq!(state.tab, 2);
    state.handle(KeyCode::Down);
    state.handle(KeyCode::Down);
    assert_eq!(state.focus, 1);
    assert_eq!(state.value.as_ref().unwrap().len(), 6);
    state.handle(KeyCode::BackTab);
    state.handle(KeyCode::Right);
    assert_eq!(state.lengths[0], 100);
    assert!(state.options[0][0]);
  }

  #[test]
  fn header_and_controls_follow_the_active_palette() {
    let state = Generator::new();
    let lang = Lang::for_domain("en-US", "password-generator");
    let hints = Lang::for_domain("en-US", "clipboard");
    let settings = Lang::for_domain("en-US", "control-center");
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();

    for (name, accent) in [("argvus-dark", "#3070c0"), ("argvus-light", "#763020")] {
      let theme = Theme::load_for_theme_name_and_accent(name, Some(accent));
      terminal
        .draw(|frame| state.render(frame, &theme, lang, hints, settings))
        .unwrap();
      let buffer = terminal.backend().buffer();
      assert_eq!(buffer[(3, 1)].symbol(), "A");
      assert_eq!(buffer[(3, 1)].bg, theme.accent);
      assert_eq!(buffer[(3, 1)].fg, theme.selected_foreground);
      assert_eq!(buffer[(12, 1)].symbol(), "P");
      assert_eq!(buffer[(12, 1)].fg, theme.accent);
      assert_eq!(buffer[(2, 2)].fg, theme.border);
      assert_eq!(buffer[(3, 4)].bg, theme.selected_background);
      assert_eq!(buffer[(4, 6)].fg, theme.accent);
    }
  }

  #[test]
  fn background_is_painted_only_in_high_contrast() {
    let state = Generator::new();
    let lang = Lang::for_domain("en-US", "password-generator");
    let hints = Lang::for_domain("en-US", "clipboard");
    let settings = Lang::for_domain("en-US", "control-center");
    let mut theme = Theme::load_for_theme_name_and_accent("argvus-dark", None);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();

    for (high_contrast, expected) in [
      (false, ratatui::style::Color::Reset),
      (true, theme.background),
    ] {
      theme.high_contrast = high_contrast;
      terminal
        .draw(|frame| state.render(frame, &theme, lang, hints, settings))
        .unwrap();
      assert_eq!(terminal.backend().buffer()[(1, 1)].bg, expected);
    }
  }

  #[test]
  fn draws_at_compact_sizes() {
    let state = Generator::new();
    let lang = Lang::for_domain("en-US", "password-generator");
    let hints = Lang::for_domain("en-US", "clipboard");
    let settings = Lang::for_domain("en-US", "control-center");
    let theme = Theme::load();
    for (width, height) in [(20, 6), (32, 18), (80, 24)] {
      let backend = ratatui::backend::TestBackend::new(width, height);
      let mut terminal = ratatui::Terminal::new(backend).unwrap();
      terminal
        .draw(|frame| state.render(frame, &theme, lang, hints, settings))
        .unwrap();
    }
  }
}
