//! Themed GTK and terminal viewers for a private dictation result.

use std::{
  cell::Cell,
  io::IsTerminal,
  process::{Command, ExitCode},
  rc::Rc,
  time::Duration,
};

use argvus_i18n::Lang;
use argvus_theme_selector::picker;
use gtk::prelude::*;

use crate::exec::{Failure, Outcome};

pub(crate) fn title(lang: Lang) -> &'static str {
  argvus_i18n::tr(lang, "window_title")
}

pub(crate) fn show(text: &str, lang: Lang) -> Result<(), Failure> {
  if crate::dispatch::prefers_terminal("speech_recognition").unwrap_or(true) {
    let executable = std::env::current_exe().map_err(Failure::new)?;
    let result = Command::new(&executable)
      .args([
        "tui-terminal",
        "--class",
        "argvus-speech-recognition-tui",
        "--profile",
        "tui-app",
        "--title",
        title(lang),
        "--",
      ])
      .arg(&executable)
      .args(["dictation", "--result-tui"])
      .status();
    if result.is_ok_and(|status| status.success()) {
      return Ok(());
    }
  }
  show_gtk(text, title(lang), lang, false)
}

fn copy_to_clipboard(text: &str) -> Result<(), Failure> {
  use std::io::Write;

  let wl_copy = crate::exec::find_on_path("wl-copy").ok_or_else(|| Failure::new("wl-copy"))?;
  let runtime =
    crate::exec::env_nonempty("XDG_RUNTIME_DIR").ok_or_else(|| Failure::new("XDG_RUNTIME_DIR"))?;
  let mut data = tempfile::NamedTempFile::new_in(runtime).map_err(Failure::new)?;
  data.write_all(text.as_bytes()).map_err(Failure::new)?;

  // Wait for wl-copy to fork after handing the selection to Wayland. The
  // forked owner lives in its own service when the viewer and worker close.
  let mut command = Command::new("systemd-run");
  command.args([
    "--user",
    "--quiet",
    "--collect",
    "--service-type=forking",
    "--property=TimeoutStartSec=5s",
    "--property=PartOf=graphical-session.target argvus-session.target",
  ]);
  let mut input = std::ffi::OsString::from("--property=StandardInput=file:");
  input.push(data.path());
  command.arg(input);
  if let Some(display) = crate::exec::env_nonempty("WAYLAND_DISPLAY") {
    let mut arg = std::ffi::OsString::from("--setenv=WAYLAND_DISPLAY=");
    arg.push(display);
    command.arg(arg);
  }
  let output = command.arg(wl_copy).output().map_err(Failure::new)?;
  if output.status.success() {
    Ok(())
  } else {
    Err(Failure::new(format!(
      "wl-copy: {}: {}",
      output.status,
      String::from_utf8_lossy(&output.stderr).trim()
    )))
  }
}

fn copy_feedback(text: &str, lang: Lang) -> (String, bool) {
  match copy_to_clipboard(text) {
    Ok(()) => (lang.tr("copied"), true),
    Err(error) => {
      eprintln!("{}", error.message());
      (
        Lang::for_domain(&lang.locale(), "clipboard").tr("error.copy"),
        false,
      )
    }
  }
}

