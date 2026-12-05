//! Remote model metadata. Inference never uses this client.

use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::{Url, header};
use scraper::{Html, Selector};
use serde::Deserialize;

type Error = Box<dyn std::error::Error + Send + Sync>;
type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Deserialize)]
pub struct Repository {
  pub id: String,
  pub sha: Option<String>,
  pub downloads: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct HubFile {
  pub path: String,
  pub size: u64,
}

pub struct HubPage<T> {
  pub items: Vec<T>,
  pub next: Option<Url>,
}

pub struct Catalog {
  http: Client,
  cache: Option<std::path::PathBuf>,
}

impl Catalog {
  pub fn new() -> Result<Self> {
    let http = Client::builder()
      .connect_timeout(Duration::from_secs(10))
      .timeout(Duration::from_secs(60))
      .redirect(reqwest::redirect::Policy::none())
      .user_agent("ARGVUS Ferret")
      .build()?;
    Ok(Self { http, cache: None })
  }

  pub fn with_cache(mut self, directory: std::path::PathBuf) -> Self {
    self.cache = Some(directory);
    self
  }

  fn ollama_page(&self, url: Url) -> Result<String> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    use std::io::Read;
    use std::sync::Mutex;
    use std::time::Instant;

    static LAST_REQUEST: Mutex<Option<Instant>> = Mutex::new(None);
    let path = self.cache.as_ref().map(|directory| {
      let mut hash = DefaultHasher::new();
      url.as_str().hash(&mut hash);
      directory.join(format!("{:016x}.html", hash.finish()))
    });
    if let Some(path) = &path
      && let Ok(modified) = path.metadata().and_then(|metadata| metadata.modified())
      && modified
        .elapsed()
        .is_ok_and(|age| age < Duration::from_secs(10 * 60))
      && let Ok(text) = std::fs::read_to_string(path)
    {
      return Ok(text);
    }
    {
      let mut last = LAST_REQUEST
        .lock()
        .map_err(|_| "Catalog request lock failed")?;
      if let Some(last) = *last
        && let Some(delay) = Duration::from_secs(1).checked_sub(last.elapsed())
      {
        std::thread::sleep(delay);
      }
      *last = Some(Instant::now());
    }
    let reply = self.http.get(url).send()?.error_for_status()?;
    const LIMIT: u64 = 8 * 1024 * 1024;
    let mut page = String::new();
    reply.take(LIMIT + 1).read_to_string(&mut page)?;
    if page.len() as u64 > LIMIT {
      return Err("The Ollama catalog response was too large".into());
    }
    if let Some(path) = &path
      && let Some(parent) = path.parent()
      && std::fs::create_dir_all(parent).is_ok()
    {
      // A cache write failure does not prevent catalog use.
      let _ = std::fs::write(path, &page);
    }
    Ok(page)
  }

  pub fn hub_search(
    &self,
    query: &str,
    sort: &str,
    next: Option<Url>,
  ) -> Result<HubPage<Repository>> {
    let url = if let Some(next) = next {
      next
    } else {
      let mut url = Url::parse("https://huggingface.co/api/models")?;
      url
        .query_pairs_mut()
        .append_pair("search", query)
        .append_pair("filter", "gguf")
        .append_pair("sort", sort)
        .append_pair("direction", "-1")
        .append_pair("limit", "24");
      url
    };
    self.hub_page(url)
  }

  pub fn hub_repository(&self, id: &str) -> Result<Repository> {
    let url = hub_repo_url(id, true)?;
    let mut request = self.http.get(url);
    if let Ok(token) = std::env::var("HF_TOKEN") {
      request = request.bearer_auth(token);
    }
    Ok(request.send()?.error_for_status()?.json()?)
  }

  pub fn hub_files(&self, id: &str, revision: &str, next: Option<Url>) -> Result<HubPage<HubFile>> {
    let url = if let Some(next) = next {
      next
    } else {
      let mut url = hub_repo_url(id, true)?;
      url
        .path_segments_mut()
        .map_err(|()| "Invalid Hub repository")?
        .extend(["tree", revision]);
      url.query_pairs_mut().append_pair("recursive", "true");
      url
    };
    let mut page: HubPage<HubFile> = self.hub_page(url)?;
    page
      .items
      .retain(|file| file.path.to_ascii_lowercase().ends_with(".gguf"));
    Ok(page)
  }

