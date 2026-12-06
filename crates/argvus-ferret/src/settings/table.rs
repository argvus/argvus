//! The single mapping between Ferret settings, `llama-server` flags,
//! `/v1/chat/completions` fields and Ollama options.

use serde_json::Value;

use super::{Backend, SettingsError};

/// Settings group; also the key of the group in the stored object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
  /// `llama-server` flags; changing one restarts the runtime.
  Launch,
  /// Per-request values shared by both runtimes.
  Sampling,
  /// How much the model reasons; sent to both runtimes in their own form.
  Reasoning,
  /// Ollama-only request values.
  Ollama,
  /// Plan and Build behavior; never sent to a runtime.
  Agent,
  /// What Build commands may do; global only.
  Shell,
}

impl Group {
  pub fn key(self) -> &'static str {
    match self {
      Self::Launch => "launch",
      Self::Sampling => "sampling",
      Self::Reasoning => "reasoning",
      Self::Ollama => "ollama",
      Self::Agent => "agent",
      Self::Shell => "shell",
    }
  }

  /// The values protect the system, so a model cannot override them.
  pub fn global_only(self) -> bool {
    self == Self::Shell
  }
}

/// Accepted values of a parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
  Integer {
    min: i64,
    max: i64,
  },
  Float {
    min: f64,
    max: f64,
  },
  Choice(&'static [&'static str]),
  /// A layer count, `auto` or `all`.
  GpuLayers,
  /// `none` or a comma-separated list of device names.
  Device,
  /// An Ollama duration such as `5m`, `1h`, `0` or `-1`.
  Duration,
  /// Additional `llama-server` arguments separated by spaces.
  Arguments,
  /// Entries separated by commas, such as commands or paths.
  List,
}

/// Where an Ollama value goes in the `/api/chat` request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OllamaField {
  /// Inside the `options` object.
  Option(&'static str),
  /// At the top level of the request.
  Top(&'static str),
}

/// One row of the mapping table.
#[derive(Debug, PartialEq)]
pub struct Parameter {
  /// Long name; also the field name inside its group.
  pub name: &'static str,
  pub group: Group,
  /// Translation key of the readable name.
  pub label: &'static str,
  /// `llama-server` flags. The first one is used in generated commands.
  pub flags: &'static [&'static str],
  /// Field of the `/v1/chat/completions` request.
  pub request: Option<&'static str>,
  /// Field of the Ollama `/api/chat` request.
  pub ollama: Option<OllamaField>,
  /// For Ollama values: the launch setting whose flags select this value
  /// when the active model runs on Ollama (`-c` means `num_ctx` there).
  pub flag_alias: Option<&'static str>,
  pub kind: Kind,
}

impl Parameter {
  /// True when Ferret uses this value with the runtime serving `backend`.
  pub fn applies_to(&self, backend: Backend) -> bool {
    match backend {
      _ if matches!(self.group, Group::Reasoning | Group::Agent | Group::Shell) => true,
      Backend::LlamaServer => self.group == Group::Launch || self.request.is_some(),
      Backend::Ollama => self.ollama.is_some(),
    }
  }

  /// The flag and value shown beside the setting, such as `-ngl 4`.
  pub fn flag_text(&self, value: Option<&Value>) -> String {
    let Some(flag) = self.flags.first() else {
      return value.map(super::display).unwrap_or_default();
    };
    match value {
      Some(value) => format!("{flag} {}", super::display(value)),
      None => (*flag).to_owned(),
    }
  }
}

const SWITCH: &[&str] = &["on", "off", "auto"];
const CACHE_TYPES: &[&str] = &[
  "f32", "f16", "bf16", "f8_e4m3", "q8_0", "q4_0", "q4_1", "iq4_nl", "q5_0", "q5_1",
];
const LOAD_MODES: &[&str] = &["auto", "none", "mmap", "mlock", "mmap+mlock", "dio"];
const COUNT: Kind = Kind::Integer {
  min: 1,
  max: 1 << 20,
};
const CONTEXT: Kind = Kind::Integer {
  min: 256,
  max: 1 << 22,
};
const PROBABILITY: Kind = Kind::Float { min: 0.0, max: 1.0 };
const PENALTY: Kind = Kind::Float {
  min: -2.0,
  max: 2.0,
};

