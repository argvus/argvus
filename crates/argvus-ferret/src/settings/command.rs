//! Runtime arguments, request fields and the equivalent command line.

use serde_json::{Map, Value, json};

use super::table::OllamaField;
use super::{Group, Options, PARAMETERS, SettingsError, display};

/// Flags that open the network, change the model or the files Ferret
/// manages, or break the single-slot invariant. Prefixes end with `*`.
const DENIED: &[&str] = &[
  "--host",
  "--port",
  "--reuse-port",
  "--api-key*",
  "--ssl*",
  "--path",
  "--api-prefix",
  "--webui*",
  "--no-webui*",
  "--ui*",
  "--no-ui*",
  "--alias",
  "-a",
  "--props",
  "--rpc",
  "--tools*",
  "--mcp*",
  "-ag",
  "--agent",
  "-no-ag",
  "--no-agent",
  "--media*",
  "--models*",
  "-m",
  "--model",
  "-mu",
  "--model-url",
  "-hf*",
  "--hf*",
  "-dr",
  "--docker-repo",
  "-md",
  "--model-draft",
  "--spec-draft-model",
  "-mm*",
  "--mmproj*",
  "--no-mmproj*",
  "--lora*",
  "--control-vector*",
  "--log-file",
  "--slot-save-path",
  "-np",
  "--parallel",
  "--context-shift",
  "--no-context-shift",
];

/// Reject extra `llama-server` arguments that Ferret reserves or that have
/// a dedicated setting.
pub fn check_extra_args(arguments: &[String]) -> Result<(), SettingsError> {
  for argument in arguments.iter().filter(|word| word.starts_with('-')) {
    let flag = argument.split('=').next().unwrap_or(argument);
    let denied = DENIED.iter().any(|entry| match entry.strip_suffix('*') {
      Some(prefix) => flag.starts_with(prefix),
      None => flag == *entry,
    });
    if denied {
      return Err(SettingsError::DeniedArgument(argument.clone()));
    }
    if let Some(parameter) = PARAMETERS
      .iter()
      .find(|parameter| parameter.flags.contains(&flag))
    {
      return Err(SettingsError::ManagedArgument {
        argument: argument.clone(),
        setting: parameter.name.to_owned(),
      });
    }
  }
  Ok(())
}

/// `llama-server` arguments for the effective settings: every launch value
/// that is set, the explicit context, then the extra arguments.
pub fn launch_arguments(options: &Options) -> Vec<String> {
  let mut arguments = Vec::new();
  for parameter in PARAMETERS
    .iter()
    .filter(|parameter| parameter.group == Group::Launch)
  {
    let value = if parameter.name == "context" {
      Some(Value::from(options.context()))
    } else {
      options.get(parameter)
    };
    let (Some(flag), Some(value)) = (parameter.flags.first(), value) else {
      continue;
    };
    arguments.extend([(*flag).to_owned(), display(&value)]);
  }
  arguments.extend(options.launch.extra_args.iter().flatten().cloned());
  arguments
}

/// Sampling fields set by the user, for `/v1/chat/completions`.
pub fn request_fields(options: &Options) -> Map<String, Value> {
  PARAMETERS
    .iter()
    .filter_map(|parameter| Some((parameter.request?, options.get(parameter)?)))
    .map(|(field, value)| (field.to_owned(), value))
    .collect()
}

/// The `options` object and top-level fields of an Ollama `/api/chat`
/// request. `num_ctx` is always present; everything else only when set.
pub fn ollama_request(options: &Options) -> (Map<String, Value>, Map<String, Value>) {
  let mut inner = Map::new();
  let mut top = Map::new();
  inner.insert("num_ctx".into(), Value::from(options.num_ctx()));
  for parameter in PARAMETERS {
    let (Some(field), Some(value)) = (parameter.ollama, options.get(parameter)) else {
      continue;
    };
    match field {
      OllamaField::Option(name) => {
        inner.insert(name.to_owned(), value);
      }
      OllamaField::Top(name) => {
        top.insert(name.to_owned(), value);
      }
    }
  }
  (inner, top)
}

/// The command a user can run to reproduce the runtime: the `llama-server`
/// line (without the private API key and the fixed loopback flags) or the
/// Ollama request options.
pub fn equivalent_command(options: &Options, gguf: Option<&str>) -> String {
  match gguf {
    Some(path) => {
      let mut words = vec!["llama-server".to_owned(), "-m".into(), quote(path)];
      words.extend(launch_arguments(options).iter().map(|word| quote(word)));
      for parameter in PARAMETERS
        .iter()
        .filter(|parameter| parameter.group == Group::Sampling)
      {
        if let (Some(flag), Some(value)) = (parameter.flags.first(), options.get(parameter)) {
          words.extend([(*flag).to_owned(), quote(&display(&value))]);
        }
      }
      words.join(" ")
    }
    None => {
      let (inner, top) = ollama_request(options);
      let mut request = json!({ "options": inner });
      for (key, value) in top {
        request[key] = value;
      }
      request.to_string()
    }
  }
}

