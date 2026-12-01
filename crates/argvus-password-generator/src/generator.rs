const LOWER: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const UPPER: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = br##"!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~"##;
const WORDS: &str = include_str!("../data/words.txt");
const PREFIXES: &str = include_str!("../data/prefixes.txt");

#[derive(Clone, Copy)]
pub enum Mode {
  Random { numbers: bool, symbols: bool },
  Words { capitalize: bool, full: bool },
  Pin,
}

impl Mode {
  pub fn limits(self) -> (usize, usize) {
    match self {
      Self::Random { .. } => (8, 100),
      Self::Words { .. } => (3, 20),
      Self::Pin => (3, 12),
    }
  }

  pub fn generate(self, length: usize) -> Option<String> {
    let (min, max) = self.limits();
    if !(min..=max).contains(&length) {
      return None;
    }
    match self {
      Self::Pin => sample_chars(DIGITS, length),
      Self::Random { numbers, symbols } => {
        let mut classes = vec![LOWER, UPPER];
        if numbers {
          classes.push(DIGITS);
        }
        if symbols {
          classes.push(SYMBOLS);
        }
        let alphabet = classes.concat();
        loop {
          let candidate = sample_chars(&alphabet, length)?;
          if classes
            .iter()
            .all(|class| candidate.bytes().any(|byte| class.contains(&byte)))
          {
            return Some(candidate);
          }
        }
      }
      Self::Words { capitalize, full } => {
        let entries: Vec<_> = if full { WORDS } else { PREFIXES }.lines().collect();
        let mut result = (0..length)
          .map(|_| index(entries.len()).map(|choice| entries[choice]))
          .collect::<Option<Vec<_>>>()?
          .join("-");
        if capitalize {
          result.get_mut(..1)?.make_ascii_uppercase();
        }
        Some(result)
      }
    }
  }
}

fn sample_chars(alphabet: &[u8], length: usize) -> Option<String> {
  (0..length)
    .map(|_| index(alphabet.len()).map(|choice| char::from(alphabet[choice])))
    .collect()
}

fn index(length: usize) -> Option<usize> {
  sample_index(length, || getrandom::u32().ok())
}

fn sample_index(length: usize, mut draw: impl FnMut() -> Option<u32>) -> Option<usize> {
  let bound = u32::try_from(length).ok().filter(|bound| *bound != 0)?;
  let threshold = bound.wrapping_neg() % bound;
  loop {
    let value = draw()?;
    if value >= threshold {
      return Some((value % bound) as usize);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rejects_biased_draws_and_propagates_entropy_failure() {
    // A bound of ten rejects the first six possible u32 values.
    let mut draws = [0, 5, 27].into_iter();
    assert_eq!(sample_index(10, || draws.next()), Some(7));
    assert_eq!(sample_index(10, || None), None);
    assert_eq!(sample_index(0, || unreachable!()), None);
  }

  #[test]
  fn lengths_and_alphabets() {
    for numbers in [false, true] {
      for symbols in [false, true] {
        let mode = Mode::Random { numbers, symbols };
        for length in [8, 100] {
          let value = mode.generate(length).unwrap();
          assert_eq!(value.len(), length);
          assert!(value.bytes().any(|byte| byte.is_ascii_lowercase()));
          assert!(value.bytes().any(|byte| byte.is_ascii_uppercase()));
          assert_eq!(value.bytes().any(|byte| byte.is_ascii_digit()), numbers);
          assert_eq!(value.bytes().any(|byte| SYMBOLS.contains(&byte)), symbols);
        }
        assert!(mode.generate(7).is_none());
        assert!(mode.generate(101).is_none());
      }
    }
    for length in [3, 12] {
      let pin = Mode::Pin.generate(length).unwrap();
      assert_eq!(pin.len(), length);
      assert!(pin.bytes().all(|byte| byte.is_ascii_digit()));
    }
    assert_eq!(sample_chars(b"0", 3).as_deref(), Some("000"));
    assert!(Mode::Pin.generate(2).is_none());
    assert!(Mode::Pin.generate(13).is_none());
  }

  #[test]
  fn wordlists_and_output() {
    use std::collections::HashSet;
    for (full, list, expected) in [(false, PREFIXES, 1295), (true, WORDS, 7772)] {
      let entries: HashSet<_> = list.lines().collect();
      assert_eq!(entries.len(), expected);
      assert_eq!(entries.len(), list.lines().count());
      assert!(
        entries
          .iter()
          .all(|entry| entry.bytes().all(|byte| byte.is_ascii_lowercase()))
      );
      for length in [3, 20] {
        let mode = Mode::Words {
          full,
          capitalize: true,
        };
        let result = mode.generate(length).unwrap();
        assert!(result.as_bytes()[0].is_ascii_uppercase());
        let lowercase = result.to_ascii_lowercase();
        assert_eq!(lowercase.split('-').count(), length);
        assert!(lowercase.split('-').all(|part| entries.contains(part)));
        assert!(mode.generate(2).is_none());
        assert!(mode.generate(21).is_none());
      }
    }
  }
}