macro_rules! row {
  ($name:literal, $group:ident, $flags:expr, $request:expr, $ollama:expr, $alias:expr, $kind:expr) => {
    Parameter {
      name: $name,
      group: Group::$group,
      label: concat!("param_", $name),
      flags: $flags,
      request: $request,
      ollama: $ollama,
      flag_alias: $alias,
      kind: $kind,
    }
  };
}

use OllamaField::{Option as Opt, Top};

/// Every setting, in the order of the settings screen.
pub static PARAMETERS: &[Parameter] = &[
  row!(
    "device",
    Launch,
    &["--device", "-dev"],
    None,
    None,
    None,
    Kind::Device
  ),
  row!(
    "gpu_layers",
    Launch,
    &["-ngl", "--gpu-layers", "--n-gpu-layers"],
    None,
    None,
    None,
    Kind::GpuLayers
  ),
  row!(
    "threads",
    Launch,
    &["-t", "--threads"],
    None,
    None,
    None,
    COUNT
  ),
  row!(
    "threads_batch",
    Launch,
    &["-tb", "--threads-batch"],
    None,
    None,
    None,
    COUNT
  ),
  row!(
    "context",
    Launch,
    &["-c", "--ctx-size"],
    None,
    None,
    None,
    CONTEXT
  ),
  row!(
    "batch",
    Launch,
    &["-b", "--batch-size"],
    None,
    None,
    None,
    COUNT
  ),
  row!(
    "ubatch",
    Launch,
    &["-ub", "--ubatch-size"],
    None,
    None,
    None,
    COUNT
  ),
  row!(
    "flash_attn",
    Launch,
    &["-fa", "--flash-attn"],
    None,
    None,
    None,
    Kind::Choice(SWITCH)
  ),
  row!(
    "cache_type_k",
    Launch,
    &["-ctk", "--cache-type-k"],
    None,
    None,
    None,
    Kind::Choice(CACHE_TYPES)
  ),
  row!(
    "cache_type_v",
    Launch,
    &["-ctv", "--cache-type-v"],
    None,
    None,
    None,
    Kind::Choice(CACHE_TYPES)
  ),
  row!(
    "load_mode",
    Launch,
    &["-lm", "--load-mode"],
    None,
    None,
    None,
    Kind::Choice(LOAD_MODES)
  ),
  row!("extra_args", Launch, &[], None, None, None, Kind::Arguments),
  row!(
    "temperature",
    Sampling,
    &["--temp", "--temperature"],
    Some("temperature"),
    Some(Opt("temperature")),
    None,
    Kind::Float { min: 0.0, max: 5.0 }
  ),
  row!(
    "top_k",
    Sampling,
    &["--top-k"],
    Some("top_k"),
    Some(Opt("top_k")),
    None,
    Kind::Integer {
      min: 0,
      max: 100_000
    }
  ),
  row!(
    "top_p",
    Sampling,
    &["--top-p"],
    Some("top_p"),
    Some(Opt("top_p")),
    None,
    PROBABILITY
  ),
  row!(
    "min_p",
    Sampling,
    &["--min-p"],
    Some("min_p"),
    Some(Opt("min_p")),
    None,
    PROBABILITY
  ),
  row!(
    "typical_p",
    Sampling,
    &["--typical", "--typical-p"],
    Some("typical_p"),
    Some(Opt("typical_p")),
    None,
    PROBABILITY
  ),
  row!(
    "repeat_penalty",
    Sampling,
    &["--repeat-penalty"],
    Some("repeat_penalty"),
    Some(Opt("repeat_penalty")),
    None,
    Kind::Float { min: 0.0, max: 5.0 }
  ),
  row!(
    "repeat_last_n",
    Sampling,
    &["--repeat-last-n"],
    Some("repeat_last_n"),
    Some(Opt("repeat_last_n")),
    None,
    Kind::Integer {
      min: -1,
      max: 1 << 20
    }
  ),
  row!(
    "presence_penalty",
    Sampling,
    &["--presence-penalty"],
    Some("presence_penalty"),
    Some(Opt("presence_penalty")),
    None,
    PENALTY
  ),
  row!(
    "frequency_penalty",
    Sampling,
    &["--frequency-penalty"],
    Some("frequency_penalty"),
    Some(Opt("frequency_penalty")),
    None,
    PENALTY
  ),
  row!(
    "seed",
    Sampling,
    &["-s", "--seed"],
    Some("seed"),
    Some(Opt("seed")),
    None,
    Kind::Integer {
      min: 0,
      max: u32::MAX as i64
    }
  ),
  row!(
    "max_tokens",
    Sampling,
    &["-n", "--n-predict", "--predict"],
    Some("max_tokens"),
    Some(Opt("num_predict")),
    None,
    COUNT
  ),
  row!(
    "effort",
    Reasoning,
    &[],
    None,
    None,
    None,
    Kind::Choice(&["off", "on", "low", "medium", "high"])
  ),
  row!(
    "num_ctx",
    Ollama,
    &[],
    None,
    Some(Opt("num_ctx")),
    Some("context"),
    CONTEXT
  ),
  row!(
    "num_gpu",
    Ollama,
    &[],
    None,
    Some(Opt("num_gpu")),
    Some("gpu_layers"),
    Kind::Integer {
      min: -1,
      max: 100_000
    }
  ),
  row!(
    "num_thread",
    Ollama,
    &[],
    None,
    Some(Opt("num_thread")),
    Some("threads"),
    COUNT
  ),
  row!(
    "num_batch",
    Ollama,
    &[],
    None,
    Some(Opt("num_batch")),
    Some("batch"),
    COUNT
  ),
  row!(
    "keep_alive",
    Ollama,
    &[],
    None,
    Some(Top("keep_alive")),
    None,
    Kind::Duration
  ),
  row!(
    "max_steps",
    Agent,
    &[],
    None,
    None,
    None,
    Kind::Integer { min: 1, max: 1024 }
  ),
  row!("shell_allow", Shell, &[], None, None, None, Kind::List),
  row!("ro_binds", Shell, &[], None, None, None, Kind::List),
];

