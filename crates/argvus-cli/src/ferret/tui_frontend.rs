//! Keyboard operation and themed terminal rendering.

use std::io;
use std::process::ExitCode;
use std::time::Duration;

use super::{Chat, Mode, tr};
use crate::exec::{Failure, Outcome};

const COMMANDS: &[(&str, &str)] = &[
  ("/agent", "[name]"),
  ("/agents", ""),
  ("/bench", ""),
  ("/build", ""),
  ("/cd", "[directory]"),
  ("/chat", ""),
  ("/clear", ""),
  ("/compact", ""),
  ("/default", "model"),
  ("/delete", "confirm"),
  ("/devices", ""),
  ("/edit", "message"),
  ("/export", "path"),
  ("/forget", "path"),
  ("/gguf", ""),
  ("/permissions", ""),
  ("/import", "path"),
  ("/inspect", "path"),
  ("/models", ""),
  ("/new", ""),
  ("/plan", ""),
  ("/read", "path"),
  ("/regen", ""),
  ("/rename", "title"),
  ("/resume", ""),
  ("/retry", ""),
  ("/sessions", ""),
  ("/set", "parameters"),
  ("/settings", ""),
  ("/storage", "directory"),
  ("/system", "message"),
  ("/undo", ""),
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
    ("/", tr("commands")),
    ("@", tr("read")),
    ("!", tr("help_shell")),
    ("#", tr("help_agent")),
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
    ("Alt+S", tr("settings")),
    ("Shift+Tab", "Chat / Plan / Build"),
    ("F2", description("F2")),
    ("F6 / F7", tr("proposed_plan")),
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
    "/new" | "/clear" => tr("new"),
    "/chat" => tr("mode_chat"),
    "/cd" | "/workspace" => tr("cwd"),
    "/delete" => tr("session_delete"),
    "/models" => tr("models"),
    "/devices" => tr("probe"),
    "/gguf" => tr("gguf"),
    "/default" => tr("default_model"),
    "/import" => tr("import"),
    "/inspect" => tr("diagnostics"),
    "/storage" => tr("model_storage"),
    "/set" | "/settings" => tr("settings"),
    "/system" => tr("system"),
    "/plan" => tr("mode_plan"),
    "/build" => tr("mode_build"),
    "/permissions" => tr("permissions"),
    "/agent" | "/agents" => tr("agents"),
    "/edit" => tr("edit"),
    "/export" => tr("export"),
    "/forget" => tr("forget"),
    "/read" => tr("read"),
    "/rename" => tr("rename"),
    "/retry" | "/regen" => tr("retry"),
    "/compact" => tr("compact"),
    "/bench" => tr("bench"),
    "/undo" => tr("undo"),
    _ => "",
  }
}

fn syntax_pattern(language: argvus_ferret::markdown::Language) -> &'static regex::Regex {
  use argvus_ferret::markdown::Language::*;
  use std::sync::LazyLock;
  static PATTERNS: LazyLock<[regex::Regex; 5]> = LazyLock::new(|| {
    [
    ("//.*", "fn|let|mut|pub|struct|enum|impl|if|else|return|for|while|match|use|async|await|true|false"),
    ("#.*", "if|then|else|fi|case|esac|for|do|done|while|in|function|export|local"),
    ("#.*", "def|class|return|for|in|if|else|elif|import|from|while|True|False|None|async|await"),
    ("//.*", "const|let|var|class|function|return|if|else|for|while|import|export|async|await|true|false|null"),
    ("[^\\s\\S]", "true|false|null"),
  ].map(|(comment, words)| regex::Regex::new(&format!(
    r#"(?P<comment>{comment})|(?P<string>"(?:\\.|[^"\\])*"?|'(?:\\.|[^'\\])*'?)|(?P<number>\b\d+(?:\.\d+)?\b)|\b(?:{words})\b"#
  )).expect("valid built-in syntax pattern"))
  });
  &PATTERNS[match language {
    Rust => 0,
    Shell => 1,
    Python => 2,
    Javascript => 3,
    Json => 4,
  }]
}

fn render_tui_transcript(text: &str, theme: &argvus_theme::Theme) -> ratatui::text::Text<'static> {
  render_markdown(text, theme, false)
}

