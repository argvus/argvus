//! Inference settings that are sent to a runtime only when the user set them.
//!
//! Every field is optional. `None` means "leave the flag or request field out"
//! so the runtime or the model (an Ollama Modelfile, llama.cpp defaults)
//! decides. The context size is the exception: it always has an explicit
//! value, because the training context of a model can exhaust the memory.

mod assign;
mod command;
mod table;

pub use assign::{Assignment, SetCommand, parse_set};
pub use command::{
  check_extra_args, equivalent_command, launch_arguments, ollama_request, request_fields,
};
pub use table::{Group, Kind, PARAMETERS, Parameter, find, parameter};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Context size sent when neither the user nor a model override set one.
pub const DEFAULT_CONTEXT: u32 = 4096;

/// Context size of Plan and Build turns when no layer sets one. Their
/// requests also carry the agent instructions, the tool declarations and
/// the tool results, which do not fit well in `DEFAULT_CONTEXT`.
pub const AGENT_CONTEXT: u32 = 8192;

/// Model steps a Plan or Build turn may take unless `max_steps` is set.
pub const DEFAULT_MAX_STEPS: u32 = 16;

/// Format version stored beside the settings in the configuration.
const STORED_VERSION: u64 = 2;

/// Runtime that serves the selected model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
  LlamaServer,
  Ollama,
}

/// Number of layers offloaded to the GPU: a count, `auto` or `all`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GpuLayers {
  Count(u32),
  Keyword(LayerKeyword),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LayerKeyword {
  Auto,
  All,
}

/// `llama-server` flags that need a process restart.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LaunchOptions {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub device: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub gpu_layers: Option<GpuLayers>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub threads: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub threads_batch: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub context: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub batch: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub ubatch: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub flash_attn: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub cache_type_k: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub cache_type_v: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub load_mode: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub extra_args: Option<Vec<String>>,
}

/// Per-request sampling values shared by both runtimes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SamplingOptions {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub temperature: Option<f64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub top_k: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub top_p: Option<f64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub min_p: Option<f64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub typical_p: Option<f64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub repeat_penalty: Option<f64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub repeat_last_n: Option<i32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub presence_penalty: Option<f64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub frequency_penalty: Option<f64>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub seed: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub max_tokens: Option<u32>,
}

/// Ollama request options that have no `llama-server` equivalent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OllamaOptions {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub num_ctx: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub num_gpu: Option<i32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub num_thread: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub num_batch: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub keep_alive: Option<String>,
  /// `on` or `off`, stored before `reasoning.effort` replaced it. It is
  /// read to convert it and never written back.
  #[serde(skip_serializing)]
  pub think: Option<String>,
}

/// How much the model reasons; each runtime receives it in its own form
/// (see [`crate::reasoning`]).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReasoningOptions {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub effort: Option<String>,
}

/// Plan and Build settings; they never reach a runtime.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentOptions {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub max_steps: Option<u32>,
}

/// What Build commands may do. Only the global layer sets these; the
/// frontend stores them apart from the inference settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShellOptions {
  /// Commands that run without asking in the sandbox: in Auto even with
  /// network, in Read-only even though they would otherwise ask.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub shell_allow: Option<Vec<String>>,
  /// Host directories mounted read-only in the sandbox, such as toolchains.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub ro_binds: Option<Vec<String>>,
}

/// One settings layer: the global settings or the overrides of one model.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
  pub launch: LaunchOptions,
  pub sampling: SamplingOptions,
  pub reasoning: ReasoningOptions,
  pub ollama: OllamaOptions,
  pub agent: AgentOptions,
  pub shell: ShellOptions,
}

/// Where the effective value of a parameter comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
  /// Neither layer sets it: the runtime or the model decides.
  Runtime,
  /// Not set by the user; Ferret sends its own explicit default.
  Ferret,
  Global,
  Model,
}

