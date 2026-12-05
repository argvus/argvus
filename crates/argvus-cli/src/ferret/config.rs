//! Inference settings stored in the ARGVUS configuration: the global layer
//! at `/extensions/ferret/inference` and the per-model overrides at
//! `/extensions/ferret/models`, keyed by GGUF path or Ollama model name.

use std::collections::BTreeMap;

use argvus_ferret::settings::{Backend, Layers, Options, SettingsError};
use serde_json::Value;

use super::tr;
use crate::exec::Failure;

const GLOBAL: &str = "/extensions/ferret/inference";
const MODELS: &str = "/extensions/ferret/models";

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct InferenceSettings {
  pub global: Options,
  pub models: BTreeMap<String, Options>,
}

impl InferenceSettings {
  /// Read both layers. Settings stored in the format used before version 2
  /// are converted and written back; the returned warning says so.
  pub fn load(
    configuration: &argvus_config_core::ConfigDocument,
    store: &argvus_config_core::ConfigStore,
  ) -> (Self, Vec<String>) {
    let mut warnings = Vec::new();
    let mut settings = Self::default();
    if let Some(value) = configuration.get(GLOBAL).cloned() {
      match Options::from_stored(value) {
        Ok((global, migrated)) => {
          if migrated {
            match store.update(GLOBAL, global.to_stored()) {
              Ok(_) => warnings.push(tr("settings_migrated").to_owned()),
              Err(error) => warnings.push(error.to_string()),
            }
          }
          settings.global = global;
        }
        Err(error) => warnings.push(format!("{GLOBAL}: {error}")),
      }
    }
    if let Some(models) = configuration.get(MODELS).and_then(Value::as_object) {
      for (model, value) in models {
        match serde_json::from_value(value.clone()) {
          Ok(options) => {
            settings.models.insert(model.clone(), options);
          }
          Err(error) => warnings.push(format!("{MODELS}/{model}: {error}")),
        }
      }
    }
    if let Err(error) = settings.global.validate() {
      warnings.push(error_text(&error));
      settings.global = Options::default();
    }
    (settings, warnings)
  }

  /// The global layer and the overrides of `model`.
  pub fn layers(&self, model: &str) -> Layers {
    Layers {
      global: self.global.clone(),
      model: self.models.get(model.trim()).cloned().unwrap_or_default(),
    }
  }

  /// Validate and store both layers.
  pub fn save(&self) -> Result<(), Failure> {
    self
      .global
      .validate()
      .map_err(|error| Failure::new(error_text(&error)))?;
    for options in self.models.values() {
      options
        .validate()
        .map_err(|error| Failure::new(error_text(&error)))?;
    }
    let models: serde_json::Map<String, Value> = self
      .models
      .iter()
      .filter(|(_, options)| !options.is_empty())
      .filter_map(|(model, options)| Some((model.clone(), serde_json::to_value(options).ok()?)))
      .collect();
    let store = argvus_config_core::ConfigStore::from_environment().map_err(Failure::new)?;
    store
      .update(GLOBAL, self.global.to_stored())
      .map_err(Failure::new)?;
    store
      .update(MODELS, Value::Object(models))
      .map_err(Failure::new)?;
    Ok(())
  }
}

/// The command that reproduces the effective settings of `model`: the
/// `llama-server` line for a GGUF path, or the Ollama request options.
pub(super) fn equivalent_command(settings: &InferenceSettings, model: &str) -> String {
  let model = model.trim();
  let options = settings.layers(model).effective();
  let path = if model.is_empty() {
    "MODEL.gguf"
  } else {
    model
  };
  let gguf = (backend(model) == Backend::LlamaServer).then_some(path);
  argvus_ferret::settings::equivalent_command(&options, gguf)
}

/// The runtime that serves a model typed in the composer.
pub(super) fn backend(model: &str) -> Backend {
  let model = model.trim();
  if model.is_empty() || model.starts_with('/') {
    Backend::LlamaServer
  } else {
    Backend::Ollama
  }
}

/// Localized description of a rejected setting.
pub(super) fn error_text(error: &SettingsError) -> String {
  match error {
    SettingsError::UnknownKey(name) => format!(
      "{}\n{}",
      tr("settings_unknown").replace("{name}", name),
      tr("settings_hint")
    ),
    SettingsError::InvalidValue { name, expected } => tr("settings_invalid")
      .replace("{name}", name)
      .replace("{expected}", expected),
    SettingsError::DeniedArgument(argument) => {
      tr("settings_denied").replace("{argument}", argument)
    }
    SettingsError::ManagedArgument { argument, setting } => tr("settings_managed")
      .replace("{argument}", argument)
      .replace("{setting}", setting),
    SettingsError::MaxTokensExceedContext => tr("settings_max_tokens").to_owned(),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn composer_models_select_their_runtime() {
    assert_eq!(backend(""), Backend::LlamaServer);
    assert_eq!(backend("/models/qwen.gguf"), Backend::LlamaServer);
    assert_eq!(backend(" qwen2.5:3b "), Backend::Ollama);
  }

  #[test]
  fn model_layers_trim_the_composer_name() {
    let mut settings = InferenceSettings::default();
    let mut model = Options::default();
    model.sampling.temperature = Some(0.2);
    settings.models.insert("qwen2.5:3b".into(), model);
    settings.global.sampling.temperature = Some(0.7);
    assert_eq!(
      settings
        .layers(" qwen2.5:3b")
        .effective()
        .sampling
        .temperature,
      Some(0.2)
    );
    assert_eq!(
      settings.layers("other").effective().sampling.temperature,
      Some(0.7)
    );
  }
}