fn render_markdown(
  text: &str,
  theme: &argvus_theme::Theme,
  plan: bool,
) -> ratatui::text::Text<'static> {
  use ratatui::style::{Modifier, Style};
  use ratatui::text::{Line, Span};
  let mut output = vec![Line::default()];
  argvus_ferret::markdown::render(text, |chunk, format| {
    let mut style = Style::default().fg(theme.foreground);
    if format.heading != 0 {
      style = style.fg(if plan && format.heading > 1 {
        theme.warning
      } else {
        theme.accent
      });
      if plan && format.heading == 1 {
        style = style.add_modifier(Modifier::UNDERLINED);
      }
    }
    if format.bold || format.heading != 0 {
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
    if format.fence {
      style = style.fg(theme.muted);
    }
    for (index, part) in chunk.split('\n').enumerate() {
      if index > 0 {
        output.push(Line::default());
      }
      if !part.is_empty()
        && let Some(line) = output.last_mut()
      {
        if let Some(language) = format.language {
          let mut end = 0;
          for token in syntax_pattern(language).captures_iter(part) {
            let matched = token.get(0).expect("whole match");
            if matched.start() > end {
              line
                .spans
                .push(Span::styled(part[end..matched.start()].to_owned(), style));
            }
            let color = if token.name("comment").is_some() {
              theme.muted
            } else if token.name("string").is_some() {
              theme.success
            } else if token.name("number").is_some() {
              theme.warning
            } else {
              theme.accent
            };
            line
              .spans
              .push(Span::styled(matched.as_str().to_owned(), style.fg(color)));
            end = matched.end();
          }
          if end < part.len() {
            line.spans.push(Span::styled(part[end..].to_owned(), style));
          }
        } else {
          line.spans.push(Span::styled(part.to_owned(), style));
        }
      }
    }
  });
  ratatui::text::Text::from(output)
}

fn plan_lines(
  body: &str,
  theme: &argvus_theme::Theme,
  width: usize,
) -> Vec<ratatui::text::Line<'static>> {
  use ratatui::{
    style::Style,
    text::{Line, Span},
  };
  use unicode_segmentation::UnicodeSegmentation;
  use unicode_width::UnicodeWidthStr;
  let width = width.max(1);
  let panel = Style::default().fg(theme.foreground).bg(theme.surface);
  let mut output = vec![Line::styled(
    format!("• {}", tr("proposed_plan")),
    Style::default().fg(theme.accent),
  )];
  let margin = 2.min(width.saturating_sub(1));
  for source in render_markdown(body.trim(), theme, true).lines {
    let marker = source
      .spans
      .first()
      .map(|s| s.content.as_ref())
      .unwrap_or("");
    let hanging = if marker == "• "
      || marker
        .strip_suffix(". ")
        .is_some_and(|v| v.parse::<usize>().is_ok())
    {
      marker.width()
    } else {
      0
    };
    let indent = (margin + hanging).min(width.saturating_sub(1));
    let mut used = margin;
    let mut line = Line::from(Span::raw(" ".repeat(margin))).style(panel);
    for span in source.spans {
      for word in span.content.split_word_bounds() {
        if !word.trim().is_empty() && used > indent && word.width() + used > width {
          output.push(line);
          line = Line::from(Span::raw(" ".repeat(indent))).style(panel);
          used = indent;
        }
        let mut part = String::new();
        for glyph in word.graphemes(true) {
          if used + glyph.width() > width && used > indent {
            line
              .spans
              .push(Span::styled(std::mem::take(&mut part), span.style));
            output.push(line);
            line = Line::from(Span::raw(" ".repeat(indent))).style(panel);
            used = indent;
          }
          part.push_str(glyph);
          used += glyph.width();
        }
        line.spans.push(Span::styled(part, span.style));
      }
    }
    output.push(line);
  }
  for line in output.iter_mut().skip(1) {
    line.spans.push(Span::styled(
      " ".repeat(width.saturating_sub(line.width())),
      panel,
    ));
  }
  output
}

/// How the transcript is laid out for one frame.
struct TranscriptView {
  /// The streamed response is a plan.
  planning: bool,
  width: usize,
  /// Tool results and shell output are unfolded.
  expanded: bool,
  /// Time since the running job started.
  elapsed: Option<Duration>,
}

