//! Keyboard operation and themed terminal rendering.

use std::io;
use std::process::ExitCode;
use std::time::Duration;

use super::{Chat, tr};
use crate::exec::{Failure, Outcome};

fn render_tui_transcript(text: &str, theme: &argvus_theme::Theme) -> ratatui::text::Text<'static> {
  use ratatui::style::{Modifier, Style};
  use ratatui::text::{Line, Span};

  let mut output = vec![Line::default()];
  argvus_hugama::markdown::render(text, |chunk, format| {
    let mut style = Style::default().fg(theme.foreground);
    if format.bold {
      style = style.add_modifier(Modifier::BOLD);
    }
    if format.emphasis {
      style = style.add_modifier(Modifier::ITALIC);
    }
    if format.code {
      style = style.bg(theme.surface);
    }
    if format.link {
      style = style.fg(theme.link).add_modifier(Modifier::UNDERLINED);
    }
    for (index, part) in chunk.split('\n').enumerate() {
      if index > 0 {
        output.push(Line::default());
      }
      if !part.is_empty()
        && let Some(line) = output.last_mut()
      {
        line.spans.push(Span::styled(part.to_owned(), style));
      }
    }
  });
  ratatui::text::Text::from(output)
}

/// Wrap the draft and map its UTF-8 insertion point to terminal cells.
fn draft_lines(text: &str, cursor: usize, width: usize) -> (Vec<String>, (usize, usize)) {
  let mut lines = vec![String::new()];
  let mut column = 0;
  let mut point = (0, 0);
  for (index, ch) in text.char_indices() {
    let cells = ratatui::text::Span::raw(ch.to_string()).width();
    if ch != '\n' && column + cells > width {
      lines.push(String::new());
      column = 0;
    }
    if index == cursor {
      point = (lines.len() - 1, column);
    }
    if ch == '\n' {
      lines.push(String::new());
      column = 0;
    } else {
      if let Some(line) = lines.last_mut() {
        line.push(ch);
      }
      column += cells;
    }
  }
  if cursor == text.len() {
    if column >= width {
      lines.push(String::new());
      column = 0;
    }
    point = (lines.len() - 1, column);
  }
  (lines, point)
}

pub(super) fn run(workspace: Option<std::path::PathBuf>, origin: std::path::PathBuf) -> Outcome {
  let mut chat = Chat::open(workspace, &origin)?;
  ratatui::run(|terminal| terminal_loop(terminal, &mut chat, &origin)).map_err(Failure::new)?;
  Ok(ExitCode::SUCCESS)
}

