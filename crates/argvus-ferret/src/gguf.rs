//! Bounded inspection of GGUF model metadata.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

use serde_json::{Map, Value};

const MAX_TEXT_BYTES: u64 = 1024 * 1024;
const MAX_ENTRIES: u64 = 1_000_000;

/// The metadata a person reads in `/inspect`: the `general.*` keys and the
/// context length.
pub fn inspect(path: &Path) -> io::Result<Value> {
  read_file(path, |key| {
    key.starts_with("general.") || key.ends_with(".context_length")
  })
}

/// The Jinja chat template of the model, when it has one.
pub fn chat_template(path: &Path) -> io::Result<Option<String>> {
  Ok(
    read_file(path, |key| key == CHAT_TEMPLATE)?[CHAT_TEMPLATE]
      .as_str()
      .map(str::to_owned),
  )
}

const CHAT_TEMPLATE: &str = "tokenizer.chat_template";

fn read_file(path: &Path, keep: impl Fn(&str) -> bool) -> io::Result<Value> {
  let file = File::open(path)?;
  let size = file.metadata()?.len();
  read_metadata(BufReader::new(file), size, keep)
}

/// Read the header and keep the values of the keys `keep` accepts; the
/// others are skipped without being loaded.
fn read_metadata(
  mut input: impl Read + Seek,
  size: u64,
  keep: impl Fn(&str) -> bool,
) -> io::Result<Value> {
  let mut magic = [0; 4];
  input.read_exact(&mut magic)?;
  if &magic != b"GGUF" || !matches!(read_u32(&mut input)?, 2 | 3) {
    return Err(invalid());
  }
  let tensors = read_u64(&mut input)?;
  let count = read_u64(&mut input)?;
  if count > MAX_ENTRIES {
    return Err(invalid());
  }
  let mut metadata = Map::from_iter([
    ("bytes".into(), size.into()),
    ("tensors".into(), tensors.into()),
  ]);
  for _ in 0..count {
    let key = text(&mut input)?;
    let kind = read_u32(&mut input)?;
    if keep(&key) {
      let value = match kind {
        8 => Some(Value::String(text(&mut input)?)),
        4 => Some(read_u32(&mut input)?.into()),
        10 => Some(read_u64(&mut input)?.into()),
        _ => {
          skip_value(&mut input, kind, size)?;
          None
        }
      };
      if let Some(value) = value {
        metadata.insert(key, value);
      }
    } else {
      skip_value(&mut input, kind, size)?;
    }
  }
  Ok(Value::Object(metadata))
}

fn invalid() -> io::Error {
  io::Error::new(
    io::ErrorKind::InvalidData,
    "Invalid or unsupported GGUF metadata",
  )
}

fn read_u32(input: &mut impl Read) -> io::Result<u32> {
  let mut buffer = [0; 4];
  input.read_exact(&mut buffer)?;
  Ok(u32::from_le_bytes(buffer))
}

fn read_u64(input: &mut impl Read) -> io::Result<u64> {
  let mut buffer = [0; 8];
  input.read_exact(&mut buffer)?;
  Ok(u64::from_le_bytes(buffer))
}

fn text(input: &mut impl Read) -> io::Result<String> {
  let length = read_u64(input)?;
  if length > MAX_TEXT_BYTES {
    return Err(invalid());
  }
  let mut buffer = vec![0; length as usize];
  input.read_exact(&mut buffer)?;
  String::from_utf8(buffer).map_err(|_| invalid())
}

fn width(kind: u32) -> Option<u64> {
  match kind {
    0 | 1 | 7 => Some(1),
    2 | 3 => Some(2),
    4..=6 => Some(4),
    10..=12 => Some(8),
    _ => None,
  }
}

fn skip(input: &mut (impl Read + Seek), size: u64, bytes: u64) -> io::Result<()> {
  let position = input
    .stream_position()?
    .checked_add(bytes)
    .filter(|position| *position <= size)
    .ok_or_else(invalid)?;
  input.seek(SeekFrom::Start(position))?;
  Ok(())
}

fn skip_value(input: &mut (impl Read + Seek), kind: u32, size: u64) -> io::Result<()> {
  if let Some(bytes) = width(kind) {
    return skip(input, size, bytes);
  }
  if kind == 8 {
    let bytes = read_u64(input)?;
    return skip(input, size, bytes);
  }
  if kind != 9 {
    return Err(invalid());
  }
  let element = read_u32(input)?;
  let count = read_u64(input)?;
  if let Some(bytes) = width(element) {
    return skip(input, size, count.checked_mul(bytes).ok_or_else(invalid)?);
  }
  if element != 8 || count > MAX_ENTRIES {
    return Err(invalid());
  }
  for _ in 0..count {
    let bytes = read_u64(input)?;
    skip(input, size, bytes)?;
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::Cursor;

  #[test]
  fn reads_context_and_rejects_unbounded_metadata() {
    let mut bytes = b"GGUF".to_vec();
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend(2_u64.to_le_bytes());
    bytes.extend(1_u64.to_le_bytes());
    let key = b"llama.context_length";
    bytes.extend((key.len() as u64).to_le_bytes());
    bytes.extend(key);
    bytes.extend(4_u32.to_le_bytes());
    bytes.extend(2048_u32.to_le_bytes());
    let all = |_: &str| true;
    let value = read_metadata(Cursor::new(&bytes), bytes.len() as u64, all).unwrap();
    assert_eq!(value["llama.context_length"], 2048);
    bytes[24..32].copy_from_slice(&u64::MAX.to_le_bytes());
    assert_eq!(
      read_metadata(Cursor::new(&bytes), bytes.len() as u64, all)
        .unwrap_err()
        .kind(),
      io::ErrorKind::InvalidData,
    );
  }

  #[test]
  fn the_chat_template_is_read_only_when_asked() {
    let template = "{% if enable_thinking %}";
    let mut bytes = b"GGUF".to_vec();
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend(0_u64.to_le_bytes());
    bytes.extend(1_u64.to_le_bytes());
    bytes.extend((CHAT_TEMPLATE.len() as u64).to_le_bytes());
    bytes.extend(CHAT_TEMPLATE.as_bytes());
    bytes.extend(8_u32.to_le_bytes());
    bytes.extend((template.len() as u64).to_le_bytes());
    bytes.extend(template.as_bytes());
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("model.gguf");
    std::fs::write(&path, &bytes).unwrap();
    assert_eq!(chat_template(&path).unwrap().as_deref(), Some(template));
    assert!(inspect(&path).unwrap().get(CHAT_TEMPLATE).is_none());
  }
}
