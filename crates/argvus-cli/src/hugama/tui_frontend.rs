//! Keyboard operation and themed terminal rendering.

use std::io;
use std::process::ExitCode;
use std::time::Duration;

use super::{Chat, tr};
use crate::exec::{Failure, Outcome};

const COMMANDS: &[(&str, &str)] = &[
  ("/build", ""),
  ("/cd", "[directory]"),
  ("/default", "model"),
  ("/delete", "confirm"),
  ("/devices", ""),
  ("/edit", "message"),
  ("/export", "path"),
  ("/forget", "path"),
  ("/gguf", ""),
  ("/help", ""),
  ("/import", "path"),
  ("/inspect", "path"),
  ("/models", ""),
  ("/new", ""),
  ("/plan", ""),
  ("/read", "path"),
  ("/rename", "title"),
  ("/resume", ""),
  ("/retry", ""),
  ("/sessions", ""),
  ("/set", "parameters"),
  ("/storage", "directory"),
  ("/system", "message"),
  ("/workspace", "directory"),
];

fn draw_help(
  frame: &mut ratatui::Frame,
  area: ratatui::layout::Rect,
  theme: &argvus_theme::Theme,
  scroll: &mut u16,
) {
  use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::Line,
    widgets::Paragraph,
  };
  let description = |key: &str| {
    tr("tui_keys")
      .lines()
      .filter_map(|line| line.split_once("  "))
      .find(|(k, _)| *k == key)
      .map_or("", |(_, v)| v)
  };
  let compose = [
    ("/", "/help"),
    ("@", tr("read")),
    ("!", tr("help_shell")),
    ("Enter", description("Enter")),
    (
      "Shift+Enter",
      description("Shift+Enter / Alt+Enter / Ctrl+J"),
    ),
    ("↑ ↓", description("↑ ↓")),
    ("Home / End", "⇤ / ⇥"),
  ];
  let session = [
    ("←", tr("history")),
    ("Alt+M", tr("models")),
    ("Shift+Tab", "Plan / Build"),
    ("F2", description("F2")),
    ("Ctrl+D × 2", tr("session_delete")),
    ("Ctrl+C × 2", description("Ctrl+C × 2")),
  ];
  let transcript = [
    ("Ctrl+T", tr("help_transcript")),
    ("F3", tr("help_find")),
    ("PgUp / PgDn", "↑ / ↓"),
    ("Ctrl+O", description("Ctrl+O")),
    ("Esc", tr("cancel")),
  ];
  let groups = [
    (tr("help_compose"), compose.as_slice()),
    (tr("help_session"), session.as_slice()),
    (tr("help_transcript"), transcript.as_slice()),
  ];
  let columns = usize::from((area.width / 32).clamp(1, 3));
  let mut rows = vec![(0usize, 0usize, tr("help_title"), "", true)];
  let mut height = 2usize;
  for group_row in groups.chunks(columns) {
    for (column, (heading, entries)) in group_row.iter().enumerate() {
      rows.push((height, column, *heading, "", true));
      for (i, (key, label)) in entries.iter().enumerate() {
        rows.push((height + i + 1, column, *key, *label, false));
      }
    }
    height += 2
      + group_row
        .iter()
        .map(|(_, entries)| entries.len())
        .max()
        .unwrap_or(0);
  }
  let visible = area.height.min(height as u16);
  *scroll = (*scroll).min(height as u16 - visible);
  let top = area.bottom() - visible;
  let width = area.width / columns as u16;
  for (row, column, key, label, heading) in rows {
    let Some(offset) = (row as u16).checked_sub(*scroll).filter(|n| *n < visible) else {
      continue;
    };
    let x = area.x + column as u16 * width;
    let y = top + offset;
    let key_width = if heading { width } else { width.min(13) };
    let style = if heading {
      Style::default()
        .fg(theme.foreground)
        .add_modifier(Modifier::BOLD)
    } else {
      Style::default().fg(theme.accent)
    };
    frame.render_widget(Line::styled(key, style), Rect::new(x, y, key_width, 1));
    if !heading {
      frame.render_widget(
        Paragraph::new(label).style(Style::default().fg(theme.foreground)),
        Rect::new(x + key_width, y, width - key_width, 1),
      );
    }
  }
}