/// Look up a parameter by long name.
///
/// # Panics
///
/// Panics when `name` is not in [`PARAMETERS`]; callers pass literals.
pub fn parameter(name: &str) -> &'static Parameter {
  PARAMETERS
    .iter()
    .find(|parameter| parameter.name == name)
    .unwrap_or_else(|| panic!("unknown Ferret setting {name}"))
}

/// Resolve a `/set` key: a long name, or a `llama-server` flag. With an
/// Ollama model, flags of launch settings select the matching Ollama value.
pub fn find(key: &str, backend: Backend) -> Option<&'static Parameter> {
  // `think` was the Ollama-only setting that `effort` replaced.
  let key = if matches!(key, "reasoning" | "think") {
    "effort"
  } else {
    key
  };
  if let Some(parameter) = PARAMETERS.iter().find(|parameter| parameter.name == key) {
    return Some(parameter);
  }
  let parameter = PARAMETERS
    .iter()
    .find(|parameter| parameter.flags.contains(&key))?;
  if backend == Backend::Ollama
    && let Some(alias) = PARAMETERS
      .iter()
      .find(|candidate| candidate.flag_alias == Some(parameter.name))
  {
    return Some(alias);
  }
  Some(parameter)
}

impl Kind {
  /// Parse and validate text typed by the user into the stored JSON value.
  pub fn parse(self, name: &str, text: &str) -> Result<Value, SettingsError> {
    let text = text.trim();
    let invalid = || SettingsError::InvalidValue {
      name: name.to_owned(),
      expected: self.expected(),
    };
    match self {
      Self::Integer { min, max } => text
        .parse::<i64>()
        .ok()
        .filter(|value| (min..=max).contains(value))
        .map(Value::from)
        .ok_or_else(invalid),
      Self::Float { min, max } => text
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite() && (min..=max).contains(value))
        .map(Value::from)
        .ok_or_else(invalid),
      Self::Choice(choices) => choices
        .contains(&text)
        .then(|| Value::from(text))
        .ok_or_else(invalid),
      Self::GpuLayers => match text {
        "auto" | "all" => Ok(Value::from(text)),
        _ => text.parse::<u32>().map(Value::from).map_err(|_| invalid()),
      },
      Self::Device => {
        let valid = text == "none"
          || (!text.is_empty()
            && text.split(',').all(|device| {
              !device.is_empty()
                && !device.starts_with('-')
                && device
                  .bytes()
                  .all(|byte| byte.is_ascii_alphanumeric() || b"_.:-".contains(&byte))
            }));
        valid.then(|| Value::from(text)).ok_or_else(invalid)
      }
      Self::Duration => valid_duration(text)
        .then(|| Value::from(text))
        .ok_or_else(invalid),
      Self::Arguments => {
        let arguments: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
        if arguments.is_empty() {
          return Err(invalid());
        }
        super::check_extra_args(&arguments)?;
        Ok(Value::from(arguments))
      }
      Self::List => {
        let entries: Vec<String> = text
          .split(',')
          .map(|entry| entry.split_whitespace().collect::<Vec<_>>().join(" "))
          .filter(|entry| !entry.is_empty())
          .collect();
        if entries.is_empty() || text.chars().any(char::is_control) {
          return Err(invalid());
        }
        Ok(Value::from(entries))
      }
    }
  }

  /// The text that edits `value` and that [`Kind::parse`] reads back.
  pub fn text(self, value: &Value) -> String {
    match (self, value) {
      (Self::List, Value::Array(entries)) => entries
        .iter()
        .map(super::display)
        .collect::<Vec<_>>()
        .join(", "),
      _ => super::display(value),
    }
  }

  /// Short description of the accepted values, for error messages.
  pub fn expected(self) -> String {
    match self {
      Self::Integer { min, max } => format!("{min}–{max}"),
      Self::Float { min, max } => format!("{min}–{max}"),
      Self::Choice(choices) => choices.join(" | "),
      Self::GpuLayers => "N | auto | all".into(),
      Self::Device => "none | Vulkan0,…".into(),
      Self::Duration => "5m | 1h | 0 | -1".into(),
      Self::Arguments => "--flag value …".into(),
      Self::List => "a, b, …".into(),
    }
  }
}

