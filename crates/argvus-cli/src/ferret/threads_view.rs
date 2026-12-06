//! Thread command center: the stored conversations filtered by status and
//! grouped by project, with the details of the selected one.

use std::collections::HashSet;

use argvus_ferret::{Conversation, Mode, Role};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
  Block, Borders, Clear, HighlightSpacing, Padding, Paragraph, Row, Table, TableState, Wrap,
};

use super::{Chat, tr};

/// Threads listed per project before "Show more".
const GROUP_LIMIT: usize = 10;

/// Conversation ID, title, project directory and last update time.
type SessionRow = (i64, String, String, Option<i64>);

/// Below this width the details move under the list.
const SIDE_BY_SIDE_WIDTH: u16 = 76;

/// Where a thread stands for the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Status {
  /// The open thread waits for an approval.
  NeedsYou,
  /// The open thread is generating.
  Working,
  /// The open thread is idle.
  Ready,
  Inactive,
}

impl Status {
  fn of(chat: &Chat) -> Self {
    if chat.approval.is_some() {
      Self::NeedsYou
    } else if chat.generation.is_some() {
      Self::Working
    } else {
      Self::Ready
    }
  }

  fn label(self) -> &'static str {
    tr(match self {
      Self::NeedsYou => "filter_needs_you",
      Self::Working => "filter_working",
      Self::Ready => "filter_ready",
      Self::Inactive => "filter_inactive",
    })
  }

  fn marker(self, theme: &argvus_theme::Theme) -> (&'static str, Color) {
    match self {
      Self::NeedsYou => ("●", theme.warning),
      Self::Working => ("●", theme.accent),
      Self::Ready | Self::Inactive => ("○", theme.muted),
    }
  }
}

/// The tabs above the list; `None` shows every status.
const FILTERS: [Option<Status>; 5] = [
  None,
  Some(Status::NeedsYou),
  Some(Status::Working),
  Some(Status::Ready),
  Some(Status::Inactive),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grouping {
  Project,
  None,
}

/// A stored conversation, without its messages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Thread {
  pub id: i64,
  pub title: String,
  pub directory: String,
  pub updated: Option<i64>,
}

/// One line of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
  /// A project heading with its number of threads; never selected.
  Group(String, usize),
  /// Index into the threads.
  Thread(usize),
  /// Unfolds the rest of a project.
  ShowMore(String),
}

/// What the conversation screen does after a key.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Action {
  None,
  Close,
  New,
  Open(i64),
  /// First Ctrl+D on a thread: its revision is needed to confirm.
  ArmDelete(i64),
  /// Second Ctrl+D on the same thread, at the revision read by the first.
  Delete(i64, i64),
}

pub(super) struct ThreadsView {
  threads: Vec<Thread>,
  /// The conversation open in the composer and its status.
  current: Option<(i64, Status)>,
  filter: usize,
  grouping: Grouping,
  expanded: HashSet<String>,
  entries: Vec<Entry>,
  selected: usize,
  help: bool,
  pub delete_pending: Option<(i64, i64)>,
  pub resume_pending: Option<(i64, i64)>,
  /// Shown above the keys until the next key.
  pub notice: Option<String>,
  detail: Option<(i64, Conversation)>,
}

impl ThreadsView {
  /// Open on the conversation in the composer.
  pub fn open(chat: &Chat) -> std::io::Result<Self> {
    let mut view = Self::new(rows(chat)?, chat.id);
    view.refresh(chat);
    if let Some(index) = view
      .entries
      .iter()
      .position(|entry| matches!(entry, Entry::Thread(i) if Some(view.threads[*i].id) == chat.id))
    {
      view.selected = index;
    }
    Ok(view)
  }

  fn new(rows: Vec<SessionRow>, current: Option<i64>) -> Self {
    let threads = rows
      .into_iter()
      .map(|(id, title, directory, updated)| Thread {
        id,
        title,
        directory,
        updated,
      })
      .collect();
    let mut view = Self {
      threads,
      current: current.map(|id| (id, Status::Ready)),
      filter: 0,
      grouping: Grouping::Project,
      expanded: HashSet::new(),
      entries: Vec::new(),
      selected: 0,
      help: false,
      delete_pending: None,
      resume_pending: None,
      notice: None,
      detail: None,
    };
    view.rebuild();
    view
  }

