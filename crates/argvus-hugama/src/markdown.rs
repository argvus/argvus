//! Shared transcript rendering without external resources or executable content.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Style {
  pub bold: bool,
  pub emphasis: bool,
  pub code: bool,
  pub link: bool,
}

pub fn render(markdown: &str, mut emit: impl FnMut(&str, Style)) {
  let mut style = Style::default();
  let mut next_number: Vec<Option<u64>> = Vec::new();
  for event in Parser::new_ext(
    markdown,
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
  ) {
    match event {
      Event::Start(Tag::Heading { .. } | Tag::Strong) => style.bold = true,
      Event::Start(Tag::Emphasis) => style.emphasis = true,
      Event::Start(Tag::CodeBlock(_)) => style.code = true,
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
        style.bold = false;
        emit("\n", style);
      }
      Event::End(TagEnd::Strong) => style.bold = false,
      Event::End(TagEnd::Emphasis) => style.emphasis = false,
      Event::End(TagEnd::CodeBlock) => {
        style.code = false;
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
      Event::End(TagEnd::Paragraph | TagEnd::Item | TagEnd::TableRow) | Event::HardBreak => {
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
        .any(|(text, style)| text == "Heading" && style.bold)
    );
    assert!(chunks.iter().any(|(text, _)| text.contains("<script>")));
    assert!(
      chunks
        .iter()
        .any(|(text, style)| text.contains("let value") && style.code)
    );
  }
}