/// Why a value or a stored configuration was rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsError {
  /// The name matches no parameter.
  UnknownKey(String),
  /// The value does not fit the parameter. `expected` describes the accepted values.
  InvalidValue { name: String, expected: String },
  /// An extra argument is reserved by Ferret or opens the network.
  DeniedArgument(String),
  /// An extra argument duplicates a dedicated setting.
  ManagedArgument { argument: String, setting: String },
  /// The reply limit does not leave room for the prompt.
  MaxTokensExceedContext,
}

impl std::fmt::Display for SettingsError {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::UnknownKey(name) => write!(formatter, "Unknown setting: {name}"),
      Self::InvalidValue { name, expected } => {
        write!(formatter, "Invalid value for {name}: expected {expected}")
      }
      Self::DeniedArgument(argument) => write!(formatter, "Argument not allowed: {argument}"),
      Self::ManagedArgument { argument, setting } => {
        write!(formatter, "Use the {setting} setting instead of {argument}")
      }
      Self::MaxTokensExceedContext => formatter.write_str("max_tokens must be below the context"),
    }
  }
}

impl std::error::Error for SettingsError {}

impl Options {
  /// Read the stored global settings, converting the flat format used before
  /// version 2. The flag tells the caller to store the converted value.
  pub fn from_stored(value: Value) -> Result<(Self, bool), serde_json::Error> {
    if value.get("version").is_some() {
      let mut value = value;
      if let Some(object) = value.as_object_mut() {
        object.remove("version");
      }
      let mut options: Self = serde_json::from_value(value)?;
      let converted = options.adopt_legacy_think();
      return Ok((options, converted));
    }
    let legacy: Legacy = serde_json::from_value(value)?;
    Ok((legacy.convert(), true))
  }

  /// Move an `ollama.think` stored by an older version into
  /// `reasoning.effort`; true when there was one to move.
  pub fn adopt_legacy_think(&mut self) -> bool {
    let Some(think) = self.ollama.think.take() else {
      return false;
    };
    if self.reasoning.effort.is_none() && crate::reasoning::Effort::parse(&think).is_some() {
      self.reasoning.effort = Some(think);
    }
    true
  }

  /// The reasoning effort set in this layer.
  pub fn effort(&self) -> Option<crate::reasoning::Effort> {
    self
      .reasoning
      .effort
      .as_deref()
      .and_then(crate::reasoning::Effort::parse)
  }

  /// The value stored in the configuration, tagged with its format version.
  pub fn to_stored(&self) -> Value {
    let mut value = self.to_value();
    value["version"] = Value::from(STORED_VERSION);
    value
  }

  /// Field-wise overlay: a value set in `over` replaces the value of `self`.
  pub fn overlay(&self, over: &Self) -> Self {
    let mut merged = self.to_value();
    for (group, fields) in over.to_value().as_object().into_iter().flatten() {
      for (key, value) in fields.as_object().into_iter().flatten() {
        merged[group][key] = value.clone();
      }
    }
    serde_json::from_value(merged).unwrap_or_else(|_| self.clone())
  }

  /// True when no parameter is set.
  pub fn is_empty(&self) -> bool {
    self == &Self::default()
  }

  /// Context size passed to `llama-server` with `-c`.
  pub fn context(&self) -> u32 {
    self.launch.context.unwrap_or(DEFAULT_CONTEXT)
  }

  /// Context size sent to Ollama as `num_ctx`.
  pub fn num_ctx(&self) -> u32 {
    self.ollama.num_ctx.unwrap_or(DEFAULT_CONTEXT)
  }

  /// Context size of the runtime that serves `backend`.
  pub fn context_for(&self, backend: Backend) -> u32 {
    match backend {
      Backend::LlamaServer => self.context(),
      Backend::Ollama => self.num_ctx(),
    }
  }