fn command_description(name: &str) -> &str {
  match name {
    "/sessions" | "/resume" => tr("history"),
    "/new" => tr("new"),
    "/cd" | "/workspace" => tr("cwd"),
    "/delete" => tr("session_delete"),
    "/models" => tr("models"),
    "/devices" => tr("probe"),
    "/gguf" => tr("gguf"),
    "/default" => tr("default_model"),
    "/import" => tr("import"),
    "/inspect" => tr("diagnostics"),
    "/storage" => tr("model_storage"),
    "/set" => tr("settings"),
    "/system" => tr("system"),
    "/plan" => "Plan",
    "/build" => "Build",
    "/help" => "F2",
    "/edit" => tr("edit"),
    "/export" => tr("export"),
    "/forget" => tr("forget"),
    "/read" => tr("read"),
    "/rename" => tr("rename"),
    "/retry" => tr("retry"),
    _ => "",
  }
}

pub(super) fn command_help() -> String {
  COMMANDS
    .iter()
    .map(|(name, args)| format!("{name} {args}"))
    .collect::<Vec<_>>()
    .join("\n")
}

fn code_tokens(mut line: &str) -> impl Iterator<Item = &str> {
  std::iter::from_fn(move || {
    let first = line.chars().next()?;
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let end = line.find(|c| word(c) != word(first)).unwrap_or(line.len());
    let (token, rest) = line.split_at(end);
    line = rest;
    Some(token)
  })
}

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
      style = style.bg(theme.surface).fg(theme.link);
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
        if format.code {
          for token in code_tokens(part) {
            let color = match token {
              "fn" | "let" | "mut" | "pub" | "struct" | "impl" | "if" | "else" | "return"
              | "class" | "def" | "import" | "from" | "const" | "function" | "for" | "while"
              | "match" | "use" | "async" | "await" => theme.accent,
              "true" | "false" | "None" | "null" => theme.warning,
              value if value.parse::<f64>().is_ok() => theme.success,
              _ => theme.link,
            };
            line
              .spans
              .push(Span::styled(token.to_owned(), style.fg(color)));
          }
        } else {
          line.spans.push(Span::styled(part.to_owned(), style));
        }
      }
    }
  });
  ratatui::text::Text::from(output)
}