  fn hub_page<T: serde::de::DeserializeOwned>(&self, url: Url) -> Result<HubPage<T>> {
    if !trusted(&url, "huggingface.co") || !url.path().starts_with("/api/") {
      return Err("Invalid Hugging Face API URL".into());
    }
    let mut request = self.http.get(url);
    if let Ok(token) = std::env::var("HF_TOKEN")
      && !token.is_empty()
    {
      request = request.bearer_auth(token);
    }
    let response = request.send()?.error_for_status()?;
    let next = response
      .headers()
      .get(header::LINK)
      .and_then(|value| value.to_str().ok())
      .and_then(next_link);
    Ok(HubPage {
      items: response.json()?,
      next,
    })
  }

  pub fn ollama_search(&self, query: &str) -> Result<Vec<String>> {
    let mut url = Url::parse("https://ollama.com/search")?;
    url.query_pairs_mut().append_pair("q", query);
    let html = self.ollama_page(url)?;
    links(&html, "/library/", false)
  }

  pub fn ollama_tags(&self, model: &str) -> Result<Vec<String>> {
    Ok(
      self
        .ollama_tag_details(model)?
        .into_iter()
        .map(|row| row.0)
        .collect(),
    )
  }

  pub fn ollama_tag_details(&self, model: &str) -> Result<Vec<(String, String)>> {
    let mut url = Url::parse("https://ollama.com/library/")?;
    url
      .path_segments_mut()
      .map_err(|()| "Invalid Ollama URL")?
      .pop_if_empty()
      .extend([model, "tags"]);
    let html = self.ollama_page(url)?;
    let tags = links(&html, "/library/", true)?;
    let document = Html::parse_document(&html);
    let selector = Selector::parse("a[href]").map_err(|error| error.to_string())?;
    let mut metadata = std::collections::HashMap::<String, String>::new();
    for link in document.select(&selector) {
      if let Some(name) = link
        .value()
        .attr("href")
        .and_then(|href| href.strip_prefix("/library/"))
        && name.contains(':')
        && !metadata.contains_key(name)
      {
        let details = link
          .text()
          .flat_map(str::split_whitespace)
          .collect::<Vec<_>>()
          .join(" ");
        metadata.insert(name.into(), details);
      }
    }
    Ok(
      tags
        .into_iter()
        .map(|tag| {
          let text = metadata.remove(&tag).unwrap_or_default();
          let details = text.strip_prefix(&tag).unwrap_or(&text).trim().to_owned();
          (tag, details)
        })
        .collect(),
    )
  }
}

fn hub_repo_url(id: &str, api: bool) -> Result<Url> {
  let (namespace, model) = id
    .split_once('/')
    .ok_or("Expected a namespace/model identifier")?;
  if [namespace, model].iter().any(|part| {
    part.is_empty()
      || matches!(*part, "." | "..")
      || !part
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
  }) {
    return Err("Invalid repository identifier".into());
  }
  let mut url = Url::parse("https://huggingface.co/")?;
  let mut segments = url.path_segments_mut().map_err(|()| "Invalid Hub URL")?;
  segments.pop_if_empty();
  if api {
    segments.extend(["api", "models"]);
  }
  segments.extend([namespace, model]);
  drop(segments);
  Ok(url)
}

fn trusted(url: &Url, host: &str) -> bool {
  url.scheme() == "https"
    && url.host_str() == Some(host)
    && url.username().is_empty()
    && url.password().is_none()
    && url.port().is_none()
}

fn next_link(value: &str) -> Option<Url> {
  let (target, _) = value
    .split(',')
    .find(|item| item.contains("rel=\"next\""))?
    .split_once('>')?;
  Url::parse(target.trim().strip_prefix('<')?).ok()
}

fn links(html: &str, prefix: &str, tags: bool) -> Result<Vec<String>> {
  let document = Html::parse_document(html);
  let selector = Selector::parse("a[href]").map_err(|error| error.to_string())?;
  let mut seen = std::collections::HashSet::new();
  let items: Vec<_> = document
    .select(&selector)
    .filter_map(|link| link.value().attr("href")?.strip_prefix(prefix))
    .filter(|item| {
      !item.is_empty()
        && !item.contains(['/', '?', '#'])
        && item.contains(':') == tags
        && !item.ends_with("-cloud")
        && !item.ends_with(":cloud")
    })
    .filter(|item| seen.insert(*item))
    .map(str::to_owned)
    .collect();
  if items.is_empty() && document.select(&selector).next().is_none() {
    return Err("The Ollama catalog response did not contain recognizable links".into());
  }
  Ok(items)
}