pub(crate) fn show_gtk(
  text: &str,
  title: &str,
  lang: Lang,
  layer_shell: bool,
) -> Result<(), Failure> {
  let application;
  let window = if layer_shell {
    gtk::init().map_err(Failure::new)?;
    picker::window("argvus-ocr", &format!("ARGVUS {title}"), &lang.locale())
  } else {
    application = gtk::Application::builder()
      .application_id("sh.argvus.SpeechRecognition")
      .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
      .build();
    application
      .register(None::<&gtk::gio::Cancellable>)
      .map_err(Failure::new)?;
    let window: gtk::Window = gtk::ApplicationWindow::builder()
      .application(&application)
      .title(format!("ARGVUS {title}"))
      .decorated(false)
      .build()
      .upcast();
    picker::style_toplevel(&window, &lang.locale());
    window
  };
  let panel = picker::panel(&window, title);
  panel.set_direction(match lang.direction() {
    argvus_i18n::TextDirection::LeftToRight => gtk::TextDirection::Ltr,
    argvus_i18n::TextDirection::RightToLeft => gtk::TextDirection::Rtl,
  });
  let clipboard = Lang::for_domain(&lang.locale(), "clipboard");
  let has_text = !text.trim().is_empty();
  let view = gtk::TextView::builder()
    .editable(false)
    .wrap_mode(gtk::WrapMode::WordChar)
    .css_classes(["speech-transcript"])
    .build();
  view.buffer().set_text(if has_text {
    text
  } else {
    argvus_i18n::tr(lang, "empty_result")
  });
  let pages = gtk::Stack::new();
  pages.set_vexpand(true);
  panel.append(&pages);
  let result = gtk::Box::new(gtk::Orientation::Vertical, 12);
  pages.add_named(&result, Some("result"));
  result.append(
    &gtk::ScrolledWindow::builder()
      .vexpand(true)
      .child(&view)
      .build(),
  );
  let status = gtk::Label::builder()
    .accessible_role(gtk::AccessibleRole::Status)
    .build();
  status.set_xalign(0.0);
  result.append(&status);
  picker::footer(
    &result,
    &[
      (
        if has_text { "Enter" } else { "" },
        argvus_i18n::tr(clipboard, "copy"),
      ),
      ("Esc", argvus_i18n::tr(clipboard, "close")),
    ],
  );

  let confirmation = gtk::Box::new(gtk::Orientation::Vertical, 12);
  let question = gtk::Label::builder()
    .label(lang.tr("confirm_uncopied"))
    .wrap(true)
    .xalign(0.0)
    .build();
  confirmation.append(&question);
  let choices = gtk::ListBox::new();
  let cancel = picker::row("", argvus_i18n::tr(clipboard, "cancel"), "", "");
  let discard = picker::row("", argvus_i18n::tr(clipboard, "close"), "", "");
  choices.append(&cancel);
  choices.append(&discard);
  confirmation.append(&choices);
  let space = gtk::Box::new(gtk::Orientation::Vertical, 0);
  space.set_vexpand(true);
  confirmation.append(&space);
  picker::footer(
    &confirmation,
    &[
      ("↑ ↓", argvus_i18n::tr(clipboard, "navigate")),
      (
        "Enter",
        argvus_i18n::tr(
          Lang::for_domain(&lang.locale(), "control-center"),
          "control_center.hint.select",
        ),
      ),
      ("Esc", argvus_i18n::tr(clipboard, "cancel")),
    ],
  );
  pages.add_named(&confirmation, Some("confirm"));
  pages.set_visible_child(&result);

  let running = gtk::glib::MainLoop::new(None, false);
  let loop_on_discard = running.clone();
  let stack = pages.clone();
  let transcript = view.clone();
  let weak = window.downgrade();
  choices.connect_row_activated(move |_, row| {
    if row.index() == 0 {
      stack.set_visible_child_name("result");
      transcript.grab_focus();
    } else if let Some(window) = weak.upgrade() {
      loop_on_discard.quit();
      window.destroy();
    }
  });

  let loop_on_close = running.clone();
  let copied = Rc::new(Cell::new(false));
  let copied_on_close = Rc::clone(&copied);
  let stack = pages.clone();
  let list = choices.clone();
  window.connect_close_request(move |_| {
    if !has_text || copied_on_close.get() {
      loop_on_close.quit();
      return gtk::glib::Propagation::Proceed;
    }
    if stack.visible_child_name().as_deref() != Some("confirm") {
      stack.set_visible_child_name("confirm");
      list.select_row(Some(&cancel));
      cancel.grab_focus();
    }
    gtk::glib::Propagation::Stop
  });
  let keys = gtk::EventControllerKey::new();
  keys.set_propagation_phase(gtk::PropagationPhase::Capture);
  let weak = window.downgrade();
  let copy = text.to_owned();
  if layer_shell {
    choices.set_activate_on_single_click(true);
  }
  let transcript = view.clone();
  keys.connect_key_pressed(move |_, key, _, _| {
    if pages.visible_child_name().as_deref() == Some("confirm") {
      match key {
        gtk::gdk::Key::Escape => {
          pages.set_visible_child_name("result");
          transcript.grab_focus();
        }
        gtk::gdk::Key::Return | gtk::gdk::Key::KP_Enter | gtk::gdk::Key::ISO_Enter => {
          if let Some(row) = choices.selected_row() {
            row.activate();
          }
        }
        _ => return gtk::glib::Propagation::Proceed,
      }
      return gtk::glib::Propagation::Stop;
    }
    match key {
      gtk::gdk::Key::Escape => {
        if let Some(window) = weak.upgrade() {
          window.close();
        }
      }
      gtk::gdk::Key::Return | gtk::gdk::Key::KP_Enter | gtk::gdk::Key::ISO_Enter if has_text => {
        let (message, success) = copy_feedback(&copy, lang);
        copied.set(copied.get() || success);
        status.set_text(&message);
      }
      _ => return gtk::glib::Propagation::Proceed,
    }
    gtk::glib::Propagation::Stop
  });
  window.add_controller(keys);
  window.present();
  view.grab_focus();
  running.run();
  Ok(())
}

