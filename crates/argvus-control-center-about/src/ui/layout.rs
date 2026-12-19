//! Responsive layout calculation of the About page.
use ratatui::layout::{Constraint, Layout, Rect};

/// Split of the area inside the shared Control Center frame.
pub struct Areas {
  pub tabs: Rect,
  /// Thin rule between the tabs and the document.
  pub rule: Rect,
  pub body: Rect,
}

pub fn areas(area: Rect) -> Areas {
  let rows = Layout::vertical([
    Constraint::Length(1),
    Constraint::Length(1),
    Constraint::Min(0),
  ])
  .split(area);
  Areas {
    tabs: rows[0],
    rule: rows[1],
    body: rows[2],
  }
}

pub fn system_body(body: Rect, wide: bool) -> (Rect, Rect) {
  if wide {
    let columns =
      Layout::horizontal([Constraint::Percentage(38), Constraint::Percentage(62)]).split(body);
    (columns[0], columns[1])
  } else {
    let rows =
      Layout::vertical([Constraint::Percentage(30), Constraint::Percentage(70)]).split(body);
    (rows[0], rows[1])
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn areas_cover_full_height() {
    let areas = areas(Rect::new(1, 4, 118, 23));
    assert_eq!(areas.tabs.y, 4);
    assert_eq!(areas.rule.y, 5);
    assert_eq!(areas.body, Rect::new(1, 6, 118, 21));
  }

  #[test]
  fn system_body_splits_wide_and_narrow() {
    let body = Rect::new(0, 0, 120, 20);
    let (logo, doc) = system_body(body, true);
    assert_eq!(logo.x, 0);
    assert!(doc.x > logo.x);

    let narrow = Rect::new(0, 0, 80, 20);
    let (logo, doc) = system_body(narrow, false);
    assert_eq!(logo.x, 0);
    assert_eq!(doc.x, 0);
    assert!(doc.y > logo.y);
  }
}