impl Catalog {
  /// Fetch a single GGUF file to an app-owned path. A partial file is never exposed as a model.
  pub fn download_gguf(
    &self,
    repository: &str,
    revision: &str,
    file: &str,
    directory: &std::path::Path,
    canceled: &std::sync::atomic::AtomicBool,
    mut progress: impl FnMut(u64, Option<u64>),
  ) -> Result<std::path::PathBuf> {
    use std::io::{Read, Write};
    use std::os::unix::fs::OpenOptionsExt;

    let components: Vec<_> = file.split('/').collect();
    let basename = components.last().copied().ok_or("Missing GGUF filename")?;
    if components
      .iter()
      .any(|part| part.is_empty() || matches!(*part, "." | ".."))
      || !basename.to_ascii_lowercase().ends_with(".gguf")
      || revision.len() != 40
      || !revision.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
      return Err("Expected a valid GGUF filename and pinned Hub revision".into());
    }
    let mut url = hub_repo_url(repository, false)?;
    url
      .path_segments_mut()
      .map_err(|()| "Invalid Hub repository")?
      .extend(["resolve", revision])
      .extend(components.iter().copied());
    let directory = directory.join(repository).join(revision);
    std::fs::create_dir_all(&directory)?;
    let target = directory.join(components.iter().collect::<std::path::PathBuf>());
    let directory = target.parent().ok_or("Missing model directory")?;
    std::fs::create_dir_all(directory)?;
    if target.is_file() {
      return Ok(target);
    }

    let partial = target.with_extension("gguf.part");
    let mut file = std::fs::OpenOptions::new()
      .read(true)
      .append(true)
      .create(true)
      .mode(0o600)
      .custom_flags(libc::O_NOFOLLOW)
      .open(&partial)?;
    // SAFETY: flock takes the live file descriptor and does not retain pointers.
    if unsafe {
      libc::flock(
        std::os::fd::AsRawFd::as_raw_fd(&file),
        libc::LOCK_EX | libc::LOCK_NB,
      )
    } != 0
    {
      return Err(std::io::Error::last_os_error().into());
    }
    if target.is_file() {
      return Ok(target);
    }
    let executor = tokio::runtime::Builder::new_current_thread()
      .enable_all()
      .build()?;
    let transfer = async {
      let client = reqwest::Client::builder()
        .user_agent("ARGVUS Ferret")
        .connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
      let mut offset = file.metadata()?.len();
      let mut response = None;
      for _ in 0..5 {
        let mut request = client
          .get(url.clone())
          .timeout(Duration::from_secs(6 * 60 * 60));
        if trusted(&url, "huggingface.co")
          && let Ok(token) = std::env::var("HF_TOKEN")
        {
          request = request.bearer_auth(token);
        }
        if offset > 0 {
          request = request.header(header::RANGE, format!("bytes={offset}-"));
        }
        let reply = request.send().await.map_err(reqwest::Error::without_url)?;
        if reply.status() == reqwest::StatusCode::RANGE_NOT_SATISFIABLE && offset > 0 {
          file.set_len(0)?;
          offset = 0;
          continue;
        }
        if !reply.status().is_redirection() {
          response = Some(
            reply
              .error_for_status()
              .map_err(reqwest::Error::without_url)?,
          );
          break;
        }
        let location = reply
          .headers()
          .get(header::LOCATION)
          .ok_or("Missing download redirect")?
          .to_str()?;
        url = url.join(location)?;
        if url.scheme() != "https"
          || !url.username().is_empty()
          || url.password().is_some()
          || url.host_str().is_none()
        {
          return Err("Unsafe Hugging Face download redirect".into());
        }
        let host = url.host_str().unwrap_or_default();
        if host != "huggingface.co"
          && !host.ends_with(".huggingface.co")
          && !host.ends_with(".hf.co")
        {
          return Err("Unrecognized Hugging Face download host".into());
        }
      }
      let mut response = response.ok_or("Too many download redirects")?;
      let total = if response.status() == reqwest::StatusCode::PARTIAL_CONTENT {
        let range = response
          .headers()
          .get(header::CONTENT_RANGE)
          .ok_or("Missing download content range")?
          .to_str()?;
        let (start, total) = range
          .strip_prefix("bytes ")
          .and_then(|range| range.split_once('/'))
          .ok_or("Invalid download content range")?;
        let start = start
          .split_once('-')
          .ok_or("Invalid download range")?
          .0
          .parse::<u64>()?;
        if start != offset {
          return Err("Download resumed at an unexpected offset".into());
        }
        Some(total.parse::<u64>()?)
      } else {
        file.set_len(0)?;
        offset = 0;
        response.content_length()
      };
      if let Some(total) = total
        && total.saturating_sub(offset) > free_bytes(directory)?
      {
        return Err("Insufficient disk space for this GGUF file".into());
      }
      progress(offset, total);
      while let Some(chunk) = response
        .chunk()
        .await
        .map_err(reqwest::Error::without_url)?
      {
        file.write_all(&chunk)?;
        offset += chunk.len() as u64;
        progress(offset, total);
      }
      Ok::<_, Error>((offset, total))
    };
    let (offset, total) = executor.block_on(async {
      tokio::select! {
        biased;
        () = crate::inference::wait_cancel(canceled) => Err("Download canceled".into()),
        result = transfer => result,
      }
    })?;
    if total.is_some_and(|expected| offset != expected) {
      return Err("GGUF download ended at an unexpected length".into());
    }
    let mut magic = [0_u8; 4];
    std::fs::File::open(&partial)?.read_exact(&mut magic)?;
    if &magic != b"GGUF" {
      std::fs::remove_file(&partial)?;
      return Err("Downloaded file is not a GGUF model".into());
    }
    file.sync_all()?;
    std::fs::rename(&partial, &target)?;
    std::fs::File::open(directory)?.sync_all()?;
    Ok(target)
  }
}

