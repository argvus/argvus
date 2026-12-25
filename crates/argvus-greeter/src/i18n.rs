//! Translation loading and normalization of greetd prompt messages.
//!
//! greetd messages originate outside the application and vary slightly by
//! PAM/backend implementation. Normalizing known messages here keeps the UI
//! independent from English prompt wording while preserving unknown text.

use anyhow::Result;
use argvus_i18n::I18n;
use std::sync::Arc;

/// English texts for an installation whose catalogs are missing or damaged.
const BUILT_IN_CATALOG: &str = include_str!("../../../resources/locales/en-US/greeter.json");

/// Loads the shared `greeter` translation catalog once for the application.
pub fn load() -> Result<Arc<I18n>> {
  let i18n = I18n::new("greeter").or_else(|error| {
    tracing::error!(%error, "could not load the greeter translations, using English");
    I18n::from_embedded("greeter", BUILT_IN_CATALOG)
  })?;
  Ok(Arc::new(i18n))
}

/// Converts common greetd/PAM messages into localized text.
///
/// Unknown messages are returned unchanged because authentication backends may
/// provide useful administrator- or site-specific information.
pub fn auth_message(i18n: &I18n, message: &str) -> String {
  // Punctuation and case are presentation details, not part of the lookup
  // contract, so remove them before matching known phrases.
  let normalized = message
    .trim()
    .trim_end_matches([':', '.'])
    .trim()
    .to_lowercase();

  if let Some(minutes) = unlock_minutes(&normalized) {
    return i18n.tr_args("unlock_minutes", [("minutes", minutes)]);
  }
  let key = match normalized.as_str() {
    "password" => Some("password"),
    "authentication failed" | "login incorrect" => Some("authentication_failed"),
    "greetd requested authentication after startsession" => {
      Some("authentication_requested_after_session")
    }
    text if text.starts_with("the account is locked due to ") => Some("account_locked"),
    text => pam_code(text).and_then(pam_code_key),
  };

  key.map_or_else(|| message.trim().to_owned(), |key| i18n.tr(key))
}

/// The PAM return code in a greetd error, `<pam function>: <CODE>`.
fn pam_code(normalized: &str) -> Option<&str> {
  let (function, code) = normalized.split_once(": ")?;
  function.starts_with("pam_").then_some(code)
}

fn pam_code_key(code: &str) -> Option<&'static str> {
  match code {
    "auth_err" | "user_unknown" | "cred_insufficient" => Some("authentication_failed"),
    "maxtries" => Some("too_many_attempts"),
    "acct_expired" => Some("account_expired"),
    "new_authtok_reqd" | "authtok_expired" | "cred_expired" => Some("password_expired"),
    "perm_denied" => Some("login_denied"),
    _ => None,
  }
}

/// The minutes in the `pam_faillock` notice `(9 minutes left to unlock)`.
fn unlock_minutes(normalized: &str) -> Option<&str> {
  let (minutes, rest) = normalized.strip_prefix('(')?.split_once(' ')?;
  let is_notice = matches!(rest, "minute left to unlock)" | "minutes left to unlock)");
  (is_notice && minutes.parse::<u32>().is_ok()).then_some(minutes)
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::path::Path;

  fn catalog() -> I18n {
    I18n::from_locale(Path::new("../../resources/locales"), "en-US", "greeter").unwrap()
  }

  #[test]
  fn bug_003_the_built_in_catalog_works_without_the_installed_ones() {
    let built_in = I18n::from_embedded("greeter", BUILT_IN_CATALOG).unwrap();
    assert_eq!(built_in.tr("password"), catalog().tr("password"));
    assert_ne!(built_in.tr("password"), "password");
  }

  #[test]
  fn pam_codes_of_greetd_errors_are_translated() {
    let i18n = catalog();
    for (message, key) in [
      ("pam_authenticate: AUTH_ERR", "authentication_failed"),
      ("pam_authenticate: MAXTRIES", "too_many_attempts"),
      ("pam_acct_mgmt: ACCT_EXPIRED", "account_expired"),
      ("pam_acct_mgmt: NEW_AUTHTOK_REQD", "password_expired"),
      ("pam_acct_mgmt: PERM_DENIED", "login_denied"),
    ] {
      assert_eq!(auth_message(&i18n, message), i18n.tr(key));
      assert_ne!(i18n.tr(key), key, "missing translation");
    }
  }

  #[test]
  fn the_faillock_notice_is_translated_with_its_minutes() {
    let i18n = catalog();
    assert_eq!(
      auth_message(&i18n, "The account is locked due to 3 failed logins."),
      i18n.tr("account_locked")
    );
    for (message, minutes) in [
      ("(9 minutes left to unlock)", "9"),
      ("(1 minute left to unlock)", "1"),
    ] {
      let translated = auth_message(&i18n, message);
      assert_ne!(translated, message);
      assert!(translated.contains(minutes), "{translated}");
    }
  }

  #[test]
  fn unknown_messages_are_kept() {
    let i18n = catalog();
    for message in [
      "Insert the site token: slot 2",
      "pam_open_session: SESSION_ERR",
      "(soon minutes left to unlock)",
    ] {
      assert_eq!(auth_message(&i18n, message), message);
    }
  }
}
