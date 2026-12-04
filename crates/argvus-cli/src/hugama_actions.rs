use std::path::Path;
use std::process::Command;

use argvus_hugama::inference::Runtime;

type Error = Box<dyn std::error::Error + Send + Sync>;

pub(super) fn run(
  directory: &Path,
  input: &str,
  descriptions: &mut std::collections::HashMap<String, String>,
) -> Result<String, Error> {
  let (action, argument) = input.split_once(char::is_whitespace).unwrap_or((input, ""));
  let argument = argument.trim();
  match action {
    "/models" | "/gguf" => {
      let mut results = Vec::new();
      let mut roots = vec![directory.to_path_buf()];
      if let Some(cache) = std::env::var_os("XDG_CACHE_HOME")
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
          std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".cache"))
        })
      {
        roots.extend([cache.join("huggingface/hub"), cache.join("llama.cpp")]);
      }
      if let Some(hub) = std::env::var_os("HF_HUB_CACHE")
        .map(std::path::PathBuf::from)
        .or_else(|| {
          std::env::var_os("HF_HOME").map(|path| std::path::PathBuf::from(path).join("hub"))
        })
        .filter(|path| path.is_absolute())
      {
        roots.push(hub);
      }
      for root in roots {
        list_gguf(&root, 4, &mut results)?;
      }
      results.sort_unstable();
      results.dedup();
      results.retain(|file| {
        gguf_parts(file).is_ok_and(|parts| {
          parts.first() == Some(file) && parts.iter().all(|part| Path::new(part).is_file())
        })
      });
      if action == "/models" {
        for (name, summary) in Runtime::running_ollama_catalog().unwrap_or_default() {
          if !summary.is_empty() {
            descriptions.insert(name.clone(), summary);
          }
          results.push(name);
        }
      }
      Ok(results.join("\n"))
    }
    "/inspect" => Ok(serde_json::to_string_pretty(
      &argvus_hugama::gguf::inspect(Path::new(argument))?,
    )?),
    "/devices" => {
      let version = Command::new("llama-server")
        .arg("--version")
        .output()
        .map(|output| {
          format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
          )
        })
        .unwrap_or_default();
      let devices = Command::new("llama-cli")
        .arg("--list-devices")
        .output()
        .map(|output| {
          format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
          )
        })
        .unwrap_or_else(|error| format!("llama-cli: {error}"));
      let ollama = Command::new("ollama")
        .arg("--version")
        .output()
        .map(|output| {
          format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
          )
        })
        .unwrap_or_else(|error| format!("Ollama: {error}"));
      let memory = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
      let ram = memory
        .lines()
        .filter(|line| line.starts_with("MemTotal:") || line.starts_with("MemAvailable:"))
        .collect::<Vec<_>>()
        .join("\n");
      Ok(format!("{version}{devices}\n{ollama}\n{ram}"))
    }
    _ => Err("Unknown model operation".into()),
  }
}

fn list_gguf(directory: &Path, depth: u8, results: &mut Vec<String>) -> std::io::Result<()> {
  let entries = match std::fs::read_dir(directory) {
    Ok(entries) => entries,
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
    Err(error) => return Err(error),
  };
  for entry in entries {
    let entry = entry?;
    let path = entry.path();
    if depth > 0 && entry.file_type()?.is_dir() {
      list_gguf(&path, depth - 1, results)?;
    } else if path
      .extension()
      .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
      && path.is_file()
    {
      results.push(path.display().to_string());
    }
  }
  Ok(())
}

/// Resolve split GGUF shards using the filename convention understood by llama.cpp.
/// Downloading shard one last keeps an incomplete managed model out of the picker.
fn gguf_parts(filename: &str) -> Result<Vec<String>, Error> {
  let Some(stem) = filename.strip_suffix(".gguf") else {
    return Err("Expected a GGUF file".into());
  };
  let Some((base, total)) = stem.rsplit_once("-of-") else {
    return Ok(vec![filename.to_owned()]);
  };
  let Some((prefix, current)) = base.rsplit_once('-') else {
    return Ok(vec![filename.to_owned()]);
  };
  if total.len() != 5 || current.len() != 5 {
    return Ok(vec![filename.to_owned()]);
  }
  let total = total.parse::<u16>()?;
  let current = current.parse::<u16>()?;
  if current == 0 || current > total || total > 256 {
    return Err("Invalid GGUF shard number".into());
  }
  Ok(
    (1..=total)
      .map(|index| format!("{prefix}-{index:05}-of-{total:05}.gguf"))
      .collect(),
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn split_gguf_names_include_all_shards() {
    assert_eq!(
      gguf_parts("model-00002-of-00002.gguf").unwrap(),
      ["model-00001-of-00002.gguf", "model-00002-of-00002.gguf",]
    );
    assert_eq!(
      gguf_parts("nested/model.gguf").unwrap(),
      ["nested/model.gguf"]
    );
    assert!(gguf_parts("model-00000-of-00002.gguf").is_err());
  }
}
