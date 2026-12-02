use crate::{CATEGORIES, catalog, state::History, wayland};
use argvus_i18n::I18n;
use argvus_theme::Theme;
use argvus_tui::picker;
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
  style::Style,
  text::{Line, Span},
  widgets::Paragraph,
};
use std::{
  io::{self, IsTerminal},
  thread,
  time::Duration,
};

pub(crate) fn run(target: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
  if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
    return Err(io::Error::other("TTY required").into());
  }
  let i18n = I18n::new("emoji")?;
  let items = catalog::load(i18n.locale())?;
  let history_read = History::load();
  let writable = history_read.is_ok();
  let mut history = history_read.unwrap_or_default();
  let theme = Theme::load();
  let locale = i18n.locale();
  let hints = argvus_i18n::Lang::for_domain(locale, "clipboard");
  let settings = argvus_i18n::Lang::for_domain(locale, "control-center");
  let mut query = String::new();
  let mut category = crate::ALL_CATEGORY;
  let mut selected = None;
  let mut variant = 0;
  let mut delivery = None::<(String, thread::JoinHandle<Result<(), &'static str>>)>;
  let mut status = if writable { "" } else { "state_error" };
  install_panic_hook();
  let mut terminal = TerminalGuard::new()?;
  loop {
    if delivery.as_ref().is_some_and(|(_, job)| job.is_finished())
      && let Some((sequence, job)) = delivery.take()
    {
      match job.join().unwrap_or(Err("copy_error")) {
        Ok(()) => {
          history.record(sequence);
          if writable && history.save().is_ok() {
            return Ok(());
          }
          status = "state_error";
        }
        Err(error) => status = error,
      }
    }
    let results = catalog::matching(&items, &history, category, &query);
    let index = selected
      .and_then(|id| results.iter().position(|item| *item == id))
      .unwrap_or(0);
    selected = results.get(index).copied();
    let variants = selected
      .map(|id| {
        let item = &items[id];
        std::iter::once(item)
          .chain(items.iter().filter(move |other| {
            other.sequence != item.sequence
              && other.sequence.replace(['🏻', '🏼', '🏽', '🏾', '🏿'], "") == item.sequence
          }))
          .collect::<Vec<_>>()
      })
      .unwrap_or_default();
    let choice = variants.get(variant).or_else(|| variants.first()).copied();
    terminal.terminal_mut().draw(|frame| {
      let Some(view) = picker::layout(
        frame,
        &theme,
        "Emoji",
        3,
        argvus_i18n::tr(settings, "control_center.terminal_window_is_too_small"),
      ) else {
        return;
      };
      let category_tabs = if view.controls.width >= 95 {
        (0..CATEGORIES.len()).collect::<Vec<_>>()
      } else if view.controls.width >= 48 {
        vec![
          (category + CATEGORIES.len() - 1) % CATEGORIES.len(),
          category,
          (category + 1) % CATEGORIES.len(),
        ]
      } else {
        vec![category]
      };
      let tabs = Line::from(
        category_tabs
          .into_iter()
          .map(|tab| {
            let style = if tab == category {
              picker::selected(&theme)
            } else {
              Style::new().fg(theme.tab_inactive)
            };
            Span::styled(format!(" {} ", i18n.tr(CATEGORIES[tab])), style)
          })
          .collect::<Vec<_>>(),
      );
      let search_label = i18n.tr("search");
      frame.render_widget(
        Paragraph::new(vec![
          Line::default(),
          picker::search(&theme, &search_label, &query),
          tabs,
        ]),
        view.controls,
      );
      let rows = results.iter().map(|id| {
        let item = &items[*id];
        Line::from(format!(" {}  {}", item.sequence, item.name))
      });
      picker::results(frame, view.results, &theme, rows, selected.map(|_| index));
      let mut preview = Vec::new();
      if !status.is_empty() {
        let success = matches!(status, "favorite_added" | "favorite_removed");
        preview.push(Line::styled(
          i18n.tr(status),
          Style::new().fg(if success { theme.success } else { theme.error }),
        ));
      }
      if let Some(item) = choice {
        let mut heading = vec![Span::styled(
          format!("{}  {}", item.sequence, item.name),
          picker::accent(&theme),
        )];
        if variants.len() > 1 {
          heading.push(Span::styled(
            format!(
              "  {}/{}",
              variant.min(variants.len() - 1) + 1,
              variants.len()
            ),
            Style::new().fg(theme.muted),
          ));
        }
        preview.push(Line::from(heading));
        preview.push(Line::styled(
          item.unicode.as_str(),
          Style::new().fg(theme.muted),
        ));
      } else if status.is_empty() {
        preview.push(Line::styled(i18n.tr("empty"), Style::new().fg(theme.muted)));
      }
      picker::preview(frame, view.preview, &theme, preview);
      let copy = i18n.tr("copy");
      let favorites = i18n.tr("favorites");
      let insert = i18n.tr("insert");
      let mut actions = vec![
        ("↑↓/Tab", argvus_i18n::tr(hints, "navigate")),
        (
          "←→",
          argvus_i18n::tr(settings, "control_center.hint.adjust"),
        ),
        ("Ctrl+C", copy.as_str()),
        ("Ctrl+D", favorites.as_str()),
      ];
      actions.push(("Enter", insert.as_str()));
      actions.push(("Esc", argvus_i18n::tr(hints, "close")));
      picker::footer(frame, view.footer, &theme, &actions);
    })?;
    if delivery.is_some() && !event::poll(Duration::from_millis(100))? {
      continue;
    }
    let Event::Key(key) = event::read()? else {
      continue;
    };
    if key.kind == KeyEventKind::Release {
      continue;
    }
    status = "";
    match (key.code, key.modifiers) {
      (KeyCode::Esc, _) => return Ok(()),
      (KeyCode::Up, _) => {
        selected = results.get(index.saturating_sub(1)).copied();
        variant = 0;
      }
      (KeyCode::Down, _) => {
        selected = results
          .get((index + 1).min(results.len().saturating_sub(1)))
          .copied();
        variant = 0;
      }
      (KeyCode::Tab, _) => {
        category = (category + 1) % CATEGORIES.len();
        query.clear();
        variant = 0;
      }
      (KeyCode::BackTab, _) => {
        category = (category + CATEGORIES.len() - 1) % CATEGORIES.len();
        query.clear();
        variant = 0;
      }
      (KeyCode::Left, _) => variant = variant.saturating_sub(1),
      (KeyCode::Right, _) => variant = (variant + 1).min(variants.len().saturating_sub(1)),
      (KeyCode::Char('d'), KeyModifiers::CONTROL) if writable => {
        if let Some(item) = choice {
          let added = !history.favorites.contains(&item.sequence);
          if added {
            history.favorites.push(item.sequence.clone());
          } else {
            history.favorites.retain(|value| value != &item.sequence);
          }
          status = if history.save().is_err() {
            "state_error"
          } else if added {
            "favorite_added"
          } else {
            "favorite_removed"
          };
        }
      }
      (KeyCode::Enter, _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) if delivery.is_none() => {
        if let Some(item) = choice {
          let insert = key.code == KeyCode::Enter;
          let target = target.map(str::to_owned);
          let sequence = item.sequence.clone();
          let sent = sequence.clone();
          delivery = Some((
            sequence,
            thread::spawn(move || {
              if insert {
                wayland::insert_from_terminal(&sent, target.as_deref())
              } else {
                wayland::deliver(&sent, false, None)
              }
            }),
          ));
        }
      }
      (KeyCode::Backspace, _) => {
        query.pop();
        variant = 0;
      }
      (KeyCode::Char(character), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
        query.push(character);
        variant = 0;
      }
      _ => {}
    }
  }
}
