//! The locale a Kitty window needs to compose dead keys (´ + a → á).
//!
//! Kitty loads its XKB compose table from the first of `LC_ALL`, `LC_CTYPE`
//! and `LANG` that is *present*, not the first that is set to a value, and it
//! does so before the shell starts. The ARGVUS session exports `LC_ALL` and
//! `LC_CTYPE` as empty strings to clear stale values in the D-Bus activation
//! environment, so a Kitty started from the desktop picks the empty locale,
//! fails to load the table and types the bare letter. The launchers remove
//! the empty variables so Kitty falls back to `LANG`, and supply `LANG` when
//! it is missing too.

use std::env;
use std::ffi::OsStr;
use std::process::Command;

/// Variables that Kitty reads before `LANG` to choose its compose table.
const COMPOSE_VARIABLES: [&str; 2] = ["LC_ALL", "LC_CTYPE"];

/// The names among `LC_ALL` and `LC_CTYPE` that are present but empty and
/// must be removed from the terminal's environment. `lc_all` and `lc_ctype`
/// are the values of those variables, `None` when absent.
pub fn empty_compose_overrides(
  lc_all: Option<&OsStr>,
  lc_ctype: Option<&OsStr>,
) -> Vec<&'static str> {
  COMPOSE_VARIABLES
    .into_iter()
    .zip([lc_all, lc_ctype])
    .filter(|(_, value)| value.is_some_and(OsStr::is_empty))
    .map(|(name, _)| name)
    .collect()
}

/// Whether `LANG` is absent or empty, so the terminal must be given one.
pub fn needs_lang(lang: Option<&OsStr>) -> bool {
  lang.is_none_or(OsStr::is_empty)
}

/// Prepares the environment of a terminal `command` from the current one:
/// removes the empty `LC_ALL` and `LC_CTYPE`, and sets `LANG` from
/// `fallback_lang` when it is missing. The process itself is left untouched.
pub fn prepare_compose_environment(command: &mut Command, fallback_lang: impl FnOnce() -> String) {
  let lc_all = env::var_os("LC_ALL");
  let lc_ctype = env::var_os("LC_CTYPE");
  for name in empty_compose_overrides(lc_all.as_deref(), lc_ctype.as_deref()) {
    command.env_remove(name);
  }
  if needs_lang(env::var_os("LANG").as_deref()) {
    command.env("LANG", fallback_lang());
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn session_empty_overrides_are_removed() {
    let empty = Some(OsStr::new(""));
    assert_eq!(
      empty_compose_overrides(empty, empty),
      ["LC_ALL", "LC_CTYPE"]
    );
    assert_eq!(empty_compose_overrides(None, empty), ["LC_CTYPE"]);
  }

  #[test]
  fn explicit_and_absent_overrides_are_kept() {
    let locale = Some(OsStr::new("pt_BR.UTF-8"));
    assert!(empty_compose_overrides(locale, None).is_empty());
    assert!(empty_compose_overrides(None, None).is_empty());
  }

  #[test]
  fn lang_is_needed_when_absent_or_empty() {
    assert!(needs_lang(None));
    assert!(needs_lang(Some(OsStr::new(""))));
    assert!(!needs_lang(Some(OsStr::new("en_US.UTF-8"))));
  }
}