fn terminal_loop(
  terminal: &mut ratatui::DefaultTerminal,
  chat: &mut Chat,
  origin: &std::path::Path,
) -> io::Result<()> {
  use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
  use ratatui::layout::{Constraint, Layout};
  use ratatui::style::Style;
  use ratatui::widgets::{Block, Paragraph, Wrap};

  use crossterm::event::{
    DisableBracketedPaste, EnableBracketedPaste, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
  };
  struct InputMode(bool);
  impl Drop for InputMode {
    fn drop(&mut self) {
      if self.0 {
        let _ = crossterm::execute!(io::stdout(), PopKeyboardEnhancementFlags);
      }
      let _ = crossterm::execute!(io::stdout(), DisableBracketedPaste);
    }
  }
  crossterm::execute!(io::stdout(), EnableBracketedPaste)?;
  let mut mode = InputMode(false);
  if crossterm::terminal::supports_keyboard_enhancement().unwrap_or(false) {
    crossterm::execute!(
      io::stdout(),
      PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
    )?;
    mode.0 = true;
  }
  let directory = std::env::var_os("HOME")
    .and_then(|home| origin.strip_prefix(home).ok())
    .map(|relative| std::path::Path::new("~").join(relative))
    .unwrap_or_else(|| origin.to_owned());
  let mut threads = None::<Vec<(i64, String)>>;
  let mut thread_index = 0usize;
  let mut info = None::<bool>; // true for commands and warnings, false for shortcut help
  let mut info_scroll = 0u16;
  let mut cursor = 0usize;
  let mut model = chat
    .conversation
    .model
    .clone()
    .or_else(|| chat.default_model.clone())
    .unwrap_or_default();
  let mut input = String::new();
  let mut scroll = u16::MAX;
  let mut theme = argvus_theme::LiveTheme::default();
  let mut choosing_model = None::<usize>;
  let mut filter = String::new();
  loop {
    chat.poll();
    theme.refresh();
    let query = filter.to_lowercase();
    let choices: Vec<_> = chat
      .available_models
      .iter()
      .filter(|name| name.to_lowercase().contains(&query))
      .collect();
    terminal.draw(|frame| {
      let base = Style::default().fg(theme.foreground).bg(theme.background);
      frame.render_widget(Block::default().style(base), frame.area());
      let areas = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length((input.split('\n').count().min(6) as u16 + 2).clamp(3, 8)),
        Constraint::Length(3),
      ])
      .split(frame.area());
      argvus_tui::chrome::draw_live_header(
        frame,
        areas[0],
        &theme,
        "Hugama",
        Some(if chat.build_mode { "Build" } else { "Plan" }),
      );
      let text = chat.transcript();
      let text = render_tui_transcript(&text, &theme);
      let last_scroll = text
        .lines
        .iter()
        .map(|line| line.width())
        .collect::<Vec<_>>();
      let transcript = Paragraph::new(text).wrap(Wrap { trim: false });
      let width = usize::from(areas[1].width.max(1));
      let last_scroll = last_scroll
        .into_iter()
        .map(|line_width| line_width.max(1).div_ceil(width))
        .sum::<usize>()
        .saturating_sub(usize::from(areas[1].height))
        .min(usize::from(u16::MAX)) as u16;
      frame.render_widget(transcript.scroll((scroll.min(last_scroll), 0)), areas[1]);
      let model_label = if model.is_empty() {
        tr("no_model_selected")
      } else if model.starts_with('/') {
        std::path::Path::new(&model)
          .file_name()
          .and_then(|name| name.to_str())
          .unwrap_or(&model)
      } else {
        &model
      };
      let composer = base.bg(theme.surface);
      frame.render_widget(Block::default().style(composer), areas[2]);
      let [_, body, _] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
      ])
      .areas(areas[2]);
      let [marker, draft] =
        Layout::horizontal([Constraint::Length(2), Constraint::Min(1)]).areas(body);
      frame.render_widget(Paragraph::new("›").style(composer.fg(theme.accent)), marker);
      let (lines, (row, column)) = draft_lines(&input, cursor, usize::from(draft.width.max(1)));
      let offset = row.saturating_sub(usize::from(draft.height.saturating_sub(1)));
      if input.is_empty() {
        frame.render_widget(
          Paragraph::new(tr("composer_hint")).style(composer.fg(theme.muted)),
          draft,
        );
      } else {
        frame.render_widget(
          Paragraph::new(
            lines
              .into_iter()
              .skip(offset)
              .map(ratatui::text::Line::raw)
              .collect::<Vec<_>>(),
          )
          .style(composer),
          draft,
        );
      }
      if choosing_model.is_none() && threads.is_none() && info.is_none() && !draft.is_empty() {
        frame.set_cursor_position((
          draft.x + (column as u16).min(draft.width - 1),
          draft.y + (row - offset) as u16,
        ));
      }
      let title = if chat.conversation.title.is_empty() {
        tr("new")
      } else {
        &chat.conversation.title
      };
      use ratatui::text::{Line, Span};
      let [meta, hints, status] = Layout::vertical([Constraint::Length(1); 3]).areas(areas[3]);
      let path = directory.to_string_lossy();
      let mut metadata = Vec::new();
      let available = usize::from(meta.width.saturating_sub(6));
      let natural = [model_label, path.as_ref(), title].map(|v| Line::raw(v).width());
      let budget = if natural.iter().sum::<usize>() <= available {
        available
      } else {
        let mut widths = natural;
        widths.sort();
        let first = widths[0].min(available / 3);
        let second = widths[1].min((available - first) / 2);
        available - first - second
      };
      for (index, (value, color)) in [
        (model_label, theme.foreground),
        (path.as_ref(), theme.success),
        (title, theme.accent),
      ]
      .into_iter()
      .enumerate()
      {
        if index > 0 {
          metadata.push(Span::styled(" · ", base.fg(theme.muted)));
        }
        let value = if Line::raw(value).width() > budget {
          let mut clipped = String::new();
          for ch in value.chars() {
            if Line::raw(clipped.as_str()).width() + Span::raw(ch.to_string()).width() >= budget {
              break;
            }
            clipped.push(ch);
          }
          clipped.push('…');
          clipped
        } else {
          value.to_owned()
        };
        metadata.push(Span::styled(value, base.fg(color)));
      }
      frame.render_widget(Line::from(metadata), meta);
      let warning = format!("⚠ {} · F2", chat.warnings.len());
      let [navigation, alerts] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(Line::raw(warning.as_str()).width() as u16),
      ])
      .areas(hints);
      frame.render_widget(
        Paragraph::new(tr("navigation_hint")).style(base.fg(theme.muted)),
        navigation,
      );
      frame.render_widget(
        Paragraph::new(warning).style(base.fg(if chat.warnings.is_empty() {
          theme.muted
        } else {
          theme.warning
        })),
        alerts,
      );
      frame.render_widget(
        Paragraph::new(chat.status.as_str()).style(base.fg(theme.muted)),
        status,
      );
      if info.is_some() || threads.is_some() {
        use ratatui::{
          layout::Rect,
          widgets::{Clear, List, ListState},
        };
        let screen = frame.area();
        let w = screen.width.saturating_sub(2).min(85);
        let h = screen.height.saturating_sub(2).min(20);
        let rect = Rect::new(
          screen.x + (screen.width - w) / 2,
          screen.y + (screen.height - h) / 2,
          w,
          h,
        );
        frame.render_widget(Clear, rect);
        let block = Block::bordered()
          .style(base.bg(theme.surface))
          .border_style(Style::default().fg(theme.accent));
        if let Some(rows) = &threads {
          let list = List::new(rows.iter().map(|(id, title)| {
            format!("{} {}", if Some(*id) == chat.id { "●" } else { " " }, title)
          }))
          .block(
            block
              .title(tr("history"))
              .title_bottom(tr("model_picker_keys")),
          )
          .highlight_style(
            Style::default()
              .fg(theme.selected_foreground)
              .bg(theme.selected_background),
          );
          frame.render_stateful_widget(
            list,
            rect,
            &mut ListState::default().with_selected(Some(thread_index)),
          );
        } else {
          let content = if info == Some(true) {
            format!(
              "{}\n\n{}\n{} · {}\n\n⚠ {}\n{}",
              tr("actions"),
              origin.display(),
              model_label,
              title,
              chat.warnings.len(),
              chat.warnings.join("\n")
            )
          } else {
            tr("tui_keys").to_owned()
          };
          frame.render_widget(
            Paragraph::new(content)
              .wrap(Wrap { trim: false })
              .scroll((info_scroll, 0))
              .block(block.title(if info == Some(true) { "F2" } else { "?" })),
            rect,
          );
        }
      }
      if let Some(index) = choosing_model {
        use ratatui::{
          layout::Rect,
          widgets::{Clear, List, ListItem, ListState},
        };
        let screen = frame.area();
        let width = screen.width.saturating_sub(2).min(76);
        let height = screen.height.saturating_sub(2).min(16);
        let area = Rect::new(
          screen.x + (screen.width - width) / 2,
          screen.y + (screen.height - height) / 2,
          width,
          height,
        );
        frame.render_widget(Clear, area);
        let block = Block::bordered()
          .style(Style::default().fg(theme.foreground).bg(theme.surface))
          .border_style(Style::default().fg(theme.accent))
          .title(format!(
            "{} · {}",
            tr("models"),
            if filter.is_empty() {
              tr("model_filter")
            } else {
              &filter
            }
          ))
          .title_bottom(tr("model_picker_keys"));
        if choices.is_empty() {
          let key = if chat.generation.is_some() {
            "working"
          } else if !filter.is_empty() {
            "no_matching_models"
          } else {
            "no_local_models"
          };
          frame.render_widget(
            Paragraph::new(tr(key))
              .wrap(Wrap { trim: false })
              .block(block),
            area,
          );
        } else {
          let rows = choices.iter().map(|model| {
            if let Some(name) = std::path::Path::new(model)
              .file_name()
              .filter(|_| model.starts_with('/'))
            {
              ListItem::new(format!("GGUF · {}", name.to_string_lossy()))
            } else {
              ListItem::new(format!("Ollama · {model}"))
            }
          });
          let list = List::new(rows)
            .block(block)
            .highlight_symbol("▶ ")
            .highlight_style(
              Style::default()
                .fg(theme.selected_foreground)
                .bg(theme.selected_background),
            );
          frame.render_stateful_widget(
            list,
            area,
            &mut ListState::default().with_selected(Some(index)),
          );
        }
      }
    })?;
    if !event::poll(Duration::from_millis(50))? {
      continue;
    }
    let key = match event::read()? {
      Event::Key(key) => key,
      Event::Paste(text) if choosing_model.is_none() && info.is_none() && threads.is_none() => {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        input.insert_str(cursor, &text);
        cursor += text.len();
        continue;
      }
      _ => continue,
    };
    if key.kind == KeyEventKind::Release {
      continue;
    }
    if info.is_some() {
      match key.code {
        KeyCode::Esc | KeyCode::F(2) | KeyCode::Char('?') => info = None,
        KeyCode::Down => info_scroll = info_scroll.saturating_add(1),
        KeyCode::Up => info_scroll = info_scroll.saturating_sub(1),
        _ => {}
      }
      continue;
    }
    if let Some(rows) = &threads {
      match key.code {
        KeyCode::Esc => threads = None,
        KeyCode::Up => thread_index = thread_index.saturating_sub(1),
        KeyCode::Down => thread_index = (thread_index + 1).min(rows.len().saturating_sub(1)),
        KeyCode::Enter => {
          if let Some((id, _)) = rows.get(thread_index) {
            match chat.history.load(*id) {
              Ok(Some((revision, conversation))) => {
                if chat.id != Some(*id) {
                  chat.clear();
                }
                chat.id = Some(*id);
                chat.revision = revision;
                model = conversation
                  .model
                  .clone()
                  .or_else(|| chat.default_model.clone())
                  .unwrap_or_default();
                chat.conversation = conversation;
              }
              Ok(None) => chat.warn(tr("changed").into()),
              Err(e) => chat.warn(e.to_string()),
            }
          }
          threads = None;
        }
        _ => {}
      }
      continue;
    }
    if let Some(index) = &mut choosing_model {
      match key.code {
        KeyCode::Up => *index = index.saturating_sub(1),
        KeyCode::Down => *index = (*index + 1).min(choices.len().saturating_sub(1)),
        KeyCode::Enter => {
          if let Some(selected) = choices.get(*index) {
            model.clone_from(*selected);
            choosing_model = None;
          }
        }
        KeyCode::Esc => choosing_model = None,
        KeyCode::Backspace => {
          filter.pop();
          *index = 0;
        }
        KeyCode::Char(character)
          if !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
        {
          filter.push(character);
          *index = 0;
        }
        _ => {}
      }
      continue;
    }
    let resume_command =
      key.code == KeyCode::Enter && key.modifiers.is_empty() && input.trim() == "/resume";
    if chat.generation.is_none()
      && (resume_command || (key.code == KeyCode::Left && input.is_empty()))
    {
      match chat.history.titles() {
        Ok(rows) => {
          thread_index = rows
            .iter()
            .position(|(id, _)| Some(*id) == chat.id)
            .unwrap_or(0);
          threads = Some(rows);
          if resume_command {
            input.clear();
            cursor = 0;
          }
        }
        Err(error) => chat.warn(error.to_string()),
      }
      continue;
    }
    match (key.code, key.modifiers) {
      (KeyCode::BackTab, _) if chat.generation.is_none() => chat.build_mode = !chat.build_mode,
      (KeyCode::Esc, _) => {
        if chat.generation.is_some() {
          chat.cancel();
        } else {
          return Ok(());
        }
      }
      (KeyCode::F(2), _) => {
        info = Some(true);
        info_scroll = 0;
      }
      (KeyCode::Char('?'), _) if input.is_empty() => {
        info = Some(false);
        info_scroll = 0;
      }
      (KeyCode::Char('o'), KeyModifiers::CONTROL) => chat.copy_response(),
      (KeyCode::Left, _) => {
        cursor = input[..cursor]
          .char_indices()
          .next_back()
          .map_or(0, |(i, _)| i)
      }
      (KeyCode::Right, _) => cursor += input[cursor..].chars().next().map_or(0, char::len_utf8),
      (KeyCode::Home, _) | (KeyCode::Char('a'), KeyModifiers::CONTROL) => {
        cursor = input[..cursor].rfind('\n').map_or(0, |i| i + 1)
      }
      (KeyCode::End, _) | (KeyCode::Char('e'), KeyModifiers::CONTROL) => {
        cursor += input[cursor..].find('\n').unwrap_or(input.len() - cursor)
      }
      (KeyCode::Delete, _) if cursor < input.len() => {
        input.remove(cursor);
      }
      (KeyCode::Enter, modifiers)
        if modifiers.intersects(KeyModifiers::SHIFT | KeyModifiers::ALT) =>
      {
        input.insert(cursor, '\n');
        cursor += 1;
      }
      (KeyCode::PageUp, _) => {
        scroll = if scroll == u16::MAX {
          0
        } else {
          scroll.saturating_sub(10)
        }
      }
      (KeyCode::PageDown, _) => scroll = scroll.saturating_add(10),
      (KeyCode::Enter, KeyModifiers::NONE) if chat.generation.is_none() => {
        let open_models = input.trim() == "/models";
        if open_models {
          filter.clear();
          chat.available_models.clear();
        }
        match chat.submit(&model, &input) {
          Ok(()) => {
            input.clear();
            cursor = 0;
            if open_models {
              choosing_model = Some(0);
            }
          }
          Err(error) => chat.warn(error.message().into()),
        }
        scroll = u16::MAX;
      }
      (KeyCode::Backspace, _) => {
        if let Some((prev, _)) = input[..cursor].char_indices().next_back() {
          input.drain(prev..cursor);
          cursor = prev;
        }
      }
      (KeyCode::Char('j'), KeyModifiers::CONTROL) => {
        input.insert(cursor, '\n');
        cursor += 1;
      }
      (KeyCode::Char(c), mods) if !mods.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => {
        input.insert(cursor, c);
        cursor += c.len_utf8();
      }
      _ => {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::draft_lines;

  #[test]
  fn multiline_cursor_tracks_wide_cells_and_trailing_newline() {
    let (lines, point) = draft_lines("a界b\nz", 4, 3);
    assert_eq!(lines, ["a界", "b", "z"]);
    assert_eq!(point, (1, 0));
    assert_eq!(draft_lines("a\n", 2, 8).1, (1, 0));
  }
}
