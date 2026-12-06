//! `/bench`: prompt and generation speed of a model with the current
//! settings, compared with earlier runs to tune GPU layers, threads and
//! batch size.

use crate::inference::Metrics;
use crate::settings::{Options, launch_arguments, ollama_request};
use crate::{Benchmark, Message, Role};

/// Tokens the benchmark asks the model to generate.
pub const GENERATED_TOKENS: u32 = 128;
/// Earlier runs shown with a new one.
pub const PREVIOUS_RUNS: usize = 5;
/// Numbered lines of the benchmark prompt, about 900 tokens.
const PROMPT_LINES: u32 = 60;

/// The benchmark request. `nonce` starts the prompt so the runtime cannot
/// reuse a cached prompt from an earlier run.
pub fn messages(nonce: u64) -> Vec<Message> {
  let mut prompt = format!("Benchmark run {nonce}.\n");
  for line in 1..=PROMPT_LINES {
    prompt.push_str(&format!(
      "Line {line}: the quick brown fox jumps over the lazy dog near the river bank.\n"
    ));
  }
  prompt.push_str("Count from 1 to 500 in words, separated by commas, without any other text.");
  vec![Message::new(Role::User, prompt)]
}

/// `base` with a fixed reply length and deterministic sampling, so runs
/// with the same launch settings compare.
pub fn options(base: &Options) -> Options {
  let mut options = base.clone();
  options.sampling.max_tokens = Some(GENERATED_TOKENS);
  options.sampling.temperature = Some(0.0);
  options.sampling.seed = Some(1);
  options
}

/// What the measured speed depends on: the `llama-server` launch flags of
/// a GGUF model, or the Ollama options.
pub fn settings(options: &Options, gguf: bool) -> String {
  if gguf {
    launch_arguments(options).join(" ")
  } else {
    serde_json::Value::Object(ollama_request(options).0).to_string()
  }
}

/// The measurement of one run.
pub fn result(settings: String, metrics: &Metrics, created: i64) -> Benchmark {
  let count = |tokens: Option<u64>| tokens.and_then(|tokens| i64::try_from(tokens).ok());
  Benchmark {
    settings,
    prompt_tokens: count(metrics.prompt_tokens),
    prompt_rate: metrics.prompt_tokens_per_second,
    output_tokens: count(metrics.output_tokens),
    output_rate: metrics.output_tokens_per_second,
    created,
  }
}

/// A rate as text, or a dash when the runtime did not report it.
pub fn rate(value: Option<f64>) -> String {
  value.map_or_else(|| "—".to_owned(), |rate| format!("{rate:.1}"))
}

/// How `new` compares with `old` in percent, when both rates are known.
pub fn change(new: Option<f64>, old: Option<f64>) -> Option<String> {
  let (new, old) = (new?, old?);
  (old > 0.0).then(|| format!("{:+.0}%", (new - old) / old * 100.0))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn each_run_starts_with_its_own_nonce() {
    let first = messages(1);
    let second = messages(2);
    assert!(first[0].content.starts_with("Benchmark run 1.\n"));
    assert_ne!(first, second);
    assert!(first[0].content.len() > 4000);
  }

  #[test]
  fn sampling_is_fixed_and_launch_settings_kept() {
    let mut base = Options::default();
    base.launch.threads = Some(6);
    base.sampling.temperature = Some(0.9);
    let options = options(&base);
    assert_eq!(options.sampling.max_tokens, Some(GENERATED_TOKENS));
    assert_eq!(options.sampling.temperature, Some(0.0));
    assert_eq!(options.launch, base.launch);
    assert!(settings(&options, true).contains("-t 6"));
  }

  #[test]
  fn changes_compare_known_rates() {
    assert_eq!(change(Some(110.0), Some(100.0)).as_deref(), Some("+10%"));
    assert_eq!(change(Some(50.0), Some(100.0)).as_deref(), Some("-50%"));
    assert_eq!(change(None, Some(100.0)), None);
    assert_eq!(change(Some(1.0), Some(0.0)), None);
    assert_eq!(rate(None), "—");
    assert_eq!(rate(Some(12.345)), "12.3");
  }
}