  /// Read the threads again, after one was deleted.
  pub fn reload(&mut self, chat: &Chat) -> std::io::Result<()> {
    self.threads = Self::new(rows(chat)?, chat.id).threads;
    self.detail = None;
    self.refresh(chat);
    Ok(())
  }

  /// Follow the open conversation, whose status changes while it runs.
  pub fn refresh(&mut self, chat: &Chat) {
    let current = chat.id.map(|id| (id, Status::of(chat)));
    if current != self.current {
      self.current = current;
      self.rebuild();
    }
  }

  fn status(&self, thread: &Thread) -> Status {
    match self.current {
      Some((id, status)) if id == thread.id => status,
      _ => Status::Inactive,
    }
  }

  fn count(&self, filter: Option<Status>) -> usize {
    self
      .threads
      .iter()
      .filter(|thread| filter.is_none_or(|status| self.status(thread) == status))
      .count()
  }

  /// Lay the list out again, keeping the selected line when it remains.
  fn rebuild(&mut self) {
    let previous = self.entries.get(self.selected).cloned();
    let filter = FILTERS[self.filter];
    let mut shown: Vec<usize> = (0..self.threads.len())
      .filter(|&i| filter.is_none_or(|status| self.status(&self.threads[i]) == status))
      .collect();
    self.entries.clear();
    match self.grouping {
      Grouping::None => {
        shown.sort_by_key(|&i| {
          let thread = &self.threads[i];
          std::cmp::Reverse((thread.updated, thread.id))
        });
        self.entries.extend(shown.into_iter().map(Entry::Thread));
      }
      // The history lists threads by project, newest first within each.
      Grouping::Project => {
        for group in shown.chunk_by(|a, b| self.threads[*a].directory == self.threads[*b].directory)
        {
          let directory = self.threads[group[0]].directory.clone();
          let limit = if self.expanded.contains(&directory) {
            group.len()
          } else {
            GROUP_LIMIT.min(group.len())
          };
          self
            .entries
            .push(Entry::Group(directory.clone(), group.len()));
          self
            .entries
            .extend(group[..limit].iter().copied().map(Entry::Thread));
          if limit < group.len() {
            self.entries.push(Entry::ShowMore(directory));
          }
        }
      }
    }
    self.selected = previous
      .and_then(|entry| self.entries.iter().position(|e| *e == entry))
      .unwrap_or(0);
    self.select_from(self.selected, 1);
  }

  /// Select the first selectable line from `start` in `step` direction,
  /// else the nearest one the other way.
  fn select_from(&mut self, start: usize, step: isize) {
    let selectable = |entry: &Entry| !matches!(entry, Entry::Group(..));
    let mut index = start as isize;
    while (0..self.entries.len() as isize).contains(&index) {
      if selectable(&self.entries[index as usize]) {
        self.selected = index as usize;
        return;
      }
      index += step;
    }
    if let Some(index) = (0..self.entries.len())
      .rev()
      .filter(|&i| selectable(&self.entries[i]))
      .min_by_key(|&i| i.abs_diff(start))
    {
      self.selected = index;
    }
  }

  fn move_by(&mut self, step: isize) {
    let target = self.selected as isize + step;
    if !(0..self.entries.len() as isize).contains(&target) {
      return;
    }
    let before = self.selected;
    self.select_from(target as usize, step);
    // Only a heading lies beyond: stay.
    if (self.selected as isize - before as isize).signum() != step.signum() {
      self.selected = before;
    }
  }

  fn selected_thread(&self) -> Option<&Thread> {
    match self.entries.get(self.selected)? {
      Entry::Thread(index) => self.threads.get(*index),
      _ => None,
    }
  }