pub(crate) fn tui(text: &str, title: &str, lang: Lang) -> Outcome {
  render_tui(text, title, lang)
    .map(|()| ExitCode::SUCCESS)
    .map_err(Failure::new)
}

fn render_tui(text: &str, title: &str, lang: Lang) -> std::io::Result<()> {
  use argvus_tui::confirm::{ConfirmDialog, ConfirmOutcome, ConfirmState, draw_confirm};
  use crossterm::event::{self, Event, KeyCode, KeyEventKind};
  use ratatui::{
    layout::{Constraint, Layout, Margin},
    style::Style,
    widgets::Paragraph,
  };
  if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
    return Err(std::io::Error::other("TTY required"));
  }
  let clipboard = Lang::for_domain(&lang.locale(), "clipboard");
  let mut theme = argvus_theme::LiveTheme::default();
  let has_text = !text.trim().is_empty();
  let display: String = if has_text {
    text
  } else {
    argvus_i18n::tr(lang, "empty_result")
  }
  .chars()
  .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
  .collect();
  let mut terminal = argvus_tui::terminal::TerminalGuard::new()?;
  let mut offset: usize = 0;
  let mut page = 1;
  let mut status = String::new();
  let mut copied = false;
  let mut confirmation: Option<ConfirmState> = None;
  loop {
    theme.refresh();
    terminal.terminal_mut().draw(|frame| {
      let area = frame.area().inner(Margin::new(1, 0));
      let [header, body, feedback, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(2),
      ])
      .areas(area);
      argvus_tui::chrome::draw_live_header(frame, header, &theme, title, None);
      page = usize::from(body.height).max(1);
      let lines = argvus_tui::text::wrap_to_width(&display, usize::from(body.width).max(1));
      offset = offset.min(lines.len().saturating_sub(page));
      let visible = lines
        .into_iter()
        .skip(offset)
        .take(page)
        .collect::<Vec<_>>()
        .join("\n");
      frame.render_widget(
        Paragraph::new(visible).style(Style::new().fg(theme.foreground)),
        body,
      );
      frame.render_widget(
        Paragraph::new(status.as_str()).style(Style::new().fg(theme.foreground)),
        feedback,
      );
      argvus_tui::picker::footer(
        frame,
        footer,
        &theme,
        &[
          ("↑ ↓ · PgUp/PgDn", argvus_i18n::tr(clipboard, "navigate")),
          (
            if has_text { "Enter" } else { "" },
            if has_text {
              argvus_i18n::tr(clipboard, "copy")
            } else {
              ""
            },
          ),
          ("Esc", argvus_i18n::tr(clipboard, "close")),
        ],
      );
      if let Some(state) = &confirmation {
        draw_confirm(
          frame,
          area,
          &theme,
          ConfirmDialog {
            title,
            message: argvus_i18n::tr(lang, "confirm_uncopied"),
            confirm: argvus_i18n::tr(clipboard, "close"),
            cancel: argvus_i18n::tr(clipboard, "cancel"),
            danger: false,
            deadline: None,
          },
          state,
        );
      }
    })?;
    if event::poll(Duration::from_millis(250))?
      && let Event::Key(key) = event::read()?
      && key.kind != KeyEventKind::Release
    {
      if let Some(state) = &mut confirmation {
        match state.handle(key.code) {
          ConfirmOutcome::Confirmed => return Ok(()),
          ConfirmOutcome::Cancelled => confirmation = None,
          ConfirmOutcome::Pending => {}
        }
        continue;
      }
      match key.code {
        KeyCode::Esc if copied || !has_text => return Ok(()),
        KeyCode::Esc => confirmation = Some(ConfirmState::new()),
        KeyCode::Up => offset = offset.saturating_sub(1),
        KeyCode::Down => offset = offset.saturating_add(1),
        KeyCode::PageUp => offset = offset.saturating_sub(page),
        KeyCode::PageDown => offset = offset.saturating_add(page),
        KeyCode::Enter if has_text => {
          let (message, success) = copy_feedback(text, lang);
          status = message;
          copied |= success;
        }
        _ => {}
      }
    }
  }
}