fn conversation_text(
  messages: &[super::Message],
  pending: &str,
  response: &str,
  expanded: bool,
  elapsed: Option<Duration>,
  theme: &argvus_theme::Theme,
) -> ratatui::text::Text<'static> {
  use ratatui::text::Line;
  let base = ratatui::style::Style::default()
    .fg(theme.foreground)
    .bg(theme.background);
  let mut text = ratatui::text::Text::default();
  let assistant = |body: &str| {
    let mut rendered = render_tui_transcript(body, theme);
    if let Some(line) = rendered.lines.first_mut() {
      line
        .spans
        .insert(0, ratatui::text::Span::styled("• ", base.fg(theme.muted)));
    }
    rendered.lines
  };
  let mut messages = messages.iter().peekable();
  while let Some(message) = messages.next() {
    if message.role == super::Role::User
      && let Some(command) = message.content.strip_prefix('!')
      && let Some(result) = messages.peek().filter(|m| m.role == super::Role::Assistant)
      && let Some(output) = result
        .content
        .strip_prefix("```text\n")
        .and_then(|s| s.strip_suffix("\n```"))
    {
      let title = if expanded {
        command
      } else {
        command.lines().next().unwrap_or(command)
      };
      for (i, line) in title.lines().enumerate() {
        text.lines.push(Line::styled(
          format!("{} {line}", if i == 0 { "• Ran" } else { "  " }),
          base.fg(theme.accent),
        ));
      }
      let count = output.lines().count();
      for line in output.lines().take(if expanded { usize::MAX } else { 2 }) {
        text
          .lines
          .push(Line::styled(format!("  {line}"), base.fg(theme.muted)));
      }
      if !expanded && (count > 2 || command.contains('\n')) {
        text.lines.push(Line::styled(
          format!("  +{} · Ctrl+T", count.saturating_sub(2)),
          base.fg(theme.muted),
        ));
      }
      messages.next();
      text.lines.push(Line::default());
      continue;
    }
    match message.role {
      super::Role::User => {
        for (i, line) in message.content.split('\n').enumerate() {
          text.lines.push(Line::styled(
            format!("{} {line}", if i == 0 { "›" } else { " " }),
            base.bg(theme.surface),
          ));
        }
      }
      super::Role::Assistant => text.lines.extend(assistant(&message.content)),
      super::Role::System => {
        text
          .lines
          .push(Line::styled(tr("system"), base.fg(theme.muted)));
        text
          .lines
          .extend(render_tui_transcript(&message.content, theme).lines);
      }
    }
    text.lines.push(Line::default());
  }
  text
    .lines
    .extend(render_tui_transcript(pending, theme).lines);
  if !response.is_empty() {
    text.lines.extend(assistant(response));
  }
  if let Some(elapsed) = elapsed {
    let color = if elapsed.as_millis() % 1000 < 500 {
      theme.foreground
    } else {
      theme.muted
    };
    text.lines.push(Line::styled(
      format!("• Working ({}s · Esc)", elapsed.as_secs()),
      base.fg(color),
    ));
  }
  text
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
  let mut resume_pending = None;
  let mut threads = None::<Vec<(i64, String)>>;
  let mut delete_pending = None;
  let mut thread_index = 0usize;
  let mut info = None::<bool>; // true for commands and warnings, false for shortcut help
  let mut transcript_end = 0u16;
  let mut transcript_page = 1u16;
  let mut transcript_open = false;
  let mut search = None::<String>;
  let mut match_index = 0usize;
  let mut info_scroll = 0u16;
  let mut exit_armed = None::<std::time::Instant>;
  let mut recalled = None::<(usize, String)>;
  let mut cursor = 0usize;
  let mut model = chat
    .conversation
    .model
    .clone()
    .or_else(|| chat.default_model.clone())
    .unwrap_or_default();
  let mut input = String::new();
  let mut suggestion = 0usize;
  let mut dismissed = None::<String>;
  let mut scroll = u16::MAX;
  let mut theme = argvus_theme::LiveTheme::default();
  let mut choosing_model = None::<usize>;
  let mut skill_catalog = std::collections::BTreeMap::new();
  let mut catalog_root = None;
  let mut filter = String::new();
  loop {
    chat.poll();
    if exit_armed.is_some_and(|time| time.elapsed() > Duration::from_secs(2)) {
      exit_armed = None;
      if chat.status == tr("confirm_exit") {
        chat.status.clear();
      }
    }
    theme.refresh();
    let query = filter.to_lowercase();
    let choices: Vec<_> = chat
      .available_models
      .iter()
      .filter(|name| name.to_lowercase().contains(&query))
      .collect();
    let prefix = &input[..cursor];
    let start = prefix
      .rfind(char::is_whitespace)
      .map_or(0, |i| i + prefix[i..].chars().next().unwrap().len_utf8());
    let token = &prefix[start..];
    let mut skills = Vec::new();
    if token.starts_with('$') && dismissed.as_ref() != Some(&input) {
      if catalog_root.as_ref() != Some(&chat.cwd) {
        skill_catalog.clear();
        if chat.cwd.join("AGENTS.md").is_file()
          && let Ok(entries) = std::fs::read_dir(chat.cwd.join(".agents/skills"))
        {
          for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Ok(body) = super::skill_file(&chat.cwd, &name) {
              let desc = body
                .lines()
                .skip(1)
                .take_while(|line| line.trim() != "---")
                .find_map(|line| line.strip_prefix("description:"))
                .unwrap_or("")
                .trim()
                .trim_matches('"');
              skill_catalog.insert(format!("${name}"), desc.to_owned());
            }
          }
        }
        catalog_root = Some(chat.cwd.clone());
      }
      skills.extend(
        skill_catalog
          .keys()
          .filter(|name| name.starts_with(token))
          .cloned(),
      );
    } else {
      catalog_root = None;
    }
    if let Some(path) = token.strip_prefix('@')
      && dismissed.as_ref() != Some(&input)
    {
      let (directory, prefix) = path.rsplit_once('/').unwrap_or(("", path));
      let relative = std::path::Path::new(directory);
      if relative
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)))
        && let Ok(target) = chat.cwd.join(relative).canonicalize()
        && let Ok(root) = chat.cwd.canonicalize()
        && target.starts_with(root)
        && let Ok(entries) = std::fs::read_dir(target)
      {
        for entry in entries.flatten() {
          let name = entry.file_name().to_string_lossy().into_owned();
          if name.starts_with(prefix)
            && !name.contains(char::is_whitespace)
            && !name.starts_with('.')
          {
            let directory = if directory.is_empty() {
              String::new()
            } else {
              format!("{directory}/")
            };
            let suffix = if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
              "/"
            } else {
              ""
            };
            skills.push(format!("@{directory}{name}{suffix}"));
          }
        }
        skills.sort();
      }
    }
    let suggestions: Vec<_> = COMMANDS
      .iter()
      .copied()
      .filter(|(name, _)| {
        input.starts_with('/') && name.starts_with(&input) && dismissed.as_ref() != Some(&input)
      })
      .chain(skills.iter().map(|name| (name.as_str(), "")))
      .collect();
    suggestion = suggestion.min(suggestions.len().saturating_sub(1));
    terminal.draw(|frame| {
      let base = Style::default().fg(theme.foreground).bg(theme.background);
      frame.render_widget(Block::default().style(base), frame.area());
      let width = frame.area().width.saturating_sub(2).max(1);
      let (lines, (row, column)) = draft_lines(&input, cursor, usize::from(width));
      let areas = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(lines.len().min(6) as u16 + 2),
        Constraint::Length(3),
      ])
      .split(frame.area());
      argvus_tui::chrome::draw_live_header(frame, areas[0], &theme, "Hugama", None);
      let text = conversation_text(
        &chat.conversation.messages,
        &chat.pending_transcript(),
        &chat.response,
        transcript_open,
        chat.generation.as_ref().map(|job| job.started.elapsed()),
        &theme,
      );
      let mut search_scroll = None;
      let mut transcript_row = 0usize;
      let mut hits = Vec::new();
      if let Some(query) = &search
        && !query.is_empty()
      {
        let query = query.to_lowercase();
        for line in &text.lines {
          if line.to_string().to_lowercase().contains(&query) {
            hits.push(transcript_row);
          }
          transcript_row += line
            .width()
            .max(1)
            .div_ceil(usize::from(areas[1].width.max(1)));
        }
        search_scroll = hits.get(match_index % hits.len().max(1)).copied();
      }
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
      transcript_end = last_scroll;
      transcript_page = areas[1].height.max(1);
      if info == Some(false) {
        draw_help(frame, areas[1], &theme, &mut info_scroll);
      } else {
        let position = search_scroll.map_or(scroll, |row| row.min(usize::from(u16::MAX)) as u16);
        frame.render_widget(transcript.scroll((position.min(last_scroll), 0)), areas[1]);
      }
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
              .map(|line| {
                if line.starts_with('/') {
                  let end = line.find(char::is_whitespace).unwrap_or(line.len());
                  Line::from(vec![
                    Span::styled(line[..end].to_owned(), composer.fg(theme.accent)),
                    Span::raw(line[end..].to_owned()),
                  ])
                } else {
                  Line::raw(line)
                }
              })
              .collect::<Vec<_>>(),
          )
          .style(composer),
          draft,
        );
      }
      if !suggestions.is_empty() && choosing_model.is_none() && threads.is_none() && info.is_none()
      {
        use ratatui::{
          layout::Rect,
          widgets::{Clear, List, ListState},
        };
        let height = areas[1].height.min(10).min(suggestions.len() as u16);
        let area = Rect::new(
          areas[1].x,
          areas[2].y.saturating_sub(height),
          areas[1].width,
          height,
        );
        frame.render_widget(Clear, area);
        let list = List::new(suggestions.iter().map(|(name, usage)| {
          if let Some(desc) = skill_catalog.get(*name).filter(|_| name.starts_with('$')) {
            format!("{:<28} [Skill] {desc}", &name[1..])
          } else {
            format!("{name:<14} {} {usage}", command_description(name))
          }
        }))
        .style(base.bg(theme.surface))
        .highlight_style(
          base
            .bg(theme.selected_background)
            .fg(theme.selected_foreground),
        );
        frame.render_stateful_widget(
          list,
          area,
          &mut ListState::default().with_selected(Some(suggestion)),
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
      let path = chat.cwd.to_string_lossy();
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
        (model_label, ratatui::style::Color::Rgb(0xed, 0xd9, 0xb0)),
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
      let mode = Line::from(vec![
        Span::styled(
          "Plan mode",
          base.fg(ratatui::style::Color::Rgb(0xcb, 0x1e, 0xd1)),
        ),
        Span::styled(" (Shift+Tab) · ", base.fg(theme.muted)),
      ]);
      let mode_width = if chat.build_mode {
        0
      } else {
        mode.width() as u16
      };
      let [navigation, mode_area, alerts] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(mode_width.min(hints.width.saturating_sub(warning.len() as u16))),
        Constraint::Length(Line::raw(warning.as_str()).width() as u16),
      ])
      .areas(hints);
      frame.render_widget(
        Paragraph::new(Line::from(
          tr("navigation_hint")
            .chars()
            .map(|character| {
              let style = if matches!(character, '←' | '?') {
                base
                  .fg(theme.muted)
                  .add_modifier(ratatui::style::Modifier::BOLD)
              } else {
                base.fg(theme.muted)
              };
              Span::styled(character.to_string(), style)
            })
            .collect::<Vec<_>>(),
        )),
        navigation,
      );
      if !chat.build_mode {
        frame.render_widget(mode, mode_area);
      }
      frame.render_widget(
        Paragraph::new(warning).style(base.fg(if chat.warnings.is_empty() {
          theme.muted
        } else {
          theme.warning
        })),
        alerts,
      );
      frame.render_widget(
        Paragraph::new(if let Some(query) = &search {
          format!("F3 / {query} · Enter ↵ · Esc")
        } else if transcript_open {
          "Ctrl+T · PgUp / PgDn · F3".into()
        } else {
          chat.status.clone()
        })
        .style(base.fg(theme.muted)),
        status,
      );
      if info == Some(true) || threads.is_some() {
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
              .title_top(if delete_pending.is_some() {
                format!(
                  " {} «{}»? Ctrl+D ",
                  tr("session_delete"),
                  rows.get(thread_index).map_or("", |(_, title)| title)
                )
              } else {
                format!(" Ctrl+D · {} ", tr("session_delete"))
              })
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
              command_help(),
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
          widgets::{Clear, Padding, Row, Table, TableState},
        };
        let screen = frame.area();
        let height = (choices.len().clamp(1, 12) as u16 + 4).min(screen.height);
        let area = Rect::new(screen.x, screen.bottom() - height, screen.width, height);
        frame.render_widget(Clear, area);
        let block = Block::default()
          .style(base.bg(theme.surface))
          .padding(Padding::new(1, 1, 1, 1))
          .title(format!(
            " {} · {}",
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
          let rows = choices.iter().enumerate().map(|(i, id)| {
            let local = id.starts_with('/');
            let name = if local {
              std::path::Path::new(id)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(id)
            } else {
              id
            };
            let marker = if *id == &model { " ●" } else { "" };
            let summary = chat
              .model_descriptions
              .get(*id)
              .map(String::as_str)
              .unwrap_or(if local { "GGUF" } else { "Ollama" });
            Row::new([format!("{}. {name}{marker}", i + 1), summary.to_owned()])
          });
          let table = Table::new(rows, [Constraint::Percentage(48), Constraint::Fill(1)])
            .block(block)
            .highlight_symbol("› ")
            .row_highlight_style(
              base
                .fg(theme.selected_foreground)
                .bg(theme.selected_background),
            );
          frame.render_stateful_widget(
            table,
            area,
            &mut TableState::default().with_selected(Some(index)),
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
        recalled = None;
        exit_armed = None;
        input.insert_str(cursor, &text);
        cursor += text.len();
        continue;
      }
      _ => continue,
    };
    if key.kind == KeyEventKind::Release {
      continue;
    }
    if !(key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL) {
      exit_armed = None;
      if chat.status == tr("confirm_exit") {
        chat.status.clear();
      }
    }
    if !matches!(key.code, KeyCode::Up | KeyCode::Down) {
      recalled = None;
    }
    if info.is_some() {
      match key.code {
        KeyCode::Esc | KeyCode::F(2) | KeyCode::Char('?') => info = None,
        KeyCode::PageDown => info_scroll = info_scroll.saturating_add(10),
        KeyCode::PageUp => info_scroll = info_scroll.saturating_sub(10),
        KeyCode::Down => info_scroll = info_scroll.saturating_add(1),
        KeyCode::Up => info_scroll = info_scroll.saturating_sub(1),
        _ => {}
      }
      continue;
    }
    if let Some(rows) = &threads {
      if key.code != KeyCode::Enter && resume_pending.take().is_some() {
        chat.status.clear();
      }
      if key.code == KeyCode::Char('d') && key.modifiers == KeyModifiers::CONTROL {
        if key.kind != KeyEventKind::Press {
          continue;
        }
        if let Some((id, _)) = rows.get(thread_index) {
          if let Some((target, revision)) = delete_pending.take() {
            if target == *id {
              match chat.history.delete(target, revision) {
                Ok(true) => {
                  if chat.id == Some(target) {
                    chat.clear();
                  }
                  threads = Some(chat.history.titles().map_err(io::Error::other)?);
                  thread_index =
                    thread_index.min(threads.as_ref().map_or(0, |r| r.len().saturating_sub(1)));
                }
                Ok(false) => chat.warn(tr("changed").into()),
                Err(error) => chat.warn(error.to_string()),
              }
            }
          } else if let Some((revision, _)) = chat.history.load(*id).map_err(io::Error::other)? {
            delete_pending = Some((*id, revision));
          }
        }
        continue;
      }
      delete_pending = None;
      match key.code {
        KeyCode::Esc => threads = None,
        KeyCode::Up => thread_index = thread_index.saturating_sub(1),
        KeyCode::Down => thread_index = (thread_index + 1).min(rows.len().saturating_sub(1)),
        KeyCode::Enter => {
          if let Some((id, _)) = rows.get(thread_index) {
            match chat.history.load(*id) {
              Ok(Some((revision, conversation))) => {
                if (conversation.directory.as_ref() != Some(&chat.cwd) || !chat.cwd.is_dir())
                  && resume_pending != Some((*id, revision))
                {
                  let saved = conversation.directory.as_deref();
                  let destination = saved.filter(|path| path.is_dir()).unwrap_or(&chat.cwd);
                  let origin = match saved {
                    Some(path) if !path.is_dir() => {
                      format!("{} ({})", path.display(), tr("invalid_workspace"))
                    }
                    Some(_) => chat.cwd.display().to_string(),
                    None => "?".into(),
                  };
                  chat.status = format!(
                    "{}: {origin} → {} · Enter / Esc",
                    tr("cwd"),
                    destination.display()
                  );
                  resume_pending = Some((*id, revision));
                  continue;
                }
                resume_pending = None;
                chat.status.clear();
                if let Some(path) = &conversation.directory
                  && path.is_dir()
                {
                  chat.cwd.clone_from(path);
                  chat.workspace = Some(path.clone());
                }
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
    if key.code == KeyCode::Char('t') && key.modifiers == KeyModifiers::CONTROL {
      transcript_open = !transcript_open;
      search = None;
      continue;
    }
    if key.code == KeyCode::F(3) {
      transcript_open = true;
      search = Some(String::new());
      match_index = 0;
      continue;
    }
    if let Some(query) = &mut search {
      match key.code {
        KeyCode::Esc => search = None,
        KeyCode::Enter => match_index = match_index.wrapping_add(1),
        KeyCode::Backspace => {
          query.pop();
          match_index = 0;
        }
        KeyCode::Char(c)
          if !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
        {
          query.push(c);
          match_index = 0;
        }
        _ => {}
      }
      continue;
    }
    if transcript_open
      && !matches!(key.code, KeyCode::PageUp | KeyCode::PageDown)
      && !(key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL)
    {
      if key.code == KeyCode::Esc {
        transcript_open = false;
      }
      continue;
    }
    if key.code == KeyCode::Char('m')
      && key.modifiers == KeyModifiers::ALT
      && chat.generation.is_none()
    {
      filter.clear();
      chat.available_models.clear();
      match chat.submit(&model, "/models") {
        Ok(()) => choosing_model = Some(0),
        Err(error) => chat.warn(error.message().into()),
      }
      continue;
    }
    if let Some(&(name, usage)) = suggestions.get(suggestion) {
      match key.code {
        KeyCode::Up => {
          suggestion = suggestion.saturating_sub(1);
          continue;
        }
        KeyCode::Down => {
          suggestion = (suggestion + 1).min(suggestions.len() - 1);
          continue;
        }
        KeyCode::Esc => {
          dismissed = Some(input.clone());
          continue;
        }
        KeyCode::Tab | KeyCode::Enter if key.modifiers.is_empty() => {
          if name.starts_with(['$', '@']) {
            let end = input[cursor..]
              .find(char::is_whitespace)
              .map_or(input.len(), |n| cursor + n);
            let suffix = if name.ends_with('/') { "" } else { " " };
            input.replace_range(start..end, &format!("{name}{suffix}"));
            cursor = start + name.len() + suffix.len();
            continue;
          }
          let complete =
            key.code == KeyCode::Tab || !(usage.is_empty() || name == "/cd" && input == "/cd");
          input = name.to_owned();
          if complete {
            if !usage.is_empty() {
              input.push(' ');
            }
            cursor = input.len();
            continue;
          }
          cursor = input.len();
        }
        _ => {
          dismissed = None;
          suggestion = 0;
        }
      }
    } else if key.code != KeyCode::Esc {
      dismissed = None;
    }
    let resume_command = key.code == KeyCode::Enter
      && key.modifiers.is_empty()
      && matches!(input.trim(), "/resume" | "/sessions");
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
      (KeyCode::Char('c'), KeyModifiers::CONTROL) if key.kind == KeyEventKind::Press => {
        if exit_armed.is_some_and(|time| time.elapsed() <= Duration::from_secs(2)) {
          chat.cancel();
          return Ok(());
        }
        input.clear();
        cursor = 0;
        exit_armed = Some(std::time::Instant::now());
        chat.status = tr("confirm_exit").into();
      }
      (KeyCode::Up | KeyCode::Down, KeyModifiers::NONE) => {
        let entries: Vec<_> = chat
          .conversation
          .messages
          .iter()
          .filter(|message| message.role == super::Role::User)
          .collect();
        let (index, draft) = recalled.get_or_insert_with(|| (entries.len(), input.clone()));
        *index = if key.code == KeyCode::Up {
          index.saturating_sub(1)
        } else {
          (*index + 1).min(entries.len())
        };
        input.clone_from(
          entries
            .get(*index)
            .map_or(&*draft, |message| &message.content),
        );
        cursor = input.len();
      }
      (KeyCode::BackTab, _) if chat.generation.is_none() => chat.build_mode = !chat.build_mode,
      (KeyCode::Esc, _) if chat.generation.is_some() => chat.cancel(),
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
      (KeyCode::PageUp, _) => scroll = scroll.min(transcript_end).saturating_sub(transcript_page),
      (KeyCode::PageDown, _) => scroll = scroll.saturating_add(transcript_page).min(transcript_end),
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
  fn conversation_roles_and_activity_render_in_the_transcript() {
    use crate::hugama::{Message, Role};
    use ratatui::{Terminal, backend::TestBackend, widgets::Paragraph};
    let theme = argvus_theme::Theme::load();
    let messages = [
      Message {
        role: Role::User,
        content: "question".into(),
      },
      Message {
        role: Role::Assistant,
        content: "reply".into(),
      },
    ];
    let text = super::conversation_text(
      &messages,
      "",
      "",
      false,
      Some(std::time::Duration::from_secs(2)),
      &theme,
    );
    let mut terminal = Terminal::new(TestBackend::new(60, 10)).unwrap();
    terminal
      .draw(|frame| frame.render_widget(Paragraph::new(text), frame.area()))
      .unwrap();
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(0, 0)].symbol(), "›");
    assert_eq!(buffer[(0, 0)].bg, theme.surface);
    let rows = buffer
      .content
      .chunks(60)
      .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
      .collect::<Vec<_>>();
    assert!(rows.iter().any(|row| row.trim() == "• reply"));
    assert!(rows.iter().any(|row| row.contains("Working (2s")));
  }

  #[test]
  fn multiline_cursor_tracks_wide_cells_and_trailing_newline() {
    let (lines, point) = draft_lines("a界b\nz", 4, 3);
    assert_eq!(lines, ["a界", "b", "z"]);
    assert_eq!(point, (1, 0));
    assert_eq!(draft_lines("a\n", 2, 8).1, (1, 0));
  }
}
