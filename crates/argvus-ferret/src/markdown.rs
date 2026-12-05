//! Shared transcript rendering without external resources or executable content.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Style {
  pub language: Option<Language>,
  pub heading: u8,
  pub bold: bool,
  pub emphasis: bool,
  pub code: bool,
  pub link: bool,
  /// The ```` ``` ```` lines around a fenced code block. They stay visible so
  /// a copied answer keeps its Markdown, as in `llama-cli`.
  pub fence: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
  Rust,
  Shell,
  Python,
  Javascript,
  Json,
}

impl Language {
  fn from_info(info: &str) -> Option<Self> {
    match info
      .split_whitespace()
      .next()?
      .to_ascii_lowercase()
      .as_str()
    {
      "rust" | "rs" => Some(Self::Rust),
      "sh" | "shell" | "bash" | "zsh" => Some(Self::Shell),
      "py" | "python" => Some(Self::Python),
      "js" | "javascript" | "ts" | "typescript" => Some(Self::Javascript),
      "json" => Some(Self::Json),
      _ => None,
    }
  }
}

pub fn render(markdown: &str, mut emit: impl FnMut(&str, Style)) {
  let mut style = Style::default();
  let mut next_number: Vec<Option<u64>> = Vec::new();
  let mut fenced = false;
  let fence = Style {
    fence: true,
    ..Style::default()
  };
  for event in Parser::new_ext(
    markdown,
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
  ) {
    match event {
      Event::Start(Tag::Strong) => style.bold = true,
      Event::Start(Tag::Emphasis) => style.emphasis = true,
      Event::Start(Tag::Heading { level, .. }) => {
        style.heading = level as u8;
        emit(&format!("{} ", "#".repeat(level as usize)), style);
      }
      Event::Start(Tag::CodeBlock(kind)) => {
        if let pulldown_cmark::CodeBlockKind::Fenced(info) = kind {
          emit(&format!("```{info}\n"), fence);
          style.language = Language::from_info(&info);
          fenced = true;
        }
        style.code = true;
      }
      Event::Start(Tag::BlockQuote(_)) => emit("│ ", style),
      Event::Start(Tag::Link { .. }) => style.link = true,
      Event::Start(Tag::List(number)) => next_number.push(number),
      Event::Start(Tag::Item) => match next_number.last_mut() {
        Some(Some(number)) => {
          emit(&format!("{number}. "), style);
          *number += 1;
        }
        _ => emit("• ", style),
      },
      Event::Start(Tag::TableHead) => style.bold = true,
      Event::End(TagEnd::Heading(_)) => {
        style.heading = 0;
        emit("\n\n", style);
      }
      Event::End(TagEnd::Strong) => style.bold = false,
      Event::End(TagEnd::Emphasis) => style.emphasis = false,
      Event::End(TagEnd::CodeBlock) => {
        style.code = false;
        style.language = None;
        if std::mem::take(&mut fenced) {
          emit("```\n", fence);
        }
        emit("\n", style);
      }
      Event::End(TagEnd::Link) => style.link = false,
      Event::End(TagEnd::List(_)) => {
        next_number.pop();
      }
      Event::End(TagEnd::TableHead) => {
        style.bold = false;
        emit("\n", style);
      }
      Event::End(TagEnd::TableCell) => emit(" │ ", style),
      Event::End(TagEnd::Paragraph) => emit("\n\n", style),
      Event::End(TagEnd::Item | TagEnd::TableRow) | Event::HardBreak => {
        emit("\n", style);
      }
      Event::SoftBreak => emit("\n", style),
      Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => emit(&text, style),
      Event::Code(code) => emit(
        &code,
        Style {
          code: true,
          ..style
        },
      ),
      Event::Rule => emit("────────\n", style),
      _ => {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn renders_partial_fence_and_preserves_html_as_text() {
    let mut chunks = Vec::new();
    render(
      "# Heading\n\n<script>demo</script>\n\n```rust\nlet value = 3;",
      |text, style| {
        chunks.push((text.to_owned(), style));
      },
    );
    assert!(
      chunks
        .iter()
        .any(|(text, style)| text == "Heading" && style.heading == 1)
    );
    assert!(chunks.iter().any(|(text, _)| text.contains("<script>")));
    assert!(
      chunks
        .iter()
        .any(|(text, style)| text.contains("let value") && style.language == Some(Language::Rust))
    );
  }

  #[test]
  fn fences_and_heading_markers_stay_visible() {
    let mut text = String::new();
    let mut fences = Vec::new();
    render(
      "## Find files\n\n```bash\nfind . -name '*.rs'\n```\n",
      |chunk, style| {
        text.push_str(chunk);
        if style.fence {
          fences.push(chunk.to_owned());
        }
      },
    );
    assert_eq!(
      text,
      "## Find files\n\n```bash\nfind . -name '*.rs'\n```\n\n"
    );
    assert_eq!(fences, ["```bash\n", "```\n"]);
  }
}