  /// `busy`: the open conversation is generating, so another one cannot be
  /// opened, created or deleted yet.
  pub fn handle(&mut self, key: KeyEvent, busy: bool) -> Action {
    if key.kind == KeyEventKind::Release {
      return Action::None;
    }
    if key.code != KeyCode::Enter {
      self.resume_pending = None;
    }
    self.notice = None;
    let selected = self.selected_thread().map(|thread| thread.id);
    if key.code == KeyCode::Char('d') && key.modifiers == KeyModifiers::CONTROL {
      let Some(id) = selected.filter(|_| key.kind == KeyEventKind::Press) else {
        return Action::None;
      };
      if busy {
        self.notice = Some(tr("working").into());
        return Action::None;
      }
      return match self.delete_pending.take() {
        Some((target, revision)) if target == id => Action::Delete(id, revision),
        _ => Action::ArmDelete(id),
      };
    }
    self.delete_pending = None;
    match key.code {
      KeyCode::Esc => return Action::Close,
      KeyCode::Up => self.move_by(-1),
      KeyCode::Down => self.move_by(1),
      KeyCode::Tab => {
        self.filter = (self.filter + 1) % FILTERS.len();
        self.rebuild();
      }
      KeyCode::BackTab => {
        self.filter = (self.filter + FILTERS.len() - 1) % FILTERS.len();
        self.rebuild();
      }
      KeyCode::Char('g') => {
        self.grouping = match self.grouping {
          Grouping::Project => Grouping::None,
          Grouping::None => Grouping::Project,
        };
        self.rebuild();
      }
      KeyCode::Char('?') => self.help = !self.help,
      KeyCode::Char('n') if busy => self.notice = Some(tr("working").into()),
      KeyCode::Char('n') => return Action::New,
      KeyCode::Enter => match self.entries.get(self.selected) {
        Some(Entry::ShowMore(directory)) => {
          self.expanded.insert(directory.clone());
          self.rebuild();
        }
        Some(Entry::Thread(_)) => {
          let id = selected.unwrap_or_default();
          if self.current.is_some_and(|(current, _)| current == id) && busy {
            return Action::Close;
          }
          if busy {
            self.notice = Some(tr("working").into());
          } else {
            return Action::Open(id);
          }
        }
        _ => {}
      },
      _ => {}
    }
    Action::None
  }

  pub fn draw(&mut self, frame: &mut Frame, theme: &argvus_theme::Theme, chat: &Chat) {
    let screen = frame.area();
    let base = Style::default().fg(theme.foreground).bg(theme.background);
    frame.render_widget(Clear, screen);
    frame.render_widget(Block::default().style(base), screen);
    let notice = if let Some(notice) = &self.notice {
      notice.clone()
    } else if self.resume_pending.is_some() {
      chat.status.clone()
    } else if self.delete_pending.is_some() {
      tr("session_delete").to_owned()
    } else if self.help {
      tr("session_keys").to_owned()
    } else {
      String::new()
    };
    let notice_height = if notice.is_empty() {
      0
    } else {
      let width = usize::from(screen.width.max(1));
      unicode_width::UnicodeWidthStr::width(notice.as_str())
        .div_ceil(width)
        .clamp(1, 3) as u16
    };
    let [header, tabs, rule, body, notice_area, _, keys] = Layout::vertical([
      Constraint::Length(1),
      Constraint::Length(1),
      Constraint::Length(1),
      Constraint::Min(1),
      Constraint::Length(notice_height),
      Constraint::Length(1),
      Constraint::Length(1),
    ])
    .areas(screen.inner(ratatui::layout::Margin::new(2, 1)));
    self.draw_header(frame, [header, tabs, rule], theme, base);
    let side_by_side = screen.width >= SIDE_BY_SIDE_WIDTH;
    let [list, details] = if side_by_side {
      Layout::horizontal([Constraint::Percentage(68), Constraint::Fill(1)])
    } else {
      Layout::vertical([Constraint::Percentage(55), Constraint::Fill(1)])
    }
    .spacing(1)
    .areas(body);
    self.draw_list(frame, list, theme, base);
    self.draw_details(frame, details, side_by_side, theme, base, chat);
    frame.render_widget(
      Paragraph::new(notice)
        .wrap(Wrap { trim: false })
        .style(base.fg(theme.warning)),
      notice_area,
    );
    frame.render_widget(footer(theme, base), keys);
  }

