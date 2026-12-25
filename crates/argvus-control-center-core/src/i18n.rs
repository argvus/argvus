//! Internationalization integration.
pub use argvus_i18n::{Lang, na, tr};

pub fn label(key: &str) -> &'static str {
  tr(Lang::detect(), key)
}

/// Like [`label`], replacing one `{name}` of the text with `value`.
pub fn label_with(key: &str, name: &str, value: &str) -> String {
  Lang::detect().tr_args(key, [(name, value)])
}
