//! Ratatui presentation for the password generator.
use super::{Generator, MODES};
use argvus_i18n::Lang;
use argvus_theme::Theme;
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Margin},
  style::{Style, Stylize},
  text::{Line, Span},
  widgets::{Block, Borders, Paragraph, Wrap},
};

impl Generator {
  pub(super) fn render(
    &self,
    frame: &mut Frame,
    theme: &Theme,
    lang: Lang,
    hints: Lang,
    settings: Lang,
  ) {
    let area = frame.area();
    let content_style = Style::new().fg(theme.foreground).bg(theme.background);
    let accent = Style::new().fg(theme.accent).bold();
    let border = Style::new().fg(theme.border);
    let muted = Style::new().fg(theme.muted);
    let selected = Style::new()
      .bg(theme.selected_background)
      .fg(theme.selected_foreground)
      .bold();
    if area.width < 32 || area.height < 18 {
      frame.render_widget(
        Paragraph::new(settings.tr("control_center.terminal_window_is_too_small"))
          .style(content_style)
          .wrap(Wrap { trim: true }),
        area,
      );
      return;
    }

    // Kitty supplies the themed default background; keep it translucent.
    let background = if theme.high_contrast {
      content_style
    } else {
      Style::new().fg(theme.foreground)
    };
    let outer = Block::bordered().style(background).border_style(border);
    let inner = outer.inner(area).inner(Margin::new(1, 0));
    frame.render_widget(outer, area);
    let [header, tabs, options, result, status, footer] = Layout::vertical([
      Constraint::Length(2),
      Constraint::Length(2),
      Constraint::Length(if self.tab == 2 { 2 } else { 4 }),
      Constraint::Min(2),
      Constraint::Length(1),
      Constraint::Length(if area.width < 72 { 4 } else { 2 }),
    ])
    .areas(inner);

    frame.render_widget(
      Paragraph::new(Line::from(vec![
        Span::styled(" ARGVUS ", selected),
        Span::styled("  Password Generator", accent),
      ]))
      .block(
        Block::default()
          .borders(Borders::BOTTOM)
          .border_style(border),
      ),
      header,
    );

    let tabs_text = MODES
      .iter()
      .enumerate()
      .map(|(index, key)| {
        let style = if index == self.tab {
          selected
        } else {
          Style::new().fg(theme.tab_inactive)
        };
        Span::styled(format!(" {} ", lang.tr(key)), style)
      })
      .collect::<Vec<_>>();
    frame.render_widget(
      Paragraph::new(vec![
        self.row(0, vec![Span::raw(lang.tr("type"))], accent),
        Line::from(tabs_text),
      ]),
      tabs,
    );

    let (min, max) = self.mode().limits();
    let length = self.lengths[self.tab];
    let filled = (length - min) * 16 / (max - min);
    let length_label = lang.tr(if self.tab == 1 { "parts" } else { "characters" });
    let mut controls = vec![
      self.row(
        1,
        vec![
          Span::raw(length_label),
          Span::styled(format!("  {length}"), accent),
        ],
        accent,
      ),
      Line::from(vec![
        Span::raw("  "),
        Span::styled("━".repeat(filled), accent),
        Span::styled("─".repeat(16 - filled), border),
      ]),
    ];
    if self.tab < 2 {
      let keys = if self.tab == 0 {
        ["numbers", "symbols"]
      } else {
        ["capitalize", "full"]
      };
      for (index, key) in keys.iter().enumerate() {
        let marker = if self.options[self.tab][index] {
          Span::styled("[x] ", accent)
        } else {
          Span::styled("[ ] ", muted)
        };
        controls.push(self.row(index + 2, vec![marker, Span::raw(lang.tr(key))], accent));
      }
    }
    frame.render_widget(Paragraph::new(controls), options);
    frame.render_widget(
      Paragraph::new(self.value.as_deref().unwrap_or_default())
        .style(Style::new().fg(theme.foreground).bg(theme.surface).bold())
        .block(
          Block::bordered()
            .border_style(border)
            .title(Span::styled(lang.tr("result"), accent)),
        )
        .wrap(Wrap { trim: false }),
      result,
    );
    if !self.status.is_empty() {
      let color = if self.status == "copied" {
        theme.success
      } else {
        theme.error
      };
      frame.render_widget(Paragraph::new(lang.tr(self.status)).fg(color), status);
    }
    let hint = |key, label| [Span::styled(key, accent), Span::styled(label, muted)];
    frame.render_widget(
      Paragraph::new(vec![
        Line::from(
          [
            hint("↑↓/Tab ", format!("{} · ", hints.tr("navigate"))),
            hint(
              "← → ",
              format!("{} · ", settings.tr("control_center.hint.adjust")),
            ),
            hint("Enter/Space ", settings.tr("control_center.hint.toggle")),
          ]
          .concat(),
        ),
        Line::from(
          [
            hint("C ", format!("{} · ", lang.tr("copy"))),
            hint("R ", format!("{} · ", lang.tr("refresh"))),
            hint("Esc ", hints.tr("close")),
          ]
          .concat(),
        ),
      ])
      .wrap(Wrap { trim: true }),
      footer,
    );
  }

  fn row(&self, index: usize, spans: Vec<Span<'static>>, accent: Style) -> Line<'static> {
    let mut row = vec![if self.focus == index {
      Span::styled("› ", accent)
    } else {
      Span::raw("  ")
    }];
    row.extend(spans);
    let line = Line::from(row);
    if self.focus == index {
      line.bold()
    } else {
      line
    }
  }
}