  fn draw_header(
    &self,
    frame: &mut Frame,
    [header, tabs, rule]: [Rect; 3],
    theme: &argvus_theme::Theme,
    base: Style,
  ) {
    let bold = Modifier::BOLD;
    let grouping = match self.grouping {
      Grouping::Project => tr("group_project"),
      Grouping::None => tr("group_none"),
    };
    frame.render_widget(
      Line::from(vec![
        Span::styled(tr("threads_title"), base.add_modifier(bold)),
        Span::styled(
          format!("   {}: {grouping}  ", tr("group_label")),
          base.fg(theme.muted),
        ),
        Span::styled("g", base.add_modifier(bold)),
      ]),
      header,
    );
    let mut spans = Vec::new();
    for (index, filter) in FILTERS.iter().enumerate() {
      let label = filter.map_or(tr("filter_all"), Status::label);
      let text = format!(" {label} {} ", self.count(*filter));
      spans.push(if index == self.filter {
        Span::styled(text, base.bg(theme.surface).add_modifier(bold))
      } else {
        Span::styled(text, base.fg(theme.muted))
      });
      spans.push(Span::raw(" "));
    }
    let hint = Line::from(vec![
      Span::styled("tab/shift+tab ", base.add_modifier(bold)),
      Span::styled(tr("filter_hint"), base.fg(theme.muted)),
    ]);
    let hint_width = hint.width() as u16;
    let [filters, hint_area] =
      Layout::horizontal([Constraint::Fill(1), Constraint::Length(hint_width)]).areas(tabs);
    frame.render_widget(Line::from(spans).style(base), filters);
    frame.render_widget(hint.alignment(Alignment::Right), hint_area);
    frame.render_widget(
      Paragraph::new("─".repeat(usize::from(rule.width))).style(base.fg(theme.border)),
      rule,
    );
  }

  fn draw_list(&self, frame: &mut Frame, area: Rect, theme: &argvus_theme::Theme, base: Style) {
    let now = chrono::Utc::now().timestamp();
    let rows = self.entries.iter().map(|entry| match entry {
      Entry::Group(directory, count) => Row::new([Line::from(vec![
        Span::styled(directory.clone(), base.fg(theme.muted)),
        Span::styled(format!("  {count}"), base.fg(theme.muted)),
      ])]),
      Entry::ShowMore(_) => Row::new([Line::styled(format!("  {}", tr("show_more")), base)]),
      Entry::Thread(index) => {
        let thread = &self.threads[*index];
        let status = self.status(thread);
        let (marker, marker_color) = status.marker(theme);
        let title = if thread.title.trim().is_empty() {
          tr("untitled_thread")
        } else {
          thread.title.as_str()
        };
        Row::new([
          Line::from(vec![
            Span::styled(format!("{marker} "), base.fg(marker_color)),
            Span::styled(title.to_owned(), base.fg(title_color(thread.id, theme))),
          ]),
          Line::styled(status.label(), base),
          Line::styled(
            thread
              .updated
              .map_or_else(|| "—".into(), |time| ago(now, time)),
            base.fg(theme.muted),
          )
          .alignment(Alignment::Right),
        ])
      }
    });
    let table = Table::new(
      rows,
      [
        Constraint::Fill(1),
        Constraint::Length(10),
        Constraint::Length(9),
      ],
    )
    .header(
      Row::new([
        Line::raw(format!("  {}", tr("threads"))),
        Line::raw(tr("session_status")),
        Line::raw(tr("updated")).alignment(Alignment::Right),
      ])
      .style(base.fg(theme.muted)),
    )
    .style(base)
    .column_spacing(2)
    .row_highlight_style(
      Style::default()
        .bg(theme.selected_background)
        .fg(theme.selected_foreground),
    )
    .highlight_symbol("› ")
    .highlight_spacing(HighlightSpacing::Always);
    frame.render_stateful_widget(
      table,
      area,
      &mut TableState::default().with_selected(Some(self.selected)),
    );
  }

