mod browser;
mod icon;
mod store;

pub use browser::{Browser, browsers};
pub use store::Store;

use serde::{Deserialize, Serialize};
use std::{io, path::PathBuf};

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum Icon {
  #[default]
  Automatic,
  Generic,
  Theme(String),
  File(PathBuf),
  Url(String),
}

#[derive(Clone, Debug, Default)]
pub struct Draft {
  pub name: String,
  pub url: String,
  pub browser: Option<String>,
  pub isolated: bool,
  pub icon: Icon,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct App {
  version: u8,
  pub id: String,
  pub name: String,
  pub url: String,
  pub browser: Option<String>,
  pub isolated: bool,
  pub icon: Icon,
  pub installed_icon: String,
  pub window_class: Option<String>,
}

impl App {
  pub fn matches(&self, query: &str) -> bool {
    let query = query.to_lowercase();
    self.name.to_lowercase().contains(&query) || self.url.to_lowercase().contains(&query)
  }

  pub fn draft(&self) -> Draft {
    Draft {
      name: self.name.clone(),
      url: self.url.clone(),
      browser: self.browser.clone(),
      isolated: self.isolated,
      icon: self.icon.clone(),
    }
  }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
  #[error("Invalid application name")]
  Name,
  #[error("Invalid HTTP or HTTPS URL")]
  Url,
  #[error("Invalid or unsafe icon")]
  Icon,
  #[error("Web app not found")]
  Missing,
  #[error("No compatible browser available")]
  Browser,
  #[error("Selected browser unavailable")]
  SelectedBrowser,
  #[error("This window identity already belongs to a web app. Choose an isolated profile.")]
  Collision,
  #[error("The profile is in use or its status could not be verified")]
  Profile,
  #[error("The web app changed in another process")]
  Conflict,
  #[error("The application requires a non-root user and valid XDG directories")]
  Environment,
  #[error("Unsafe or unowned resource")]
  Ownership,
  #[error(transparent)]
  Io(#[from] io::Error),
  #[error(transparent)]
  Json(#[from] serde_json::Error),
}

impl Error {
  pub fn key(&self) -> &'static str {
    match self {
      Self::Name => "error.name",
      Self::Url => "error.url",
      Self::Icon => "error.icon",
      Self::Missing => "error.missing",
      Self::Browser => "error.browser",
      Self::SelectedBrowser => "error.selected_browser",
      Self::Collision => "error.collision",
      Self::Profile => "error.profile",
      Self::Conflict => "error.conflict",
      Self::Environment => "error.environment",
      Self::Ownership => "error.ownership",
      Self::Io(_) | Self::Json(_) => "error.storage",
    }
  }
}

pub fn normalize_url(input: &str) -> Result<url::Url, Error> {
  let input = input.trim_matches(' ');
  if input.is_empty()
    || input
      .chars()
      .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
  {
    return Err(Error::Url);
  }
  if let Some((scheme, _)) = input.split_once(':')
    && ["javascript", "data", "file", "ftp", "mailto", "about"]
      .iter()
      .any(|item| scheme.eq_ignore_ascii_case(item))
  {
    return Err(Error::Url);
  }
  let host_port = input
    .split('/')
    .next()
    .and_then(|head| head.rsplit_once(':'))
    .is_some_and(|(host, port)| {
      !host.is_empty() && !port.is_empty() && port.bytes().all(|c| c.is_ascii_digit())
    });
  let parsed = if input.starts_with('[')
    || host_port
    || !input.split('/').next().unwrap_or_default().contains(':')
  {
    url::Url::parse(&format!("https://{input}"))
  } else {
    url::Url::parse(input)
  }
  .map_err(|_| Error::Url)?;
  if !matches!(parsed.scheme(), "http" | "https") || !parsed.has_host() {
    return Err(Error::Url);
  }
  Ok(parsed)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn normalizes_http_urls_and_refuses_other_schemes() {
    assert_eq!(
      normalize_url(" ExAmple.com ").unwrap().as_str(),
      "https://example.com/"
    );
    assert_eq!(
      normalize_url("localhost:8080/path").unwrap().as_str(),
      "https://localhost:8080/path"
    );
    for input in [
      "file:///etc/passwd",
      "javascript:alert(1)",
      "javascript:123",
      "https://",
      "https://example.org/\nfoo",
    ] {
      assert!(normalize_url(input).is_err(), "{input}");
    }
  }
}
