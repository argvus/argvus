//! Parser for `/set`, which accepts `llama.cpp` flag names
//! (`/set -c=2048 --temp=0.7`) and long names (`/set context=2048`).

use serde_json::Value;

use super::{Backend, Kind, Options, Parameter, SettingsError, find};

/// One change requested by `/set`.
#[derive(Clone, Debug, PartialEq)]
pub enum Assignment {
  Set(&'static Parameter, Value),
  Reset(&'static Parameter),
}

/// What a `/set` line asks for.
#[derive(Clone, Debug, PartialEq)]
pub enum SetCommand {
  /// No arguments: open the settings screen.
  Open,
  Assign(Vec<Assignment>),
  ResetAll,
  /// The deprecated ten positional values. They replace the global settings.
  Legacy(Box<Options>),
}

impl Assignment {
  pub fn apply(&self, options: &mut Options) {
    match self {
      Self::Set(parameter, value) => options.set(parameter, Some(value.clone())),
      Self::Reset(parameter) => options.set(parameter, None),
    }
  }
}

/// Parse the arguments after `/set`. Flags resolve for the runtime that
/// serves the current model (`-c` sets `num_ctx` for an Ollama model).
pub fn parse_set(arguments: &str, backend: Backend) -> Result<SetCommand, SettingsError> {
  let words: Vec<&str> = arguments.split_whitespace().collect();
  match words.as_slice() {
    [] => return Ok(SetCommand::Open),
    ["reset", "all"] => return Ok(SetCommand::ResetAll),
    ["reset", keys @ ..] if !keys.is_empty() => {
      return keys
        .iter()
        .map(|key| {
          find(key, backend)
            .map(Assignment::Reset)
            .ok_or_else(|| SettingsError::UnknownKey((*key).to_owned()))
        })
        .collect::<Result<_, _>>()
        .map(SetCommand::Assign);
    }
    _ => {}
  }
  if words.len() == 10 && words.iter().all(|word| !word.contains('=')) {
    return legacy(&words).map(|options| SetCommand::Legacy(Box::new(options)));
  }
  let mut assignments = Vec::new();
  // Values that span words (extra_args=, lists): the words that follow,
  // up to the next known setting, continue the last one opened.
  let mut spanning: Vec<(&'static Parameter, Vec<&str>)> = Vec::new();
  for word in words {
    let known = word
      .split_once('=')
      .and_then(|(key, value)| Some((find(key, backend)?, value)));
    match known {
      Some((parameter, value)) if matches!(parameter.kind, Kind::Arguments | Kind::List) => {
        match spanning
          .iter()
          .position(|(open, _)| std::ptr::eq(*open, parameter))
        {
          Some(index) => {
            let mut entry = spanning.remove(index);
            entry.1.push(value);
            spanning.push(entry);
          }
          None => spanning.push((parameter, vec![value])),
        }
      }
      Some((parameter, value)) => assignments.push(Assignment::Set(
        parameter,
        parameter.kind.parse(parameter.name, value)?,
      )),
      None => match spanning.last_mut() {
        Some((_, words)) => words.push(word),
        None => {
          let key = word.split_once('=').map_or(word, |(key, _)| key);
          return Err(SettingsError::UnknownKey(key.to_owned()));
        }
      },
    }
  }
  for (parameter, words) in spanning {
    assignments.push(Assignment::Set(
      parameter,
      parameter.kind.parse(parameter.name, &words.join(" "))?,
    ));
  }
  Ok(SetCommand::Assign(assignments))
}

/// `/set DEVICE LAYERS THREADS CONTEXT TEMPERATURE MAX_TOKENS TOP_P TOP_K REPEAT_PENALTY SEED`,
/// converted with the same rules as the stored legacy settings.
fn legacy(words: &[&str]) -> Result<Options, SettingsError> {
  let names = [
    "device",
    "gpu_layers",
    "threads",
    "context",
    "temperature",
    "max_tokens",
    "top_p",
    "top_k",
    "repeat_penalty",
    "seed",
  ];
  let mut object = serde_json::Map::new();
  for (name, word) in names.iter().zip(words) {
    let invalid = || SettingsError::InvalidValue {
      name: (*name).to_owned(),
      expected: super::parameter(name).kind.expected(),
    };
    let value = match *name {
      "device" => Value::from(*word),
      "seed" if *word == "-" => Value::Null,
      "temperature" | "top_p" | "repeat_penalty" => {
        Value::from(word.parse::<f64>().map_err(|_| invalid())?)
      }
      _ => Value::from(word.parse::<u32>().map_err(|_| invalid())?),
    };
    object.insert((*name).to_owned(), value);
  }
  let (options, _) =
    Options::from_stored(Value::Object(object)).map_err(|_| SettingsError::InvalidValue {
      name: "/set".into(),
      expected:
        "DEVICE LAYERS THREADS CONTEXT TEMPERATURE MAX_TOKENS TOP_P TOP_K REPEAT_PENALTY SEED"
          .into(),
    })?;
  options.validate()?;
  Ok(options)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::settings::{GpuLayers, parameter};
  use serde_json::json;

  fn assigned(line: &str, backend: Backend) -> Options {
    let SetCommand::Assign(assignments) = parse_set(line, backend).unwrap() else {
      panic!("{line}");
    };
    let mut options = Options::default();
    for assignment in &assignments {
      assignment.apply(&mut options);
    }
    options
  }

  #[test]
  fn llama_cpp_flags_and_long_names_set_values() {
    let options = assigned(
      "-c=2048 -t=4 -ngl=4 --temp=0.7 --min-p=0.05",
      Backend::LlamaServer,
    );
    assert_eq!(options.launch.context, Some(2048));
    assert_eq!(options.launch.threads, Some(4));
    assert_eq!(options.launch.gpu_layers, Some(GpuLayers::Count(4)));
    assert_eq!(options.sampling.temperature, Some(0.7));
    assert_eq!(options.sampling.min_p, Some(0.05));
    let options = assigned("context=8192 top_k=20 keep_alive=10m", Backend::LlamaServer);
    assert_eq!(options.launch.context, Some(8192));
    assert_eq!(options.sampling.top_k, Some(20));
    assert_eq!(
      assigned("max_steps=24", Backend::Ollama).agent.max_steps,
      Some(24)
    );
    assert_eq!(options.ollama.keep_alive.as_deref(), Some("10m"));
  }

  #[test]
  fn flags_follow_the_runtime_of_the_current_model() {
    let options = assigned("-c=8192 -t=6 -ngl=20 --temp=0.2", Backend::Ollama);
    assert_eq!(options.ollama.num_ctx, Some(8192));
    assert_eq!(options.ollama.num_thread, Some(6));
    assert_eq!(options.ollama.num_gpu, Some(20));
    assert_eq!(options.sampling.temperature, Some(0.2));
    assert_eq!(options.launch, Default::default());
  }

  #[test]
  fn extra_arguments_keep_their_words() {
    let options = assigned(
      "extra_args=--no-repack --poll 0 --temp=0.3",
      Backend::LlamaServer,
    );
    assert_eq!(
      options.launch.extra_args,
      Some(vec!["--no-repack".into(), "--poll".into(), "0".into()])
    );
    assert_eq!(options.sampling.temperature, Some(0.3));
    assert!(matches!(
      parse_set("extra_args=--port 8080", Backend::LlamaServer),
      Err(SettingsError::DeniedArgument(_))
    ));
  }

  #[test]
  fn lists_span_words_until_the_next_setting() {
    let options = assigned(
      "shell_allow=cargo test, git status --temp=0.2 ro_binds=~/.cargo/bin, ~/.rustup",
      Backend::Ollama,
    );
    assert_eq!(
      options.shell.shell_allow,
      Some(vec!["cargo test".into(), "git status".into()])
    );
    assert_eq!(
      options.shell.ro_binds,
      Some(vec!["~/.cargo/bin".into(), "~/.rustup".into()])
    );
    assert_eq!(options.sampling.temperature, Some(0.2));
  }

  #[test]
  fn reset_and_open_commands() {
    assert_eq!(parse_set("  ", Backend::LlamaServer), Ok(SetCommand::Open));
    assert_eq!(
      parse_set("reset all", Backend::LlamaServer),
      Ok(SetCommand::ResetAll)
    );
    assert_eq!(
      parse_set("reset --temp -c", Backend::Ollama),
      Ok(SetCommand::Assign(vec![
        Assignment::Reset(parameter("temperature")),
        Assignment::Reset(parameter("num_ctx")),
      ]))
    );
    assert_eq!(
      parse_set("reset nothing", Backend::LlamaServer),
      Err(SettingsError::UnknownKey("nothing".into()))
    );
  }

  #[test]
  fn invalid_assignments_are_rejected() {
    for line in ["--host=0.0.0.0", "temp", "--temp=hot", "-c=0", "--top-p=2"] {
      assert!(parse_set(line, Backend::LlamaServer).is_err(), "{line}");
    }
  }

  #[test]
  fn deprecated_positional_values_are_converted() {
    let Ok(SetCommand::Legacy(options)) = parse_set(
      "Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -",
      Backend::LlamaServer,
    ) else {
      panic!("legacy form");
    };
    assert_eq!(options.launch.device.as_deref(), Some("Vulkan0"));
    assert_eq!(options.launch.gpu_layers, Some(GpuLayers::Count(3)));
    assert_eq!(options.launch.threads, None);
    assert_eq!(options.context(), 2048);
    assert_eq!(options.sampling, Default::default());
    assert_eq!(options.ollama.num_gpu, Some(3));
    assert_eq!(options.get(parameter("num_ctx")), Some(json!(2048)));
    assert!(
      parse_set(
        "Vulkan0 3 4 2048 0.7 4096 0.95 40 1.1 -",
        Backend::LlamaServer
      )
      .is_err()
    );
  }
}