  fn draw_details(
    &mut self,
    frame: &mut Frame,
    area: Rect,
    side_by_side: bool,
    theme: &argvus_theme::Theme,
    base: Style,
    chat: &Chat,
  ) {
    let selected = self.selected_thread().cloned();
    let id = selected.as_ref().map(|thread| thread.id);
    // The open conversation is read live; others from the history, once.
    if id.is_some() && id != chat.id && id != self.detail.as_ref().map(|(id, _)| *id) {
      self.detail = id.and_then(|id| {
        chat
          .history
          .load(id)
          .ok()
          .flatten()
          .map(|(_, conversation)| (id, conversation))
      });
    }
    let conversation = match id {
      Some(id) if Some(id) == chat.id => Some(&chat.conversation),
      Some(_) => self.detail.as_ref().map(|(_, conversation)| conversation),
      None => None,
    };
    let bold = Modifier::BOLD;
    let mut text = Text::from(vec![
      Line::styled(tr("thread_details"), base.add_modifier(bold)),
      Line::default(),
    ]);
    if let (Some(thread), Some(conversation)) = (&selected, conversation) {
      let status = self.status(thread);
      let (marker, marker_color) = status.marker(theme);
      let title = if conversation.title.trim().is_empty() {
        tr("untitled_thread")
      } else {
        conversation.title.as_str()
      };
      let labelled = |label: &str, value: &str| {
        Line::from(vec![
          Span::styled(format!("{label}: "), base.fg(theme.muted)),
          Span::styled(value.to_owned(), base),
        ])
      };
      let last = |user: bool| {
        conversation
          .messages
          .iter()
          .rev()
          .find(|message| {
            if user {
              message.role == Role::User
            } else {
              matches!(message.role, Role::Assistant | Role::Plan) && message.tool_calls.is_empty()
            }
          })
          .map_or("—", |message| message.content.as_str())
      };
      let mode = tr(match conversation.mode {
        Mode::Chat => "mode_chat",
        Mode::Plan => "mode_plan",
        Mode::Build => "mode_build",
      });
      text.lines.extend([
        Line::styled(title.to_owned(), base.add_modifier(bold)),
        Line::from(vec![
          Span::styled(format!("{marker} "), base.fg(marker_color)),
          Span::styled(status.label(), base),
        ]),
        Line::default(),
        labelled(
          tr("model_label"),
          conversation.model.as_deref().unwrap_or("—"),
        ),
        Line::styled(mode, base),
        Line::default(),
        Line::styled(tr("group_project"), base.fg(theme.muted)),
        Line::styled(thread.directory.clone(), base),
        Line::default(),
        Line::styled(tr("last_message"), base.fg(theme.muted)),
      ]);
      text
        .lines
        .extend(super::tui_frontend::render_markdown(last(false).trim(), theme, false).lines);
      text.lines.extend([
        Line::default(),
        Line::styled(tr("prompt"), base.fg(theme.muted)),
        Line::styled(last(true).to_owned(), base),
      ]);
    }
    let block = if side_by_side {
      Block::default()
        .borders(Borders::LEFT)
        .padding(Padding::left(2))
    } else {
      Block::default()
        .borders(Borders::TOP)
        .padding(Padding::top(1))
    };
    frame.render_widget(
      Paragraph::new(text)
        .wrap(Wrap { trim: false })
        .style(base)
        .block(block.border_style(base.fg(theme.border))),
      area,
    );
  }
}

fn rows(chat: &Chat) -> std::io::Result<Vec<SessionRow>> {
  chat.history.session_rows().map_err(std::io::Error::other)
}

/// The keys of the screen, each followed by what it does.
fn footer(theme: &argvus_theme::Theme, base: Style) -> Line<'static> {
  let mut spans = Vec::new();
  for (key, label) in [
    ("?", "footer_help"),
    ("esc", "footer_back"),
    ("↑/↓", "footer_move"),
    ("enter", "footer_open"),
    ("n", "footer_new"),
  ] {
    spans.push(Span::styled(key, base.add_modifier(Modifier::BOLD)));
    spans.push(Span::styled(
      format!(" {}   ", tr(label)),
      base.fg(theme.muted),
    ));
  }
  Line::from(spans)
}

/// A colour of the theme that tells threads apart at a glance; the same
/// thread always gets the same one.
fn title_color(id: i64, theme: &argvus_theme::Theme) -> Color {
  let palette = [
    theme.foreground,
    theme.warning,
    theme.link,
    theme.error,
    theme.success,
    theme.accent,
  ];
  palette[id.rem_euclid(palette.len() as i64) as usize]
}

