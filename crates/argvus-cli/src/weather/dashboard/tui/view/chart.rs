//! Scales of the temperature charts.
use std::ops::RangeInclusive;

/// Table width from which the temperature ranges have room for a chart.
pub(super) const MIN_WIDTH: u16 = 60;
/// Heights of a trend two rows tall, with eight steps in each row.
pub(super) const TREND_LEVELS: u64 = 16;
/// Leaves a gap above it, so the bars of consecutive days do not touch.
pub(super) const BLOCK: &str = "▆";
const MAX_COLUMNS_PER_BLOCK: u16 = 4;
/// Columns between the starts of two marks of the axis.
const MARK_SPACING: u16 = 8;

/// Heights for `width` columns. The lowest temperature keeps a visible bar and
/// hours without a temperature have none.
pub(super) fn trend(temperatures: &[Option<f64>], width: usize) -> Vec<Option<u64>> {
  if temperatures.is_empty() {
    return Vec::new();
  }
  let known = || temperatures.iter().flatten().copied();
  let low = known().fold(f64::INFINITY, f64::min);
  let high = known().fold(f64::NEG_INFINITY, f64::max);
  let highest_step = (TREND_LEVELS - 1) as f64;
  (0..width)
    .map(|column| {
      let temperature = temperatures[column * temperatures.len() / width]?;
      let share = if high - low < 0.01 {
        0.5
      } else {
        (temperature - low) / (high - low)
      };
      Some(1 + (share * highest_step).round() as u64)
    })
    .collect()
}

/// Horizontal scale shared by the temperature ranges of all days.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Scale {
  low: i64,
  blocks: u16,
  pub degrees_per_block: i64,
  pub columns_per_block: u16,
}

impl Scale {
  /// Scale from the lowest to the highest of `limits` in `width` columns, or
  /// `None` when there is nothing to show.
  pub(super) fn new(limits: impl Iterator<Item = (i64, i64)>, width: u16) -> Option<Self> {
    let (low, high) = limits.reduce(|all, day| (all.0.min(day.0), all.1.max(day.1)))?;
    if width == 0 {
      return None;
    }
    let degrees = high.saturating_sub(low).saturating_add(1);
    // Ranges wider than the chart put several degrees in each block.
    let degrees_per_block = (degrees - 1) / i64::from(width) + 1;
    let blocks = u16::try_from((degrees - 1) / degrees_per_block + 1).ok()?;
    Some(Self {
      low,
      blocks,
      degrees_per_block,
      columns_per_block: (width / blocks).clamp(1, MAX_COLUMNS_PER_BLOCK),
    })
  }

  /// Columns of a block that are filled; wide blocks end with a gap.
  pub(super) fn filled_columns(&self) -> u16 {
    self.columns_per_block.saturating_sub(1).max(1)
  }

  pub(super) fn blocks(&self, (low, high): (i64, i64)) -> RangeInclusive<u16> {
    let block = |degrees: i64| {
      let block = (degrees - self.low) / self.degrees_per_block;
      u16::try_from(block).unwrap_or(0).min(self.blocks - 1)
    };
    block(low)..=block(high)
  }

  /// Columns and labels of the axis.
  pub(super) fn marks(&self, unit: &str) -> Vec<(u16, String)> {
    let step = MARK_SPACING.div_ceil(self.columns_per_block);
    (0..self.blocks)
      .step_by(usize::from(step))
      .map(|block| {
        let degrees = self.low + i64::from(block) * self.degrees_per_block;
        (block * self.columns_per_block, format!("{degrees}{unit}"))
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn trend_keeps_gaps_and_centers_constant_temperatures() {
    assert_eq!(
      trend(&[Some(-5.0), None, Some(5.0)], 3),
      [Some(1), None, Some(16)]
    );
    assert_eq!(trend(&[Some(12.0)], 2), [Some(9), Some(9)]);
    assert_eq!(trend(&[None], 1), [None]);
    assert!(trend(&[], 5).is_empty());
    assert!(trend(&[Some(1.0)], 0).is_empty());
  }

  #[test]
  fn scale_places_days_by_degree() {
    let scale = Scale::new([(-3, 2), (0, 12)].into_iter(), 70).unwrap();
    assert_eq!((scale.degrees_per_block, scale.columns_per_block), (1, 4));
    assert_eq!(scale.blocks((-3, 2)), 0..=5);
    assert_eq!(scale.blocks((0, 12)), 3..=15);
    assert_eq!(scale.marks("°C")[1], (8, "-1°C".into()));
  }

  #[test]
  fn scale_groups_degrees_that_do_not_fit() {
    let scale = Scale::new([(0, 40)].into_iter(), 20).unwrap();
    assert_eq!((scale.degrees_per_block, scale.columns_per_block), (3, 1));
    assert_eq!(scale.blocks((0, 40)), 0..=13);
    assert_eq!(
      Scale::new([(7, 7)].into_iter(), 20).unwrap().blocks((7, 7)),
      0..=0
    );
    assert_eq!(Scale::new([].into_iter(), 20), None);
    assert_eq!(Scale::new([(1, 2)].into_iter(), 0), None);
  }
}