fn conversation_text(
  messages: &[super::Message],
  pending: &str,
  response: &str,
  reasoning: &str,
  view: &TranscriptView,
  theme: &argvus_theme::Theme,
) -> ratatui::text::Text<'static> {
  use ratatui::text::Line;
  let &TranscriptView {
    planning,
    width,
    expanded,
    elapsed,
  } = view;
  let base = ratatui::style::Style::default()
    .fg(theme.foreground)
    .bg(theme.background);
  let mut text = ratatui::text::Text::default();
  let assistant = |body: &str, plan_mode: bool| {
    if plan_mode || body.trim_start().starts_with("• Proposed Plan\n") {
      let plan = body
        .trim_start()
        .strip_prefix("• Proposed Plan\n")
        .unwrap_or(body);
      return plan_lines(plan, theme, width);
    }
    let mut rendered = render_tui_transcript(body, theme);
    if let Some(line) = rendered.lines.first_mut() {
      line
        .spans
        .insert(0, ratatui::text::Span::styled("• ", base.fg(theme.muted)));
    }
    rendered.lines
  };
  let mut calls = std::collections::HashMap::new();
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
    // The request itself is not shown; its result carries the log line.
    calls.extend(
      message
        .tool_calls
        .iter()
        .map(|call| (call.id.as_str(), call)),
    );
    if !message.tool_calls.is_empty() && message.content.trim().is_empty() {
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
      super::Role::Assistant | super::Role::Plan => text.lines.extend(assistant(
        &message.content,
        message.role == super::Role::Plan,
      )),
      super::Role::System => {
        text
          .lines
          .push(Line::styled(tr("system"), base.fg(theme.muted)));
        text
          .lines
          .extend(render_tui_transcript(&message.content, theme).lines);
      }
      // A tool exchange shows as a muted log line that unfolds with Ctrl+T.
      super::Role::Tool => {
        let call = message.tool_call_id.as_deref().and_then(|id| calls.get(id));
        let log = match call {
          Some(call) if !message.display_only => super::tool_log(call, message),
          _ => message.content.clone(),
        };
        for line in log.lines().take(if expanded { usize::MAX } else { 1 }) {
          text
            .lines
            .push(Line::styled(line.to_owned(), base.fg(theme.muted)));
        }
        continue;
      }
    }
    text.lines.push(Line::default());
  }
  text
    .lines
    .extend(render_tui_transcript(pending, theme).lines);
  text.lines.extend(reasoning_lines(
    reasoning,
    response.is_empty(),
    expanded,
    base.fg(theme.muted),
  ));
  if !response.is_empty() {
    text.lines.extend(assistant(response, planning));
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

/// Reasoning lines shown below the transcript while the model thinks.
const REASONING_LINES: usize = 6;

/// The reasoning of the running step, muted. While the model only thinks,
/// its latest lines follow a `Thinking…` heading, as `ollama run` shows
/// them; once the answer streams, one line remains. Ctrl+T shows it whole.
fn reasoning_lines(
  reasoning: &str,
  thinking: bool,
  expanded: bool,
  style: ratatui::style::Style,
) -> Vec<ratatui::text::Line<'static>> {
  use ratatui::text::Line;
  let lines: Vec<&str> = reasoning
    .trim()
    .lines()
    .filter(|line| !line.trim().is_empty())
    .collect();
  if lines.is_empty() {
    return Vec::new();
  }
  if !thinking && !expanded {
    let summary = tr("thought").replace("{lines}", &lines.len().to_string());
    return vec![Line::styled(format!("• {summary}"), style), Line::default()];
  }
  let shown = if expanded {
    lines.len()
  } else {
    REASONING_LINES
  };
  let mut rendered = vec![Line::styled(format!("• {}", tr("thinking")), style)];
  rendered.extend(
    lines[lines.len().saturating_sub(shown)..]
      .iter()
      .map(|line| Line::styled(format!("  {line}"), style)),
  );
  rendered.push(Line::default());
  rendered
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
  ratatui::run(|terminal| terminal_loop(terminal, &mut chat)).map_err(Failure::new)?;
  Ok(ExitCode::SUCCESS)
}

type SessionRow = (i64, String, String, Option<i64>, usize);
fn session_rows(
  chat: &Chat,
  expanded: &std::collections::HashSet<String>,
) -> io::Result<Vec<SessionRow>> {
  let all = chat.history.session_rows().map_err(io::Error::other)?;
  let mut visible = Vec::new();
  for group in all.chunk_by(|a, b| a.2 == b.2) {
    let limit = if expanded.contains(&group[0].2) {
      group.len()
    } else {
      10.min(group.len())
    };
    visible.extend(
      group[..limit]
        .iter()
        .map(|(id, title, dir, time)| (*id, title.clone(), dir.clone(), *time, group.len())),
    );
    if limit < group.len() {
      visible.push((
        0,
        format!("{} (+{})", tr("show_more"), group.len() - limit),
        group[0].2.clone(),
        None,
        group.len(),
      ));
    }
  }
  Ok(visible)
}