/// Quote a word for a POSIX shell when it contains special characters.
fn quote(word: &str) -> String {
  if !word.is_empty()
    && word
      .bytes()
      .all(|byte| byte.is_ascii_alphanumeric() || b"-_./:,=+@%".contains(&byte))
  {
    word.to_owned()
  } else {
    format!("'{}'", word.replace('\'', r"'\''"))
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::settings::{Backend, SetCommand, parse_set};

  fn options(line: &str, backend: Backend) -> Options {
    let Ok(SetCommand::Assign(assignments)) = parse_set(line, backend) else {
      panic!("{line}");
    };
    let mut options = Options::default();
    for assignment in assignments {
      assignment.apply(&mut options);
    }
    options
  }

  #[test]
  fn unset_launch_values_omit_their_flags() {
    assert_eq!(launch_arguments(&Options::default()), ["-c", "4096"]);
    let options = options(
      "--device=Vulkan0 -ngl=4 -t=4 -c=2048 -fa=on extra_args=--no-repack",
      Backend::LlamaServer,
    );
    assert_eq!(
      launch_arguments(&options),
      [
        "--device",
        "Vulkan0",
        "-ngl",
        "4",
        "-t",
        "4",
        "-c",
        "2048",
        "-fa",
        "on",
        "--no-repack"
      ]
    );
  }

  #[test]
  fn requests_carry_only_the_values_the_user_set() {
    assert!(request_fields(&Options::default()).is_empty());
    let (inner, top) = ollama_request(&Options::default());
    assert_eq!(Value::Object(inner), json!({"num_ctx": 4096}));
    assert!(top.is_empty());
    let options = options(
      "--temp=0.7 --seed=1 -n=256 num_ctx=8192 keep_alive=10m think=off",
      Backend::LlamaServer,
    );
    assert_eq!(
      Value::Object(request_fields(&options)),
      json!({"temperature": 0.7, "seed": 1, "max_tokens": 256})
    );
    let (inner, top) = ollama_request(&options);
    assert_eq!(
      Value::Object(inner),
      json!({"num_ctx": 8192, "temperature": 0.7, "seed": 1, "num_predict": 256})
    );
    assert_eq!(Value::Object(top), json!({"keep_alive": "10m"}));
    // `think` names the reasoning effort, which each runtime receives in
    // its own form at request time.
    assert_eq!(options.effort(), Some(crate::reasoning::Effort::Off));
  }

  #[test]
  fn equivalent_command_matches_the_llama_cli_reference() {
    let options = options("-c=2048 -t=4 -ngl=4 --temp=0.7", Backend::LlamaServer);
    assert_eq!(
      equivalent_command(&options, Some("/models/Qwen 2.5.gguf")),
      "llama-server -m '/models/Qwen 2.5.gguf' -ngl 4 -t 4 -c 2048 --temp 0.7"
    );
    assert_eq!(
      equivalent_command(&options, None),
      r#"{"options":{"num_ctx":4096,"temperature":0.7}}"#
    );
  }

  #[test]
  fn extra_arguments_cannot_open_the_network_or_replace_settings() {
    let check = |words: &[&str]| {
      check_extra_args(
        &words
          .iter()
          .map(|word| (*word).to_owned())
          .collect::<Vec<_>>(),
      )
    };
    assert_eq!(check(&["--no-repack", "--poll", "0"]), Ok(()));
    for denied in [
      "--host",
      "--port=1",
      "--api-key-file",
      "-hf",
      "-hfr",
      "--hf-repo",
      "--model-url",
      "-mu",
      "--webui-config",
      "--ssl-key-file",
      "--path",
      "--alias",
      "--rpc",
      "-m",
      "--mmproj-url",
      "--tools",
      "--mcp-servers-json",
      "-np",
      "--context-shift",
    ] {
      assert!(
        matches!(check(&[denied]), Err(SettingsError::DeniedArgument(_))),
        "{denied}"
      );
    }
    assert_eq!(
      check(&["-c", "8192"]),
      Err(SettingsError::ManagedArgument {
        argument: "-c".into(),
        setting: "context".into()
      })
    );
    assert!(check(&["--temp=1"]).is_err());
  }
}