/// How long ago `time` was, in its largest unit: "29s ago", "15h ago".
fn ago(now: i64, time: i64) -> String {
  let seconds = (now - time).max(0);
  let value = match seconds {
    0..60 => format!("{seconds}s"),
    60..3600 => format!("{}m", seconds / 60),
    3600..86400 => format!("{}h", seconds / 3600),
    _ => format!("{}d", seconds / 86400),
  };
  tr("time_ago").replace("{value}", &value)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn rows(count: i64, directory: &str) -> Vec<SessionRow> {
    (1..=count)
      .map(|id| (id, format!("thread {id}"), directory.into(), Some(100 - id)))
      .collect()
  }

  fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
  }

  #[test]
  fn filters_count_and_list_threads_by_status() {
    let mut view = ThreadsView::new(rows(3, "/p"), Some(2));
    view.current = Some((2, Status::Working));
    view.rebuild();
    assert_eq!(view.count(None), 3);
    assert_eq!(view.count(Some(Status::Working)), 1);
    assert_eq!(view.count(Some(Status::Inactive)), 2);
    assert_eq!(view.count(Some(Status::NeedsYou)), 0);
    // Tab: Needs you (empty), then Working.
    view.handle(key(KeyCode::Tab), false);
    assert!(view.selected_thread().is_none());
    view.handle(key(KeyCode::Tab), false);
    assert_eq!(view.selected_thread().map(|t| t.id), Some(2));
    // Shift+Tab twice returns to All.
    view.handle(key(KeyCode::BackTab), false);
    view.handle(key(KeyCode::BackTab), false);
    assert_eq!(view.filter, 0);
  }

  #[test]
  fn project_groups_fold_and_headings_are_never_selected() {
    let mut all = rows(12, "/a");
    all.extend(
      rows(1, "/b")
        .into_iter()
        .map(|(_, title, directory, updated)| (99, title, directory, updated)),
    );
    let mut view = ThreadsView::new(all, None);
    assert_eq!(view.entries[0], Entry::Group("/a".into(), 12));
    assert_eq!(view.selected, 1);
    // Up stays below the heading.
    view.handle(key(KeyCode::Up), false);
    assert_eq!(view.selected, 1);
    assert_eq!(view.entries[GROUP_LIMIT + 1], Entry::ShowMore("/a".into()));
    view.selected = GROUP_LIMIT + 1;
    assert_eq!(view.handle(key(KeyCode::Enter), false), Action::None);
    assert_eq!(view.entries.len(), 1 + 12 + 1 + 1);
    // Down skips the next heading.
    view.selected = 12;
    view.handle(key(KeyCode::Down), false);
    assert_eq!(view.selected_thread().map(|t| t.id), Some(99));
    // `g` lists every thread without headings, newest first.
    view.handle(key(KeyCode::Char('g')), false);
    assert!(
      view
        .entries
        .iter()
        .all(|entry| matches!(entry, Entry::Thread(_)))
    );
    assert_eq!(view.selected_thread().map(|t| t.id), Some(99));
  }

  #[test]
  fn opening_deleting_and_creating_wait_for_the_running_turn() {
    let mut view = ThreadsView::new(rows(2, "/p"), Some(1));
    view.current = Some((1, Status::Working));
    view.rebuild();
    view.selected = 2;
    assert_eq!(view.handle(key(KeyCode::Enter), true), Action::None);
    assert!(view.notice.is_some());
    assert_eq!(view.handle(key(KeyCode::Char('n')), true), Action::None);
    view.selected = 1;
    assert_eq!(view.handle(key(KeyCode::Enter), true), Action::Close);
    view.selected = 2;
    assert_eq!(view.handle(key(KeyCode::Enter), false), Action::Open(2));
    let delete = KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL);
    assert_eq!(view.handle(delete, false), Action::ArmDelete(2));
    view.delete_pending = Some((2, 7));
    assert_eq!(view.handle(delete, false), Action::Delete(2, 7));
  }

  #[test]
  fn ages_use_the_largest_unit() {
    assert!(ago(100, 71).contains("29s"));
    assert!(ago(100_000, 100_000 - 15 * 3600).contains("15h"));
    assert!(ago(0, 10).contains("0s"));
  }

  #[test]
  fn the_selected_row_uses_the_selection_colours_at_any_width() {
    use ratatui::{Terminal, backend::TestBackend};
    let theme = argvus_theme::Theme::load();
    let view = ThreadsView::new(rows(3, "/p"), None);
    for width in [40u16, 120] {
      let mut terminal = Terminal::new(TestBackend::new(width, 12)).unwrap();
      terminal
        .draw(|frame| {
          view.draw_list(
            frame,
            frame.area(),
            &theme,
            Style::default().fg(theme.foreground),
          );
        })
        .unwrap();
      let buffer = terminal.backend().buffer();
      // Header, group heading, then the selected first thread.
      let cell = &buffer[(4, 2)];
      assert_eq!(cell.bg, theme.selected_background);
      assert_eq!(cell.fg, theme.selected_foreground);
    }
  }
}
