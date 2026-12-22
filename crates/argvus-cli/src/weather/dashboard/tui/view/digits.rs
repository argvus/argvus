//! Temperature in digits three rows tall, drawn with half blocks.

pub(super) const ROWS: u16 = 3;

/// Pixels of a character: five rows of three columns, from the highest bit.
fn pixels(character: char) -> Option<[u8; 5]> {
  Some(match character {
    '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
    '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
    '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
    '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
    '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
    '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
    '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
    '7' => [0b111, 0b001, 0b001, 0b001, 0b001],
    '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
    '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
    '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
    '°' => [0b111, 0b101, 0b111, 0b000, 0b000],
    'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
    'F' => [0b111, 0b100, 0b111, 0b100, 0b100],
    _ => return None,
  })
}

/// Rows of the enlarged text, or `None` when a character has no large form,
/// as in the dash that stands for a missing temperature.
pub(super) fn large(text: &str) -> Option<[String; ROWS as usize]> {
  let glyphs: Vec<_> = text.chars().map(pixels).collect::<Option<_>>()?;
  Some([0, 1, 2].map(|row| {
    let columns = glyphs.iter().map(|glyph| {
      let upper = glyph[row * 2];
      let lower = glyph.get(row * 2 + 1).copied().unwrap_or(0);
      [0b100, 0b010, 0b001].map(|bit| match (upper & bit != 0, lower & bit != 0) {
        (true, true) => '█',
        (true, false) => '▀',
        (false, true) => '▄',
        (false, false) => ' ',
      })
    });
    let characters: Vec<String> = columns.map(String::from_iter).collect();
    characters.join(" ")
  }))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn enlarges_every_character_of_a_temperature() {
    let rows = large("-1234567890°CF").unwrap();
    assert!(rows.iter().all(|row| row.chars().count() == 14 * 4 - 1));
    assert_eq!(large("7").unwrap(), ["▀▀█", "  █", "  ▀"]);
    assert!(large("—").is_none());
  }
}