fn terminal_loop(terminal: &mut ratatui::DefaultTerminal, chat: &mut Chat) -> io::Result<()> {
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
  let mut threads = None::<Vec<SessionRow>>;
  let mut delete_pending = None;
  let mut expanded_groups = std::collections::HashSet::new();
  let mut thread_help = false;
  let mut detail = None;
  let mut thread_index = 0usize;
  let levels = [
    super::Permission::Ask,
    super::Permission::Auto,
    super::Permission::Full,
    super::Permission::ReadOnly,
  ];
  let mut permission_index = None::<usize>;
  let mut settings_view = None::<super::settings_view::SettingsView>;
  let mut warning_index = 0usize;
  let mut info = None::<bool>; // true for warnings, false for shortcut help
  let mut transcript_end = 0u16;
  let mut transcript_page = 1u16;
  let mut plan_dismissed = false;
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
  // Agents `#` suggests, read again when the working directory changes.
  let mut agent_catalog: Option<(std::path::PathBuf, Vec<String>)> = None;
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
    if start == 0 && token.starts_with('#') && dismissed.as_ref() != Some(&input) {
      if agent_catalog
        .as_ref()
        .is_none_or(|(root, _)| root != &chat.cwd)
      {
        let names = argvus_ferret::agent::profile::available(&chat.cwd)
          .0
          .into_iter()
          .map(|agent| format!("#{}", agent.name))
          .collect();
        agent_catalog = Some((chat.cwd.clone(), names));
      }
      if let Some((_, names)) = &agent_catalog {
        skills.extend(names.iter().filter(|name| name.starts_with(token)).cloned());
      }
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
      if let Some(view) = settings_view.as_mut() {
        view.draw(frame, frame.area(), &theme);
        return;
      }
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
      argvus_tui::chrome::draw_live_header(frame, areas[0], &theme, "Ferret", None);
      let mut text = conversation_text(
        &chat.conversation.messages,
        &chat.pending_transcript(),
        &chat.response,
        &chat.reasoning,
        &TranscriptView {
          planning: chat.conversation.mode == Mode::Plan,
          width: usize::from(areas[1].width),
          expanded: transcript_open,
          elapsed: chat.generation.as_ref().map(|job| job.started.elapsed()),
        },
        &theme,
      );
      if chat.generation.is_none()
        && chat.conversation.mode == Mode::Plan
        && !plan_dismissed
        && chat.conversation.messages.last().is_some_and(|m| {
          m.role == super::Role::Plan
            || (m.role == super::Role::Assistant && m.content.starts_with("• Proposed Plan"))
        })
      {
        text.lines.push(ratatui::text::Line::styled(
          tr("plan_actions"),
          base.fg(theme.accent),
        ));
      }
      // Delegated agents' steps stay folded to the last few unless the
      // transcript is open.
      let shown = if transcript_open { usize::MAX } else { 3 };
      let skipped = chat.activity.len().saturating_sub(shown);
      for step in &chat.activity[skipped..] {
        text.lines.push(ratatui::text::Line::styled(
          format!("  ↳ {step}"),
          base.fg(theme.muted),
        ));
      }
      let mut search_scroll = None;
      if let Some(approval) = &chat.approval {
        let mut prompt = approval.prompt.lines();
        if let Some(question) = prompt.next() {
          text
            .lines
            .push(ratatui::text::Line::raw(question.to_owned()));
        }
        // The rest is the diff of the change being approved.
        for line in prompt {
          let color =
            if line.starts_with("+++") || line.starts_with("---") || line.starts_with("@@") {
              theme.muted
            } else if line.starts_with('+') {
              theme.success
            } else if line.starts_with('-') {
              theme.warning
            } else {
              theme.foreground
            };
          text
            .lines
            .push(ratatui::text::Line::styled(line.to_owned(), base.fg(color)));
        }
        if let Some(reason) = &approval.reason {
          text.lines.push(ratatui::text::Line::styled(
            format!(
              "{}: {reason}▏  {}",
              tr("approval_reason"),
              tr("approval_reason_keys")
            ),
            base.fg(theme.accent),
          ));
        }
      }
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
      if !suggestions.is_empty()
        && choosing_model.is_none()
        && threads.is_none()
        && permission_index.is_none()
        && info.is_none()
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
            Line::raw(format!("{:<28} [Skill] {desc}", &name[1..]))
          } else {
            Line::from(vec![
              Span::styled(format!("{name:<14}"), Style::default().fg(theme.accent)),
              Span::styled(command_description(name), Style::default().fg(theme.muted)),
              Span::raw(format!(" {usage}")),
            ])
          }
        }))
        .style(base.bg(theme.surface))
        .highlight_style(Style::default().bg(theme.selected_background));
        frame.render_stateful_widget(
          list,
          area,
          &mut ListState::default().with_selected(Some(suggestion)),
        );
      }
      if choosing_model.is_none()
        && threads.is_none()
        && permission_index.is_none()
        && info.is_none()
        && !draft.is_empty()
      {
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
      let (mode_label, mode_color) = match chat.conversation.mode {
        Mode::Chat => (tr("mode_chat"), theme.accent),
        Mode::Plan => (
          tr("mode_plan"),
          ratatui::style::Color::Rgb(0xcb, 0x1e, 0xd1),
        ),
        Mode::Build => (tr("mode_build"), theme.warning),
      };
      let mut mode = vec![Span::styled(mode_label, base.fg(mode_color))];
      // The chosen agent answers Plan and Build turns.
      if let Some(agent) = &chat.conversation.agent
        && chat.conversation.mode != Mode::Chat
      {
        mode.push(Span::styled(format!(" · {agent}"), base.fg(mode_color)));
      }
      mode.push(Span::styled(" (Shift+Tab) · ", base.fg(theme.muted)));
      let mode = Line::from(mode);
      let mode_width = mode.width() as u16;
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
      frame.render_widget(mode, mode_area);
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
      if let Some(rows) = &threads {
        use ratatui::widgets::{Borders, Clear, Row, Table, TableState};
        let screen = frame.area();
        frame.render_widget(Clear, screen);
        let keys = format!(
          "?  Esc  ↑/↓  Enter  n · {}    Ctrl+D ×2 · {}",
          tr("new"),
          tr("session_delete")
        );
        let notice = if resume_pending.is_some() {
          chat.status.as_str()
        } else if delete_pending.is_some() {
          tr("session_delete")
        } else if thread_help {
          tr("session_keys")
        } else {
          ""
        };
        let footer = format!("{notice}\n{keys}");
        let width = usize::from(screen.width.max(1));
        let height = footer
          .lines()
          .map(|l| {
            unicode_width::UnicodeWidthStr::width(l)
              .div_ceil(width)
              .max(1)
          })
          .sum::<usize>()
          + usize::from(!notice.is_empty());
        let outer = Layout::vertical([
          Constraint::Min(1),
          Constraint::Length(height.min(usize::from(screen.height / 2)) as u16),
        ])
        .split(screen);
        let panes = if screen.width >= 76 {
          Layout::horizontal([Constraint::Percentage(68), Constraint::Fill(1)])
        } else {
          Layout::vertical([Constraint::Percentage(55), Constraint::Fill(1)])
        }
        .split(outer[0]);
        let now = chrono::Utc::now().timestamp();
        let entries = rows
          .iter()
          .enumerate()
          .map(|(i, (id, title, dir, updated, count))| {
            let group = i == 0 || rows[i - 1].2 != *dir;
            let label = if group {
              format!("{dir}  {count}\n{title}")
            } else {
              title.clone()
            };
            let age = updated
              .map(|t| {
                let n = (now - t).max(0);
                if n < 60 {
                  format!("{n}s")
                } else if n < 3600 {
                  format!("{}m", n / 60)
                } else if n < 86400 {
                  format!("{}h", n / 3600)
                } else {
                  format!("{}d", n / 86400)
                }
              })
              .unwrap_or_else(|| "—".into());
            let prefix = if group { "\n" } else { "" };
            Row::new([
              label,
              if *id == 0 {
                String::new()
              } else {
                format!(
                  "{prefix}{}",
                  if Some(*id) == chat.id {
                    tr("current_session")
                  } else {
                    tr("saved_session")
                  }
                )
              },
              if *id == 0 {
                String::new()
              } else {
                format!("{prefix}{age}")
              },
            ])
            .height(if group { 2 } else { 1 })
          });
        let table = Table::new(
          entries,
          [
            Constraint::Fill(1),
            Constraint::Length(11),
            Constraint::Length(9),
          ],
        )
        .header(
          Row::new([tr("threads"), tr("session_status"), tr("updated")])
            .style(base.fg(theme.muted)),
        )
        .row_highlight_style(
          base
            .bg(theme.selected_background)
            .fg(theme.selected_foreground),
        )
        .highlight_symbol("› ");
        frame.render_stateful_widget(
          table,
          panes[0],
          &mut TableState::default().with_selected(Some(thread_index)),
        );
        let selected = rows.get(thread_index).filter(|r| r.0 != 0);
        if selected.map(|r| r.0) != detail.as_ref().map(|(id, _)| *id) {
          detail =
            selected.and_then(|r| chat.history.load(r.0).ok().flatten().map(|(_, c)| (r.0, c)));
        }
        let details = detail
          .as_ref()
          .map(|(id, c)| {
            let last = |user| {
              c.messages
                .iter()
                .rev()
                .find(|m| {
                  if user {
                    m.role == super::Role::User
                  } else {
                    matches!(m.role, super::Role::Assistant | super::Role::Plan)
                      && m.tool_calls.is_empty()
                  }
                })
                .map_or("—", |m| m.content.as_str())
            };
            format!(
              "{}\n{}\n\n{}\n{}\n\n{}\n{}\n\n{}\n{}\n\n{}\n{}",
              c.title,
              if Some(*id) == chat.id {
                tr("current_session")
              } else {
                tr("saved_session")
              },
              tr("models"),
              c.model.as_deref().unwrap_or("—"),
              tr("cwd"),
              selected.map_or("—", |r| r.2.as_str()),
              tr("last_message"),
              last(false),
              tr("user"),
              last(true)
            )
          })
          .unwrap_or_default();
        frame.render_widget(
          Paragraph::new(details).wrap(Wrap { trim: false }).block(
            Block::default()
              .borders(if screen.width >= 76 {
                Borders::LEFT
              } else {
                Borders::TOP
              })
              .title(tr("details")),
          ),
          panes[1],
        );
        frame.render_widget(Paragraph::new(footer).wrap(Wrap { trim: false }), outer[1]);
        return;
      }
      if info == Some(true) || permission_index.is_some() {
        use ratatui::{
          layout::Rect,
          widgets::{Clear, Padding},
        };
        let screen = frame.area();
        let width = usize::from(screen.width.saturating_sub(4).max(1));
        let mut lines = vec![];
        let picking = permission_index.is_some();
        let heading = if picking {
          tr("permissions")
        } else {
          tr("warnings_title")
        };
        lines.push(Line::styled(
          heading,
          base
            .bg(theme.surface)
            .add_modifier(ratatui::style::Modifier::BOLD),
        ));
        lines.push(Line::default());
        let mut selected_start = 0;
        if let Some(selected) = permission_index {
          for (i, key) in ["perm_ask", "perm_auto", "perm_full", "perm_read"]
            .iter()
            .enumerate()
          {
            let label = format!(
              "{} {}. {}{}",
              if i == selected { "›" } else { " " },
              i + 1,
              tr(key),
              if levels[i] == chat.conversation.permission {
                format!(" ({})", tr("current_session"))
              } else {
                String::new()
              }
            );
            let description = tr(
              [
                "perm_ask_desc",
                "perm_auto_desc",
                "perm_full_desc",
                "perm_read_desc",
              ][i],
            );
            let col = width.min(32);
            let style = if i == selected {
              base
                .fg(theme.selected_foreground)
                .bg(theme.selected_background)
            } else {
              base.bg(theme.surface)
            };
            if i == selected {
              selected_start = lines.len();
            }
            let inline = width > 50;
            let available = if inline { width - col } else { width };
            for (n, part) in draft_lines(description, description.len(), available)
              .0
              .iter()
              .enumerate()
            {
              if n == 0 && !inline {
                lines.push(Line::styled(label.clone(), style));
              }
              let prefix = if inline {
                format!("{:<col$}", if n == 0 { label.as_str() } else { "" })
              } else {
                String::new()
              };
              lines.push(
                Line::from(vec![
                  Span::styled(prefix, style),
                  Span::styled(
                    part.clone(),
                    if i == selected {
                      style
                    } else {
                      style.fg(theme.muted)
                    },
                  ),
                ])
                .style(style),
              );
            }
          }
        } else {
          let warning = chat
            .warnings
            .get(warning_index)
            .map(String::as_str)
            .unwrap_or(tr("no_warnings"));
          lines.extend(
            draft_lines(warning, warning.len(), width)
              .0
              .into_iter()
              .skip(usize::from(info_scroll))
              .map(Line::raw),
          );
        }
        let h = (lines.len() + 3).min(screen.height as usize) as u16;
        let rect = Rect::new(screen.x, screen.bottom() - h, screen.width, h);
        let body = Rect::new(rect.x, rect.y, rect.width, h.saturating_sub(1));
        frame.render_widget(Clear, rect);
        frame.render_widget(
          Paragraph::new(lines)
            .scroll((
              selected_start.saturating_sub(body.height.saturating_sub(3) as usize) as u16,
              0,
            ))
            .block(
              Block::default()
                .padding(Padding::new(2, 1, 1, 0))
                .style(base.bg(theme.surface)),
            ),
          body,
        );
        frame.render_widget(
          Paragraph::new(if picking {
            tr("model_picker_keys")
          } else {
            tr("warning_keys")
          }),
          Rect::new(rect.x, rect.bottom() - 1, rect.width, 1),
        );
        return;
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
      Event::Paste(text) if settings_view.is_some() => {
        if let Some(view) = settings_view.as_mut() {
          view.paste(&text);
        }
        continue;
      }
      Event::Paste(text)
        if choosing_model.is_none()
          && permission_index.is_none()
          && info.is_none()
          && threads.is_none() =>
      {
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
    if let Some(view) = settings_view.as_mut() {
      use super::settings_view::Action;
      match view.handle(key) {
        Action::None => {}
        Action::Close => settings_view = None,
        Action::Copy(command) => chat.copy_text(command),
        Action::Save => {
          let settings = view.settings.clone();
          match chat.apply_settings(&model, settings) {
            Ok(()) => settings_view = None,
            Err(error) => view.message = Some(error.message().into()),
          }
        }
      }
      continue;
    }
    if info.is_none()
      && permission_index.is_none()
      && key.kind == KeyEventKind::Press
      && let Some(approval) = chat.approval.as_mut()
    {
      use argvus_ferret::agent::ApprovalReply;
      let plain = !key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
      // While a decline reason is typed, keys edit it; Esc returns to the
      // choices.
      if let Some(reason) = approval.reason.as_mut() {
        match key.code {
          KeyCode::Enter => {
            let reason = std::mem::take(reason);
            chat.answer(ApprovalReply::Declined(reason));
          }
          KeyCode::Esc => approval.reason = None,
          KeyCode::Backspace => {
            reason.pop();
          }
          KeyCode::Char(character) if plain => reason.push(character),
          _ => {}
        }
        continue;
      }
      let reply = match key.code {
        KeyCode::F(6) | KeyCode::Char('y') if plain => Some(ApprovalReply::Approved),
        KeyCode::F(7) => Some(ApprovalReply::Declined(String::new())),
        KeyCode::Char('a') if plain => Some(ApprovalReply::AlwaysAllow),
        KeyCode::Char('s') if plain => Some(ApprovalReply::Stop),
        KeyCode::Char('n') if plain => {
          approval.reason = Some(String::new());
          continue;
        }
        _ => None,
      };
      if let Some(reply) = reply {
        chat.answer(reply);
        continue;
      }
    }
    if info.is_none()
      && permission_index.is_none()
      && key.kind == KeyEventKind::Press
      && matches!(key.code, KeyCode::F(6) | KeyCode::F(7))
    {
      let accept = key.code == KeyCode::F(6);
      if !accept {
        plan_dismissed = true;
      } else if !plan_dismissed
        && chat.generation.is_none()
        && chat.conversation.mode == Mode::Plan
        && chat.conversation.messages.last().is_some_and(|m| {
          m.role == super::Role::Plan
            || m.role == super::Role::Assistant
              && m.content.trim_start().starts_with("• Proposed Plan")
        })
        && let Err(error) = chat.implement_plan(&model)
      {
        chat.warn(error.message().into());
      }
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
    if let Some(i) = permission_index {
      match key.code {
        KeyCode::Esc => permission_index = None,
        KeyCode::Up => permission_index = Some(i.saturating_sub(1)),
        KeyCode::Down => permission_index = Some((i + 1).min(3)),
        KeyCode::Char(c @ '1'..='4') => permission_index = Some((c as u8 - b'1') as usize),
        KeyCode::Enter => {
          let old = chat.conversation.permission;
          chat.conversation.permission = levels[i];
          if let Err(e) = chat.save() {
            chat.conversation.permission = old;
            chat.warn(e.message().into());
          }
          permission_index = None;
        }
        _ => {}
      }
      continue;
    }
    if info == Some(true) {
      match key.code {
        KeyCode::Char('k') => {
          warning_index += 1;
          info_scroll = 0;
          if warning_index >= chat.warnings.len() {
            info = None;
          }
        }
        KeyCode::Esc => {
          if warning_index < chat.warnings.len() {
            chat.warnings.remove(warning_index);
          }
          info = None;
        }
        KeyCode::Char('o') if key.modifiers == KeyModifiers::CONTROL => {
          if let Some(text) = chat.warnings.get(warning_index) {
            chat.copy_text(text.clone());
            continue;
          }
        }
        _ => {}
      }
      if info.is_none() {
        continue;
      }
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
        if let Some((id, ..)) = rows.get(thread_index).filter(|r| r.0 != 0) {
          if let Some((target, revision)) = delete_pending.take() {
            if target == *id {
              match chat.history.delete(target, revision) {
                Ok(true) => {
                  if chat.id == Some(target) {
                    chat.clear();
                  }
                  threads = Some(session_rows(chat, &expanded_groups)?);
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
        KeyCode::Char('?') => thread_help = !thread_help,
        KeyCode::Char('n') => {
          chat
            .submit(&model, "/new")
            .map_err(|e| io::Error::other(e.message().to_owned()))?;
          threads = None;
          input.clear();
          cursor = 0;
        }
        KeyCode::Enter if rows.get(thread_index).is_some_and(|r| r.0 == 0) => {
          expanded_groups.insert(rows[thread_index].2.clone());
          threads = Some(session_rows(chat, &expanded_groups)?);
        }
        KeyCode::Esc => threads = None,
        KeyCode::Up => thread_index = thread_index.saturating_sub(1),
        KeyCode::Down => thread_index = (thread_index + 1).min(rows.len().saturating_sub(1)),
        KeyCode::Enter => {
          if let Some((id, ..)) = rows.get(thread_index).filter(|r| r.0 != 0) {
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
    if key.code == KeyCode::Char('s')
      && key.modifiers == KeyModifiers::ALT
      && chat.generation.is_none()
    {
      settings_view = Some(super::settings_view::SettingsView::open(
        &chat.settings,
        &model,
      ));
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
    if key.code == KeyCode::Enter
      && matches!(input.trim(), "/settings" | "/set")
      && chat.generation.is_none()
    {
      settings_view = Some(super::settings_view::SettingsView::open(
        &chat.settings,
        &model,
      ));
      input.clear();
      cursor = 0;
      continue;
    }
    if key.code == KeyCode::Enter && input.trim() == "/permissions" && chat.generation.is_none() {
      permission_index = levels
        .iter()
        .position(|p| *p == chat.conversation.permission);
      input.clear();
      cursor = 0;
      continue;
    }
    let resume_command = key.code == KeyCode::Enter
      && key.modifiers.is_empty()
      && matches!(input.trim(), "/resume" | "/sessions");
    if chat.generation.is_none()
      && (resume_command || (key.code == KeyCode::Left && input.is_empty()))
    {
      detail = None;
      thread_help = false;
      match session_rows(chat, &expanded_groups) {
        Ok(rows) => {
          thread_index = rows
            .iter()
            .position(|(id, ..)| Some(*id) == chat.id)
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
      (KeyCode::BackTab, _) if chat.generation.is_none() => {
        chat.set_mode(chat.conversation.mode.next());
      }
      (KeyCode::Esc, _) if chat.generation.is_some() => chat.cancel(),
      (KeyCode::F(2), _) => {
        warning_index = 0;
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
        plan_dismissed = false;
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
      (KeyCode::Char(c), mods)
        if !c.is_control()
          && (!mods.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
            || mods.contains(KeyModifiers::CONTROL | KeyModifiers::ALT)
            || !c.is_ascii()) =>
      {
        input.insert(cursor, c);
        cursor += c.len_utf8();
      }
      _ => {}
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn streamed_markdown_colors_code_and_restores_prose() {
    let theme = argvus_theme::Theme::load();
    let mut source = String::new();
    for fragment in [
      "Intro\n\n`",
      "``rust\n    let x = 42; // demo",
      "\n``",
      "`\n\nAfter",
    ] {
      source.push_str(fragment);
      let rendered = super::render_tui_transcript(&source, &theme);
      if source.contains("42") {
        let spans: Vec<_> = rendered.lines.iter().flat_map(|line| &line.spans).collect();
        assert!(
          spans
            .iter()
            .any(|s| s.content == "let" && s.style.fg == Some(theme.accent))
        );
        assert!(
          spans
            .iter()
            .any(|s| s.content == "42" && s.style.fg == Some(theme.warning))
        );
        assert!(spans.iter().any(|s| s.content == "    "));
        if source.ends_with("After") {
          assert!(
            spans
              .iter()
              .any(|s| s.content == "After" && s.style.fg == Some(theme.foreground))
          );
        }
      }
    }
    for (language, color) in [("sh", theme.accent), ("text", theme.link)] {
      let rendered = super::render_tui_transcript(&format!("```{language}\nfi\n```"), &theme);
      assert!(
        rendered
          .lines
          .iter()
          .flat_map(|line| &line.spans)
          .any(|s| s.content == "fi" && s.style.fg == Some(color))
      );
    }
  }

  #[test]
  fn plans_reflow_at_the_terminal_width() {
    use ratatui::{Terminal, backend::TestBackend, widgets::Paragraph};
    let theme = argvus_theme::Theme::load();
    for width in [32u16, 96] {
      let plan = "# Title\n\n- A long item that should wrap while keeping the continuation aligned with the first word.\n\n```python\n    pass\n```";
      let lines = super::plan_lines(plan, &theme, usize::from(width));
      assert!(lines.iter().all(|l| l.width() <= usize::from(width)));
      assert!(lines.iter().any(|l| l.to_string().contains("      pass")));
      let mut term = Terminal::new(TestBackend::new(width, 20)).unwrap();
      term
        .draw(|f| f.render_widget(Paragraph::new(lines), f.area()))
        .unwrap();
      assert_eq!(term.backend().buffer()[(width - 1, 1)].bg, theme.surface);
    }
  }

  use super::draft_lines;

  #[test]
  fn conversation_roles_and_activity_render_in_the_transcript() {
    use crate::ferret::{Message, Role};
    use ratatui::{Terminal, backend::TestBackend, widgets::Paragraph};
    let theme = argvus_theme::Theme::load();
    let messages = [
      Message::new(Role::User, "question"),
      Message::new(Role::Assistant, "reply"),
    ];
    let text = super::conversation_text(
      &messages,
      "",
      "",
      "",
      &super::TranscriptView {
        planning: false,
        width: 60,
        expanded: false,
        elapsed: Some(std::time::Duration::from_secs(2)),
      },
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
  fn reasoning_streams_while_thinking_and_folds_once_the_answer_starts() {
    let style = ratatui::style::Style::default();
    assert!(super::reasoning_lines(" \n", true, false, style).is_empty());
    let reasoning: String = (1..=9).map(|step| format!("step {step}\n\n")).collect();
    // The heading, the latest six lines and a blank line.
    let thinking = super::reasoning_lines(&reasoning, true, false, style);
    assert_eq!(thinking.len(), 8);
    assert_eq!(thinking[1].to_string(), "  step 4");
    assert_eq!(thinking[6].to_string(), "  step 9");
    // Ctrl+T shows every line, also after the answer started.
    assert_eq!(
      super::reasoning_lines(&reasoning, true, true, style).len(),
      11
    );
    assert_eq!(
      super::reasoning_lines(&reasoning, false, true, style).len(),
      11
    );
    // Once the answer streams, one summary line remains.
    assert_eq!(
      super::reasoning_lines(&reasoning, false, false, style).len(),
      2
    );
  }

  #[test]
  fn multiline_cursor_tracks_wide_cells_and_trailing_newline() {
    let (lines, point) = draft_lines("a界b\nz", 4, 3);
    assert_eq!(lines, ["a界", "b", "z"]);
    assert_eq!(point, (1, 0));
    assert_eq!(draft_lines("a\n", 2, 8).1, (1, 0));
  }
}
