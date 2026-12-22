//! The hosts of `~/.ssh/config`. The file is read here instead of through
//! `ssh -G`, which may run the commands of `Match exec` blocks.

use std::io;
use std::path::Path;

/// A `Host` alias with the options written in its own block.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Host {
  pub alias: String,
  pub address: Option<String>,
  pub user: Option<String>,
  pub port: Option<String>,
  pub identity_file: Option<String>,
}

/// Reads the configured hosts. A missing file has none.
///
/// # Errors
///
/// Returns the I/O error of a file that exists but cannot be read.
pub fn load(config: &Path) -> io::Result<Vec<Host>> {
  match std::fs::read(config) {
    Ok(bytes) => Ok(parse(&String::from_utf8_lossy(&bytes))),
    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
    Err(error) => Err(error),
  }
}

/// Whether an alias can be opened. It reaches a shell command unquoted, so only
/// characters without a meaning there are accepted. Wildcard patterns, which
/// are match rules and not hosts, are refused for the same reason.
pub fn is_safe_alias(alias: &str) -> bool {
  !alias.is_empty()
    && !alias.starts_with('-')
    && alias
      .bytes()
      .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn parse(config: &str) -> Vec<Host> {
  let mut hosts: Vec<Host> = Vec::new();
  // Hosts from this position on belong to the block being read.
  let mut block_start = 0;
  for line in config.lines() {
    let Some((keyword, value)) = split_option(line) else {
      continue;
    };
    match keyword.to_ascii_lowercase().as_str() {
      "host" => {
        block_start = hosts.len();
        let aliases = value
          .split_whitespace()
          .take_while(|alias| !alias.starts_with('#'))
          .map(unquote)
          .filter(|alias| is_safe_alias(alias));
        for alias in aliases {
          if hosts.iter().all(|host| host.alias != alias) {
            hosts.push(Host {
              alias: alias.to_owned(),
              ..Host::default()
            });
          }
        }
      }
      "match" => block_start = hosts.len(),
      option => {
        for host in &mut hosts[block_start..] {
          let field = match option {
            "hostname" => &mut host.address,
            "user" => &mut host.user,
            "port" => &mut host.port,
            "identityfile" => &mut host.identity_file,
            _ => break,
          };
          // OpenSSH keeps the first value of an option.
          field.get_or_insert_with(|| unquote(value).to_owned());
        }
      }
    }
  }
  hosts
}

/// Splits `Keyword value` or `Keyword=value`. Comments and empty lines are `None`.
fn split_option(line: &str) -> Option<(&str, &str)> {
  let line = line.trim();
  if line.starts_with('#') {
    return None;
  }
  let (keyword, value) =
    line.split_once(|character: char| character.is_whitespace() || character == '=')?;
  let value = value.trim_start();
  let value = value.strip_prefix('=').unwrap_or(value).trim();
  (!value.is_empty()).then_some((keyword, value))
}

fn unquote(value: &str) -> &str {
  value
    .strip_prefix('"')
    .and_then(|value| value.strip_suffix('"'))
    .unwrap_or(value)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn aliases(config: &str) -> Vec<String> {
    parse(config).into_iter().map(|host| host.alias).collect()
  }

  #[test]
  fn aliases_skip_wildcards_comments_and_duplicates() {
    let config = "# Host no\nHost a b # c\nhost *\nHost *.lan !x d\r\n  HOST a\nHost -o e;f\n";
    assert_eq!(aliases(config), ["a", "b", "d"]);
    assert!(aliases("").is_empty());
  }

  #[test]
  fn options_belong_to_their_own_block_and_keep_the_first_value() {
    let config = "User global\r\nHost a b\r\n  HostName = 10.0.0.1\r\n  Port 2222\r\n  Port 1\r\n\
      Match all\n  User matched\nHost c\n  User=me\n  IdentityFile \"~/.ssh/my key\"\n\
      Host *\n  User everyone\nHost a\n  User late\n";
    let hosts = parse(config);
    for (host, alias) in hosts.iter().zip(["a", "b"]) {
      assert_eq!(
        *host,
        Host {
          alias: alias.into(),
          address: Some("10.0.0.1".into()),
          port: Some("2222".into()),
          ..Host::default()
        }
      );
    }
    assert_eq!(hosts[2].user.as_deref(), Some("me"));
    assert_eq!(hosts[2].identity_file.as_deref(), Some("~/.ssh/my key"));
    assert_eq!(hosts.len(), 3);
  }

  #[test]
  fn only_plain_aliases_are_safe() {
    for alias in ["host", "a.b_c-1", "10.0.0.1"] {
      assert!(is_safe_alias(alias), "{alias}");
    }
    for alias in ["", "-oProxyCommand=x", "a b", "a;b", "$(x)", "a\"", "*"] {
      assert!(!is_safe_alias(alias), "{alias}");
    }
  }

  #[test]
  fn a_missing_file_has_no_hosts_and_an_unreadable_one_is_an_error() {
    let directory = tempfile::tempdir().unwrap();
    assert_eq!(load(&directory.path().join("config")).unwrap(), []);
    assert!(load(directory.path()).is_err());
  }
}