  /// The options of a Plan or Build turn: a context no layer set becomes
  /// `AGENT_CONTEXT`. A value the user chose, smaller or larger, is kept.
  #[must_use]
  pub fn for_agent(mut self) -> Self {
    self.launch.context.get_or_insert(AGENT_CONTEXT);
    self.ollama.num_ctx.get_or_insert(AGENT_CONTEXT);
    self
  }

  /// Model steps a Plan or Build turn may take.
  pub fn max_steps(&self) -> u32 {
    self.agent.max_steps.unwrap_or(DEFAULT_MAX_STEPS)
  }

  /// The value Ferret uses for `parameter` when no layer sets it, for the
  /// parameters that have one.
  pub fn ferret_default(parameter: &Parameter) -> Option<Value> {
    match parameter.name {
      "context" | "num_ctx" => Some(Value::from(DEFAULT_CONTEXT)),
      "max_steps" => Some(Value::from(DEFAULT_MAX_STEPS)),
      _ => None,
    }
  }

  /// The stored value of one parameter, `None` when it is not set.
  pub fn get(&self, parameter: &Parameter) -> Option<Value> {
    self
      .to_value()
      .get(parameter.group.key())
      .and_then(|group| group.get(parameter.name))
      .cloned()
  }

  /// Set or clear one parameter. The value must come from [`Kind::parse`].
  pub fn set(&mut self, parameter: &Parameter, value: Option<Value>) {
    let mut stored = self.to_value();
    let group = &mut stored[parameter.group.key()];
    if !group.is_object() {
      *group = Value::Object(Map::new());
    }
    if let Some(fields) = group.as_object_mut() {
      match value {
        Some(value) => fields.insert(parameter.name.to_owned(), value),
        None => fields.remove(parameter.name),
      };
    }
    if let Ok(updated) = serde_json::from_value(stored) {
      *self = updated;
    }
  }

  /// Check every stored value against the table and the combined limits.
  pub fn validate(&self) -> Result<(), SettingsError> {
    for parameter in PARAMETERS {
      if let Some(value) = self.get(parameter) {
        parameter
          .kind
          .parse(parameter.name, &parameter.kind.text(&value))?;
      }
    }
    if let Some(arguments) = &self.launch.extra_args {
      check_extra_args(arguments)?;
    }
    if let Some(limit) = self.sampling.max_tokens
      && (limit >= self.context() || self.ollama.num_ctx.is_some_and(|context| limit >= context))
    {
      return Err(SettingsError::MaxTokensExceedContext);
    }
    Ok(())
  }

  fn to_value(&self) -> Value {
    serde_json::to_value(self).unwrap_or_else(|_| Value::Object(Map::new()))
  }
}

/// Resolve the effective settings for a model and report value sources.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layers {
  pub global: Options,
  pub model: Options,
}

impl Layers {
  pub fn effective(&self) -> Options {
    self.global.overlay(&self.model)
  }

  pub fn source(&self, parameter: &Parameter) -> Source {
    if self.model.get(parameter).is_some() {
      Source::Model
    } else if self.global.get(parameter).is_some() {
      Source::Global
    } else if Options::ferret_default(parameter).is_some() {
      Source::Ferret
    } else {
      Source::Runtime
    }
  }
}

/// Text form of a stored value, used for flags and the settings screen.
pub fn display(value: &Value) -> String {
  match value {
    Value::String(text) => text.clone(),
    Value::Array(items) => items.iter().map(display).collect::<Vec<_>>().join(" "),
    other => other.to_string(),
  }
}

/// The flat settings stored before version 2.
#[derive(Deserialize)]
#[serde(default)]
struct Legacy {
  device: String,
  gpu_layers: u32,
  threads: u32,
  context: u32,
  temperature: f64,
  max_tokens: u32,
  top_p: f64,
  top_k: u32,
  repeat_penalty: f64,
  seed: Option<u32>,
}

impl Default for Legacy {
  fn default() -> Self {
    Self {
      device: "none".into(),
      gpu_layers: 0,
      threads: 4,
      context: 2048,
      temperature: 0.7,
      max_tokens: 512,
      top_p: 0.95,
      top_k: 40,
      repeat_penalty: 1.1,
      seed: None,
    }
  }
}

