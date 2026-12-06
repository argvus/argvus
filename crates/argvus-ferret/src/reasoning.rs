//! How much a model reasons before it answers, and how each runtime is
//! told. Whether a model accepts levels, only on/off, or nothing depends
//! on the model, not on its size.

use serde_json::{Value, json};

/// The reasoning a user asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effort {
  Off,
  On,
  Low,
  Medium,
  High,
}

impl Effort {
  /// Every value, in the order the setting lists them.
  pub const ALL: [Self; 5] = [Self::Off, Self::On, Self::Low, Self::Medium, Self::High];

  pub fn as_str(self) -> &'static str {
    match self {
      Self::Off => "off",
      Self::On => "on",
      Self::Low => "low",
      Self::Medium => "medium",
      Self::High => "high",
    }
  }

  pub fn parse(text: &str) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|effort| effort.as_str() == text.trim())
  }
}

/// What a model accepts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Control {
  /// The model does not reason, or its reasoning cannot be changed.
  #[default]
  None,
  /// Reasoning can only be turned off or on, as with Qwen3.
  Toggle,
  /// Low, medium or high, as with gpt-oss.
  Levels,
}

impl Control {
  /// The efforts the model accepts, in the order they are offered.
  pub fn efforts(self) -> &'static [Effort] {
    match self {
      Self::None => &[],
      Self::Toggle => &[Effort::Off, Effort::On],
      Self::Levels => &[Effort::Low, Effort::Medium, Effort::High],
    }
  }

  /// What the model does when it is not told.
  pub fn default_effort(self) -> Option<Effort> {
    match self {
      Self::None => None,
      Self::Toggle => Some(Effort::On),
      Self::Levels => Some(Effort::Medium),
    }
  }

  /// The effort the model receives for `effort`: an effort it does not
  /// accept becomes the nearest one it does.
  pub fn fit(self, effort: Effort) -> Option<Effort> {
    match (self, effort) {
      (Self::None, _) => None,
      (Self::Toggle, Effort::Off) => Some(Effort::Off),
      (Self::Toggle, _) => Some(Effort::On),
      (Self::Levels, Effort::On) => self.default_effort(),
      // gpt-oss cannot stop reasoning; low is the least it does.
      (Self::Levels, Effort::Off) => Some(Effort::Low),
      (Self::Levels, level) => Some(level),
    }
  }

  /// What the GGUF model at `path` accepts; an unreadable file accepts
  /// nothing.
  pub fn of_gguf(path: &std::path::Path) -> Self {
    crate::gguf::chat_template(path)
      .ok()
      .flatten()
      .map_or(Self::None, |template| Self::from_template(&template))
  }

  /// From the Jinja chat template of a GGUF model, which `llama-server`
  /// renders with the request's `chat_template_kwargs`.
  pub fn from_template(template: &str) -> Self {
    if template.contains("reasoning_effort") {
      Self::Levels
    } else if template.contains("enable_thinking") {
      Self::Toggle
    } else {
      Self::None
    }
  }

  /// From the `/api/show` reply of an Ollama model: gpt-oss takes levels,
  /// other models with the `thinking` capability take on or off.
  pub fn from_ollama(metadata: &Value) -> Self {
    let thinking = metadata["capabilities"]
      .as_array()
      .is_some_and(|items| items.iter().any(|item| item == "thinking"));
    let family = |value: &Value| value.as_str().is_some_and(|name| name == "gptoss");
    let gpt_oss = family(&metadata["details"]["family"])
      || metadata["details"]["families"]
        .as_array()
        .is_some_and(|items| items.iter().any(family));
    if gpt_oss {
      Self::Levels
    } else if thinking {
      Self::Toggle
    } else {
      Self::None
    }
  }

  /// The request field and value that ask for `effort`, or `None` when the
  /// model cannot be told.
  pub fn wire(self, effort: Effort, ollama: bool) -> Option<(&'static str, Value)> {
    let effort = self.fit(effort)?;
    Some(match (self, ollama) {
      (Self::Levels, true) => ("think", json!(effort.as_str())),
      (_, true) => ("think", json!(effort == Effort::On)),
      (Self::Levels, false) => (
        "chat_template_kwargs",
        json!({"reasoning_effort": effort.as_str()}),
      ),
      (_, false) => (
        "chat_template_kwargs",
        json!({"enable_thinking": effort == Effort::On}),
      ),
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn efforts_round_trip_through_text() {
    for effort in Effort::ALL {
      assert_eq!(Effort::parse(effort.as_str()), Some(effort));
    }
    assert_eq!(Effort::parse("max"), None);
  }

  #[test]
  fn templates_and_ollama_metadata_tell_what_a_model_accepts() {
    assert_eq!(
      Control::from_template("{{ reasoning_effort | default('medium') }}"),
      Control::Levels
    );
    assert_eq!(
      Control::from_template("{% if enable_thinking %}"),
      Control::Toggle
    );
    assert_eq!(Control::from_template("{{ messages }}"), Control::None);
    assert_eq!(
      Control::from_ollama(&json!({"details": {"family": "gptoss"}, "capabilities": ["thinking"]})),
      Control::Levels
    );
    assert_eq!(
      Control::from_ollama(
        &json!({"details": {"family": "qwen3"}, "capabilities": ["completion", "thinking"]})
      ),
      Control::Toggle
    );
    assert_eq!(
      Control::from_ollama(
        &json!({"details": {"family": "llama"}, "capabilities": ["completion"]})
      ),
      Control::None
    );
  }

  #[test]
  fn each_runtime_receives_the_effort_in_its_own_form() {
    use Effort::*;
    assert_eq!(
      Control::Levels.wire(High, true),
      Some(("think", json!("high")))
    );
    assert_eq!(
      Control::Levels.wire(Off, false),
      Some(("chat_template_kwargs", json!({"reasoning_effort": "low"})))
    );
    assert_eq!(
      Control::Levels.wire(On, true),
      Some(("think", json!("medium")))
    );
    assert_eq!(
      Control::Toggle.wire(Off, true),
      Some(("think", json!(false)))
    );
    assert_eq!(
      Control::Toggle.wire(High, true),
      Some(("think", json!(true)))
    );
    assert_eq!(
      Control::Toggle.wire(Off, false),
      Some(("chat_template_kwargs", json!({"enable_thinking": false})))
    );
    assert_eq!(Control::None.wire(High, true), None);
  }
}
