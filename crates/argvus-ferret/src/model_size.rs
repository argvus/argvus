//! How many parameters a local model has, from its metadata or its name.
//!
//! Plan and Build depend on the model calling tools with exact arguments.
//! Small models often cannot, while they still chat well; the frontend uses
//! the size to suggest Chat mode for them.

use serde_json::Value;

/// Models with fewer parameters are small for Plan and Build.
pub const SMALL_MODEL_PARAMETERS: u64 = 7_000_000_000;

const BILLION: f64 = 1e9;
const MILLION: f64 = 1e6;

/// The parameter count of a size label such as `3B`, `1.5B`, `500M`,
/// `3.1B` or `8x7B`, case-insensitive.
pub fn parse_size(label: &str) -> Option<u64> {
  let label = label.trim().to_ascii_lowercase();
  let (experts, size) = match label.split_once('x') {
    Some((experts, size)) => (experts.parse::<u32>().ok()?, size),
    None => (1, label.as_str()),
  };
  let (number, unit) = size.split_at(size.len().checked_sub(1)?);
  let scale = match unit {
    "b" => BILLION,
    "m" => MILLION,
    _ => return None,
  };
  let number: f64 = number.parse().ok()?;
  (number.is_finite() && number > 0.0).then(|| (number * scale * f64::from(experts)) as u64)
}

/// The size a model or file name states, such as `qwen2.5:3b` or
/// `Qwen2.5-3B-Instruct-Q4_K_M.gguf`.
pub fn from_name(name: &str) -> Option<u64> {
  let name = name.rsplit('/').next().unwrap_or(name);
  let name = name.strip_suffix(".gguf").unwrap_or(name);
  name
    .split(['-', '_', ':', ' '])
    .filter(|part| part.starts_with(|first: char| first.is_ascii_digit()))
    .find_map(parse_size)
}

/// The size GGUF metadata records, as returned by [`crate::gguf::inspect`].
pub fn from_gguf(metadata: &Value) -> Option<u64> {
  metadata["general.parameter_count"]
    .as_u64()
    .filter(|count| *count > 0)
    .or_else(|| metadata["general.size_label"].as_str().and_then(parse_size))
}

/// The size an Ollama `/api/show` reply records.
pub fn from_ollama(metadata: &Value) -> Option<u64> {
  metadata["model_info"]["general.parameter_count"]
    .as_u64()
    .filter(|count| *count > 0)
    .or_else(|| {
      metadata["details"]["parameter_size"]
        .as_str()
        .and_then(parse_size)
    })
}

/// `count` as a short label: `3B`, `1.5B` or `500M`.
pub fn label(count: u64) -> String {
  let count = count as f64;
  let (value, unit) = if count >= BILLION {
    (count / BILLION, "B")
  } else {
    (count / MILLION, "M")
  };
  let text = format!("{value:.1}");
  format!("{}{unit}", text.strip_suffix(".0").unwrap_or(&text))
}

#[cfg(test)]
mod tests {
  use serde_json::json;

  use super::*;

  #[test]
  fn size_labels_scale_by_unit_and_experts() {
    assert_eq!(parse_size("3B"), Some(3_000_000_000));
    assert_eq!(parse_size("1.5b"), Some(1_500_000_000));
    assert_eq!(parse_size("500M"), Some(500_000_000));
    assert_eq!(parse_size("8x7B"), Some(56_000_000_000));
    for label in ["", "B", "q4", "3", "-1B", "latest", "x7B"] {
      assert_eq!(parse_size(label), None, "{label}");
    }
  }

  #[test]
  fn names_state_the_size_in_one_of_their_parts() {
    let three = Some(3_000_000_000);
    assert_eq!(from_name("/models/Qwen2.5-3B-Instruct-Q4_K_M.gguf"), three);
    assert_eq!(from_name("qwen2.5:3b"), three);
    assert_eq!(
      from_name("llama3.2:1b-instruct-q4_K_M"),
      Some(1_000_000_000)
    );
    assert_eq!(from_name("Llama-3.2-1B"), Some(1_000_000_000));
    // Version numbers and quantizations are not sizes.
    assert_eq!(from_name("phi3:mini"), None);
    assert_eq!(from_name("gemma3:latest"), None);
  }

  #[test]
  fn metadata_prefers_the_exact_count_over_the_label() {
    let gguf = json!({"general.parameter_count": 3_085_938_688u64, "general.size_label": "3B"});
    assert_eq!(from_gguf(&gguf), Some(3_085_938_688));
    assert_eq!(
      from_gguf(&json!({"general.size_label": "1.5B"})),
      Some(1_500_000_000)
    );
    assert_eq!(from_gguf(&json!({})), None);
    let ollama = json!({"details": {"parameter_size": "3.2B"}});
    assert_eq!(from_ollama(&ollama), Some(3_200_000_000));
    let exact = json!({"model_info": {"general.parameter_count": 8_030_261_248u64}});
    assert_eq!(from_ollama(&exact), Some(8_030_261_248));
  }

  #[test]
  fn labels_round_to_one_decimal() {
    assert_eq!(label(3_085_938_688), "3.1B");
    assert_eq!(label(1_000_000_000), "1B");
    assert_eq!(label(494_032_768), "494M");
  }
}