fn free_bytes(path: &std::path::Path) -> std::io::Result<u64> {
  use std::os::unix::ffi::OsStrExt;
  let path = std::ffi::CString::new(path.as_os_str().as_bytes())?;
  let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
  // SAFETY: path is NUL-terminated and statvfs initializes stats on success.
  let stats = unsafe {
    if libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) != 0 {
      return Err(std::io::Error::last_os_error());
    }
    stats.assume_init()
  };
  Ok(stats.f_bavail.saturating_mul(stats.f_frsize))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn catalog_links_skip_navigation_and_remote_variants() {
    let fixture = r#"<a href="/library/qwen2.5">Model</a>
      <a href="/library/qwen2.5/tags">Tags</a>
      <a href="/library/qwen2.5:0.5b">Local</a>
      <a href="/library/qwen2.5:cloud">Cloud</a>"#;
    assert_eq!(links(fixture, "/library/", false).unwrap(), ["qwen2.5"]);
    assert_eq!(links(fixture, "/library/", true).unwrap(), ["qwen2.5:0.5b"]);
  }

  #[test]
  fn pagination_and_repository_identifiers() {
    assert_eq!(
      next_link(r#"<https://huggingface.co/api/models?cursor=42>; rel="next""#)
        .unwrap()
        .query(),
      Some("cursor=42")
    );
    assert!(hub_repo_url("../model", true).is_err());
  }

  #[test]
  #[ignore = "requires network access and a temporary directory"]
  fn live_catalogs_and_gguf_resume() {
    use std::sync::atomic::AtomicBool;
    let directory =
      std::path::PathBuf::from(std::env::var_os("ARGVUS_TEST_MODEL_DIRECTORY").unwrap());
    let catalog = Catalog::new().unwrap();
    let id = "aladar/llama-2-tiny-random-GGUF";
    let repository = catalog.hub_repository(id).unwrap();
    let revision = repository.sha.unwrap();
    let model = catalog
      .hub_files(id, &revision, None)
      .unwrap()
      .items
      .into_iter()
      .next()
      .unwrap();
    assert!(
      catalog
        .hub_search("llama-2-tiny-random", "downloads", None)
        .unwrap()
        .items
        .iter()
        .any(|item| item.id == id)
    );
    let cancel = AtomicBool::new(false);
    let path = catalog
      .download_gguf(id, &revision, &model.path, &directory, &cancel, |_, _| {})
      .unwrap();
    assert_eq!(path.metadata().unwrap().len(), model.size);
    let data = std::fs::read(&path).unwrap();
    assert_eq!(&data[..4], b"GGUF");
    std::fs::write(path.with_extension("gguf.part"), &data[..4096]).unwrap();
    std::fs::remove_file(&path).unwrap();
    let resumed = catalog
      .download_gguf(id, &revision, &model.path, &directory, &cancel, |_, _| {})
      .unwrap();
    assert_eq!(std::fs::read(resumed).unwrap(), data);
    assert!(
      catalog
        .ollama_search("qwen2.5")
        .unwrap()
        .iter()
        .any(|item| item == "qwen2.5")
    );
    assert!(
      catalog
        .ollama_tags("qwen2.5")
        .unwrap()
        .iter()
        .any(|item| item == "qwen2.5:0.5b")
    );
  }
}