fn valid_duration(text: &str) -> bool {
  let number = text.strip_prefix('-').unwrap_or(text);
  let digits = number.trim_end_matches(|character: char| character.is_ascii_alphabetic());
  let unit = &number[digits.len()..];
  !digits.is_empty()
    && digits.parse::<f64>().is_ok_and(f64::is_finite)
    && matches!(unit, "" | "ms" | "s" | "m" | "h")
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::settings::Options;
  use serde_json::json;

  fn sample(kind: Kind) -> &'static str {
    match kind {
      Kind::Integer { .. } => "300",
      Kind::Float { .. } => "0.5",
      Kind::Choice(choices) => choices[0],
      Kind::GpuLayers => "7",
      Kind::Device => "Vulkan0",
      Kind::Duration => "10m",
      Kind::Arguments => "--no-repack",
      Kind::List => "cargo check, git status",
    }
  }

  #[test]
  fn names_flags_and_labels_are_unique() {
    let mut seen = std::collections::HashSet::new();
    for parameter in PARAMETERS {
      assert!(seen.insert(parameter.name), "{}", parameter.name);
      assert!(seen.insert(parameter.label), "{}", parameter.label);
      for flag in parameter.flags {
        assert!(flag.starts_with('-'), "{flag}");
        assert!(seen.insert(flag), "{flag}");
      }
    }
  }

  #[test]
  fn every_setting_reaches_a_runtime_and_round_trips() {
    for parameter in PARAMETERS {
      assert!(
        parameter.applies_to(Backend::LlamaServer) || parameter.applies_to(Backend::Ollama),
        "{}",
        parameter.name
      );
      match parameter.group {
        Group::Launch => assert!(parameter.ollama.is_none() && parameter.request.is_none()),
        Group::Sampling => assert!(
          !parameter.flags.is_empty() && parameter.request.is_some() && parameter.ollama.is_some()
        ),
        Group::Ollama => assert!(parameter.flags.is_empty() && parameter.ollama.is_some()),
        Group::Reasoning | Group::Agent | Group::Shell => assert!(
          parameter.flags.is_empty() && parameter.request.is_none() && parameter.ollama.is_none()
        ),
      }
      if let Some(alias) = parameter.flag_alias {
        assert_eq!(super::parameter(alias).group, Group::Launch);
      }
      let value = parameter
        .kind
        .parse(parameter.name, sample(parameter.kind))
        .unwrap();
      let mut options = Options::default();
      options.set(parameter, Some(value.clone()));
      assert_eq!(options.get(parameter), Some(value), "{}", parameter.name);
      options.set(parameter, None);
      assert!(options.is_empty(), "{}", parameter.name);
    }
  }

  #[test]
  fn flags_resolve_to_the_active_runtime() {
    assert_eq!(find("-c", Backend::LlamaServer).unwrap().name, "context");
    assert_eq!(find("-c", Backend::Ollama).unwrap().name, "num_ctx");
    assert_eq!(find("-ngl", Backend::Ollama).unwrap().name, "num_gpu");
    assert_eq!(find("--temp", Backend::Ollama).unwrap().name, "temperature");
    assert_eq!(find("context", Backend::Ollama).unwrap().name, "context");
    assert_eq!(
      find("num_ctx", Backend::LlamaServer).unwrap().name,
      "num_ctx"
    );
    assert!(find("--host", Backend::LlamaServer).is_none());
  }

  #[test]
  fn values_are_checked_against_their_kind() {
    let layers = parameter("gpu_layers").kind;
    assert_eq!(layers.parse("gpu_layers", "all").unwrap(), json!("all"));
    assert_eq!(layers.parse("gpu_layers", "12").unwrap(), json!(12));
    assert!(layers.parse("gpu_layers", "-1").is_err());
    let temperature = parameter("temperature").kind;
    assert_eq!(temperature.parse("temperature", "0.7").unwrap(), json!(0.7));
    assert!(temperature.parse("temperature", "NaN").is_err());
    assert!(parameter("top_p").kind.parse("top_p", "1.5").is_err());
    assert!(parameter("context").kind.parse("context", "0").is_err());
    let device = parameter("device").kind;
    assert!(device.parse("device", "Vulkan0,CUDA1").is_ok());
    assert!(device.parse("device", "--host").is_err());
    assert!(device.parse("device", "a b").is_err());
    let duration = parameter("keep_alive").kind;
    for valid in ["5m", "-1", "0", "1.5h", "300ms"] {
      assert!(duration.parse("keep_alive", valid).is_ok(), "{valid}");
    }
    for invalid in ["", "m", "5d", "five"] {
      assert!(duration.parse("keep_alive", invalid).is_err(), "{invalid}");
    }
    assert!(
      parameter("flash_attn")
        .kind
        .parse("flash_attn", "maybe")
        .is_err()
    );
    let list = Kind::List;
    let value = list
      .parse("shell_allow", " cargo   test ,, git status,")
      .unwrap();
    assert_eq!(value, json!(["cargo test", "git status"]));
    assert_eq!(list.text(&value), "cargo test, git status");
    assert_eq!(
      list.parse("shell_allow", &list.text(&value)).unwrap(),
      value
    );
    for invalid in [" , ", "a\u{7}b"] {
      assert!(list.parse("shell_allow", invalid).is_err(), "{invalid:?}");
    }
  }
}