impl Legacy {
  /// Values equal to the old defaults were never chosen by the user and
  /// become `None`. The context is always kept. The old format applied the
  /// same values to both runtimes, so shared fields fill both groups.
  fn convert(self) -> Options {
    let old = Self::default();
    let changed = |value: u32, default: u32| (value != default).then_some(value);
    let float = |value: f64, default: f64| {
      // The old fields were f32; compare at that precision and drop its noise.
      let value = value as f32;
      (value != default as f32).then(|| value.to_string().parse().unwrap_or(f64::from(value)))
    };
    let threads = changed(self.threads, old.threads);
    let gpu_layers = changed(self.gpu_layers, old.gpu_layers);
    Options {
      launch: LaunchOptions {
        device: (self.device != old.device).then_some(self.device),
        gpu_layers: gpu_layers.map(GpuLayers::Count),
        threads,
        context: Some(self.context),
        ..LaunchOptions::default()
      },
      sampling: SamplingOptions {
        temperature: float(self.temperature, old.temperature),
        top_k: changed(self.top_k, old.top_k),
        top_p: float(self.top_p, old.top_p),
        repeat_penalty: float(self.repeat_penalty, old.repeat_penalty),
        seed: self.seed,
        max_tokens: changed(self.max_tokens, old.max_tokens),
        ..SamplingOptions::default()
      },
      reasoning: ReasoningOptions::default(),
      ollama: OllamaOptions {
        num_ctx: Some(self.context),
        num_gpu: gpu_layers.and_then(|layers| i32::try_from(layers).ok()),
        num_thread: threads,
        ..OllamaOptions::default()
      },
      agent: AgentOptions::default(),
      shell: ShellOptions::default(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  #[test]
  fn unset_values_are_not_stored() {
    assert_eq!(
      Options::default().to_stored(),
      json!({"version": 2, "launch": {}, "sampling": {}, "reasoning": {}, "ollama": {}, "agent": {}, "shell": {}})
    );
    assert_eq!(Options::default().max_steps(), DEFAULT_MAX_STEPS);
    let (options, migrated) = Options::from_stored(Options::default().to_stored()).unwrap();
    assert!(!migrated);
    assert!(options.is_empty());
    assert_eq!(options.context(), DEFAULT_CONTEXT);
  }

  #[test]
  fn agent_turns_raise_only_an_unset_context() {
    let agent = Options::default().for_agent();
    assert_eq!(agent.context_for(Backend::LlamaServer), AGENT_CONTEXT);
    assert_eq!(agent.context_for(Backend::Ollama), AGENT_CONTEXT);
    let mut chosen = Options::default();
    chosen.launch.context = Some(2048);
    chosen.ollama.num_ctx = Some(16384);
    let agent = chosen.clone().for_agent();
    assert_eq!(agent.context(), 2048);
    assert_eq!(agent.num_ctx(), 16384);
    assert_eq!(Options::default().context(), DEFAULT_CONTEXT);
  }

  #[test]
  fn legacy_defaults_become_unset_except_the_context() {
    let (options, migrated) = Options::from_stored(json!({
      "device": "none", "gpu_layers": 0, "threads": 4, "context": 2048,
      "temperature": 0.699999988079071, "max_tokens": 512, "top_p": 0.95,
      "top_k": 40, "repeat_penalty": 1.1, "seed": null
    }))
    .unwrap();
    assert!(migrated);
    let expected = Options {
      launch: LaunchOptions {
        context: Some(2048),
        ..LaunchOptions::default()
      },
      ollama: OllamaOptions {
        num_ctx: Some(2048),
        ..OllamaOptions::default()
      },
      ..Options::default()
    };
    assert_eq!(options, expected);
  }

  #[test]
  fn legacy_choices_are_preserved_for_both_runtimes() {
    // The documented `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` example.
    let (options, _) = Options::from_stored(json!({
      "device": "Vulkan0", "gpu_layers": 3, "threads": 6, "context": 8192,
      "temperature": 0.2, "max_tokens": 1024, "top_p": 0.9, "top_k": 20,
      "repeat_penalty": 1.0, "seed": 7
    }))
    .unwrap();
    assert_eq!(options.launch.device.as_deref(), Some("Vulkan0"));
    assert_eq!(options.launch.gpu_layers, Some(GpuLayers::Count(3)));
    assert_eq!(options.launch.threads, Some(6));
    assert_eq!(options.context(), 8192);
    assert_eq!(options.ollama.num_ctx, Some(8192));
    assert_eq!(options.ollama.num_gpu, Some(3));
    assert_eq!(options.ollama.num_thread, Some(6));
    assert_eq!(options.sampling.temperature, Some(0.2));
    assert_eq!(options.sampling.top_p, Some(0.9));
    assert_eq!(options.sampling.top_k, Some(20));
    assert_eq!(options.sampling.repeat_penalty, Some(1.0));
    assert_eq!(options.sampling.seed, Some(7));
    assert_eq!(options.sampling.max_tokens, Some(1024));
    let stored = options.to_stored();
    assert_eq!(stored["sampling"]["temperature"], json!(0.2));
    assert_eq!(Options::from_stored(stored).unwrap(), (options, false));
  }

  #[test]
  fn empty_legacy_object_keeps_the_old_context() {
    let (options, migrated) = Options::from_stored(json!({})).unwrap();
    assert!(migrated);
    assert_eq!(options.context(), 2048);
  }

  #[test]
  fn model_overrides_take_precedence_over_global_values() {
    let mut layers = Layers::default();
    let threads = parameter("threads");
    let temperature = parameter("temperature");
    let top_k = parameter("top_k");
    layers.global.set(threads, Some(json!(4)));
    layers.global.set(temperature, Some(json!(0.7)));
    layers.model.set(threads, Some(json!(8)));
    let effective = layers.effective();
    assert_eq!(effective.launch.threads, Some(8));
    assert_eq!(effective.sampling.temperature, Some(0.7));
    assert_eq!(effective.sampling.top_k, None);
    assert_eq!(layers.source(threads), Source::Model);
    assert_eq!(layers.source(temperature), Source::Global);
    assert_eq!(layers.source(top_k), Source::Runtime);
    assert_eq!(layers.source(parameter("context")), Source::Ferret);
    assert_eq!(layers.source(parameter("max_steps")), Source::Ferret);
    layers.model.set(parameter("max_steps"), Some(json!(40)));
    assert_eq!(layers.effective().max_steps(), 40);
    layers.model.set(parameter("max_steps"), None);
    layers.model.set(threads, None);
    assert_eq!(layers.effective().launch.threads, Some(4));
    assert!(layers.model.is_empty());
  }

  #[test]
  fn validation_rejects_a_reply_limit_beyond_the_context() {
    let mut options = Options::default();
    options.set(parameter("max_tokens"), Some(json!(4096)));
    assert_eq!(
      options.validate(),
      Err(SettingsError::MaxTokensExceedContext)
    );
    options.set(parameter("context"), Some(json!(8192)));
    assert_eq!(options.validate(), Ok(()));
  }

  #[test]
  fn a_stored_think_becomes_the_reasoning_effort() {
    let stored = serde_json::json!({"version": 2, "ollama": {"think": "off", "keep_alive": "5m"}});
    let (options, converted) = Options::from_stored(stored).unwrap();
    assert!(converted);
    assert_eq!(options.effort(), Some(crate::reasoning::Effort::Off));
    let written = options.to_stored();
    assert!(written["ollama"].get("think").is_none());
    assert_eq!(written["reasoning"]["effort"], "off");
    assert_eq!(written["ollama"]["keep_alive"], "5m");
    let (_, again) = Options::from_stored(written).unwrap();
    assert!(!again);
  }
}
