use super::{Agent, matching};
use argvus_i18n::{I18n, Lang, tr};
use argvus_tui::{
  picker,
  terminal::{TerminalGuard, install_panic_hook},
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{style::Style, text::Line, widgets::Paragraph};
use std::{
  io::{self, IsTerminal},
  os::unix::process::CommandExt,
  process::{Command, Stdio},
  thread::{self, JoinHandle},
  time::Duration,
};

pub(super) fn run(agents: &[Agent], ai: &I18n, uninstall: bool) -> io::Result<()> {
  if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
    return Err(io::Error::other(ai.tr("terminal_error")));
  }
  let hints = Lang::for_domain(ai.locale(), "clipboard");
  let controls = Lang::for_domain(ai.locale(), "control-center");
  let mut theme = argvus_theme::LiveTheme::default();
  let title = ai.tr(if uninstall {
    "uninstall_title"
  } else {
    "title"
  });
  let search = ai.tr("selector.search");
  let commit = ai.tr("confirm_uninstall");
  let cancel = ai.tr("cancel");
  let mut query = String::new();
  let mut selection = None;
  let mut confirmation = None::<&Agent>;
  let mut job = None::<JoinHandle<io::Result<bool>>>;
  let mut failed = false;
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    theme.refresh();
    if job.as_ref().is_some_and(JoinHandle::is_finished)
      && let Some(finished) = job.take()
    {
      if matches!(finished.join(), Ok(Ok(true))) {
        return Ok(());
      }
      failed = true;
    }
    let matches = matching(agents, &query);
    let index = matches
      .iter()
      .position(|id| selection == Some(*id))
      .unwrap_or(0);
    selection = matches.get(index).copied();
    let agent = selection.map(|id| &agents[id]);
    terminal.terminal_mut().draw(|frame| {
      let Some(view) = picker::layout(
        frame,
        &theme,
        &title,
        2,
        tr(controls, "control_center.terminal_window_is_too_small"),
      ) else {
        return;
      };
      frame.render_widget(
        Paragraph::new(vec![
          Line::default(),
          picker::search(&theme, &search, &query),
        ]),
        view.controls,
      );
      picker::results(
        frame,
        view.results,
        &theme,
        matches.iter().map(|id| Line::from(agents[*id].name)),
        selection.map(|_| index),
      );
      let detail = if failed {
        vec![Line::styled(
          ai.tr("menu_error"),
          Style::new().fg(theme.error),
        )]
      } else if job.is_some() {
        vec![Line::styled(
          tr(hints, "loading"),
          Style::new().fg(theme.muted),
        )]
      } else if let Some(agent) = confirmation {
        vec![
          Line::styled(&commit, picker::accent(&theme)),
          Line::from(agent.name),
        ]
      } else if let Some(agent) = agent {
        vec![
          Line::styled(agent.name, picker::accent(&theme)),
          Line::from(agent.description.as_str()),
        ]
      } else {
        let key = if agents.is_empty() {
          if uninstall {
            "no_managed_agents"
          } else {
            "empty"
          }
        } else {
          "selector.no_matches"
        };
        vec![Line::styled(ai.tr(key), Style::new().fg(theme.muted))]
      };
      picker::preview(frame, view.preview, &theme, detail);
      let actions = [
        ("↑↓", tr(hints, "navigate")),
        (
          "Enter",
          if uninstall {
            &commit
          } else {
            tr(controls, "control_center.hint.run")
          },
        ),
        ("Esc", tr(hints, "close")),
      ];
      let confirm_actions = [("Enter", commit.as_str()), ("Esc", cancel.as_str())];
      picker::footer(
        frame,
        view.footer,
        &theme,
        if confirmation.is_some() {
          &confirm_actions
        } else {
          &actions
        },
      );
    })?;
    if !event::poll(Duration::from_millis(100))? {
      continue;
    }
    let Event::Key(key) = event::read()? else {
      continue;
    };
    if key.kind != KeyEventKind::Press || job.is_some() {
      continue;
    }
    failed = false;
    match key.code {
      KeyCode::Esc if confirmation.is_some() => confirmation = None,
      KeyCode::Esc => return Ok(()),
      KeyCode::Enter => {
        if let Some(agent) = confirmation.take().or(agent.filter(|_| !uninstall)) {
          let id = agent.id;
          job = Some(thread::spawn(move || {
            let mut command = Command::new("argvus-ai");
            command
              .args([if uninstall { "uninstall" } else { "launch" }, id])
              .env("ARGVUS_AI_GRAPHICAL", "0")
              .stdin(Stdio::null())
              .stdout(Stdio::null())
              .stderr(Stdio::null());
            if uninstall {
              return command.status().map(|status| status.success());
            }

            command.env_remove("ARGVUS_APP_WINDOW");
            // SAFETY: setsid is async-signal-safe. The child needs its own
            // session so closing the picker terminal cannot hang it up.
            unsafe {
              command.pre_exec(|| {
                if libc::setsid() == -1 {
                  return Err(io::Error::last_os_error());
                }
                Ok(())
              });
            }
            command.spawn().map(|_| true)
          }));
        } else {
          confirmation = agent;
        }
      }
      _ if confirmation.is_some() => {}
      KeyCode::Up => selection = matches.get(index.saturating_sub(1)).copied(),
      KeyCode::Down => {
        selection = matches
          .get((index + 1).min(matches.len().saturating_sub(1)))
          .copied()
      }
      KeyCode::Backspace => {
        query.pop();
      }
      KeyCode::Char(character)
        if matches!(key.modifiers, KeyModifiers::NONE | KeyModifiers::SHIFT) =>
      {
        query.push(character)
      }
      _ => {}
    }
  }
}
