//! Keys of the terminal keypad for each profile and what each key does.
use crate::preferences::{Preferences, Profile};

/// Keys per keypad row.
pub(super) const COLUMNS: usize = 4;

/// What pressing a key does to the active input field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
  /// Inserts the text at the cursor; symbols such as `÷` insert the
  /// operator the evaluator reads (`/`).
  Insert(&'static str),
  /// Empties the active field and the shown result.
  Clear,
}

/// How a key is drawn: functions and operators use the accent color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tone {
  Plain,
  Accent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Key {
  pub(super) label: &'static str,
  pub(super) action: Action,
  pub(super) tone: Tone,
}

const fn key(label: &'static str, text: &'static str, tone: Tone) -> Key {
  Key {
    label,
    action: Action::Insert(text),
    tone,
  }
}

const fn plain(label: &'static str) -> Key {
  key(label, label, Tone::Plain)
}

const SCIENTIFIC: [Key; 8] = [
  key("sin", "sin(", Tone::Accent),
  key("cos", "cos(", Tone::Accent),
  key("tan", "tan(", Tone::Accent),
  key("sqrt", "sqrt(", Tone::Accent),
  key("log", "log(", Tone::Accent),
  key("ln", "ln(", Tone::Accent),
  key("π", "pi", Tone::Accent),
  key("e", "e", Tone::Accent),
];

const PROGRAMMING: [Key; 12] = [
  plain("A"),
  plain("B"),
  plain("C"),
  plain("D"),
  plain("E"),
  plain("F"),
  key("<<", "<<", Tone::Accent),
  key(">>", ">>", Tone::Accent),
  key("AND", " AND ", Tone::Accent),
  key("OR", " OR ", Tone::Accent),
  key("XOR", " XOR ", Tone::Accent),
  key("NOT", "NOT ", Tone::Accent),
];

/// Number block shared by every profile.
const NUMBERS: [Key; 20] = [
  plain("("),
  plain(")"),
  plain("^"),
  Key {
    label: "AC",
    action: Action::Clear,
    tone: Tone::Accent,
  },
  plain("7"),
  plain("8"),
  plain("9"),
  key("÷", "/", Tone::Accent),
  plain("4"),
  plain("5"),
  plain("6"),
  key("×", "*", Tone::Accent),
  plain("1"),
  plain("2"),
  plain("3"),
  key("−", "-", Tone::Accent),
  plain("0"),
  plain("."),
  plain("%"),
  key("+", "+", Tone::Accent),
];

/// The keys shown for `profile`, row by row, [`COLUMNS`] per row.
pub(super) fn keys(profile: Profile) -> Vec<Key> {
  let functions: &[Key] = match profile {
    Profile::Scientific => &SCIENTIFIC,
    Profile::Programming => &PROGRAMMING,
    Profile::Basic | Profile::Financial | Profile::Conversion => &[],
  };
  functions.iter().chain(&NUMBERS).copied().collect()
}

/// Whether `key` makes sense with the current settings: Programming has no
/// decimal point and accepts only the digits of its base.
pub(super) fn enabled(key: &Key, preferences: &Preferences) -> bool {
  if preferences.profile != Profile::Programming {
    return true;
  }
  if key.label == "." {
    return false;
  }
  let mut characters = key.label.chars();
  match (characters.next(), characters.next()) {
    (Some(character), None) => character
      .to_digit(16)
      .is_none_or(|digit| digit < preferences.programming.base.radix()),
    _ => true,
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::programming::Base;

  fn find(profile: Profile, label: &str) -> Key {
    keys(profile)
      .into_iter()
      .find(|key| key.label == label)
      .unwrap()
  }

  #[test]
  fn every_profile_fills_whole_rows_and_ends_with_the_number_block() {
    for profile in Profile::ALL {
      let keys = keys(profile);
      assert_eq!(keys.len() % COLUMNS, 0);
      assert_eq!(keys[keys.len() - NUMBERS.len()..], NUMBERS);
    }
    assert_eq!(keys(Profile::Scientific)[0].label, "sin");
    assert_eq!(keys(Profile::Programming)[0].label, "A");
    assert_eq!(keys(Profile::Basic)[0].label, "(");
  }

  #[test]
  fn symbols_insert_operators_the_evaluator_reads() {
    for (label, text) in [("÷", "/"), ("×", "*"), ("−", "-"), ("π", "pi")] {
      assert_eq!(
        find(Profile::Scientific, label).action,
        Action::Insert(text)
      );
    }
    assert_eq!(find(Profile::Basic, "AC").action, Action::Clear);
  }

  #[test]
  fn programming_disables_the_point_and_digits_outside_the_base() {
    let mut preferences = Preferences {
      profile: Profile::Programming,
      ..Preferences::default()
    };
    preferences.programming.base = Base::Octal;
    let enabled_for = |label| enabled(&find(Profile::Programming, label), &preferences);
    assert!(enabled_for("7"));
    assert!(!enabled_for("8"));
    assert!(!enabled_for("A"));
    assert!(!enabled_for("."));
    assert!(enabled_for("AND"));
    assert!(enabled_for("AC"));
    preferences.programming.base = Base::Hexadecimal;
    assert!(enabled(&find(Profile::Programming, "F"), &preferences));
    preferences.profile = Profile::Scientific;
    assert!(enabled(&find(Profile::Scientific, "."), &preferences));
  }
}
