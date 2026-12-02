use crate::{Error, Icon, normalize_url};
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use std::{
  fs,
  io::{Cursor, Read},
  time::{Duration, Instant},
};
use url::Url;

pub(crate) const GENERIC: &str = "web-browser";
const MAX_IMAGE: usize = 8 * 1024 * 1024;
const MAX_PAGE: usize = 512 * 1024;

pub(crate) enum Prepared {
  Theme(String),
  Png(Vec<u8>),
}

pub(crate) fn prepare(icon: &Icon, site: &Url) -> Result<Prepared, Error> {
  Ok(match icon {
    Icon::Generic => Prepared::Theme(GENERIC.into()),
    Icon::Theme(name)
      if !name.is_empty()
        && name
          .bytes()
          .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        && !matches!(name.as_str(), "." | "..") =>
    {
      Prepared::Theme(name.clone())
    }
    Icon::Theme(_) => return Err(Error::Icon),
    Icon::File(path) => {
      if !fs::metadata(path)?.is_file() {
        return Err(Error::Icon);
      }
      let bytes = read_limited(fs::File::open(path)?, MAX_IMAGE).ok_or(Error::Icon)?;
      Prepared::Png(decode(&bytes).ok_or(Error::Icon)?.1)
    }
    Icon::Url(address) => {
      let fetch = Fetch::new().ok_or(Error::Icon)?;
      let url = normalize_url(address)?;
      let (_, bytes) = fetch.get(url, MAX_IMAGE).ok_or(Error::Icon)?;
      Prepared::Png(decode(&bytes).ok_or(Error::Icon)?.1)
    }
    Icon::Automatic => {
      discover(site).map_or_else(|| Prepared::Theme(GENERIC.into()), Prepared::Png)
    }
  })
}

fn read_limited(input: impl Read, limit: usize) -> Option<Vec<u8>> {
  let mut bytes = Vec::new();
  input.take(limit as u64 + 1).read_to_end(&mut bytes).ok()?;
  (bytes.len() <= limit).then_some(bytes)
}

struct Fetch {
  client: Client,
  deadline: Instant,
}

fn safe_url(url: &Url) -> bool {
  matches!(url.scheme(), "http" | "https")
    && url.has_host()
    && url.username().is_empty()
    && url.password().is_none()
}

impl Fetch {
  fn new() -> Option<Self> {
    let client = Client::builder()
      .redirect(reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 4
          || !safe_url(attempt.url())
          || attempt.previous().last().is_some_and(|previous| {
            previous.scheme() == "https" && attempt.url().scheme() == "http"
          })
        {
          attempt.error("invalid icon redirect")
        } else {
          attempt.follow()
        }
      }))
      .connect_timeout(Duration::from_secs(3))
      .user_agent("ARGVUS Web Apps")
      .build()
      .ok()?;
    Some(Self {
      client,
      deadline: Instant::now() + Duration::from_secs(12),
    })
  }

  fn get(&self, mut url: Url, limit: usize) -> Option<(Url, Vec<u8>)> {
    if !safe_url(&url) {
      return None;
    }
    url.set_fragment(None);
    let timeout = self.deadline.checked_duration_since(Instant::now())?;
    let response = self
      .client
      .get(url)
      .timeout(timeout.min(Duration::from_secs(4)))
      .send()
      .ok()?
      .error_for_status()
      .ok()?;
    let url = response.url().clone();
    Some((url, read_limited(response, limit)?))
  }
}

fn discover(site: &Url) -> Option<Vec<u8>> {
  let fetch = Fetch::new()?;
  let mut candidates = Vec::new();
  let mut base = site.clone();
  if let Some((page_url, bytes)) = fetch.get(site.clone(), MAX_PAGE) {
    base = page_url;
    let html = Html::parse_document(&String::from_utf8_lossy(&bytes));
    let base_selector = Selector::parse("base[href]").ok()?;
    let links = Selector::parse("link[rel][href]").ok()?;
    let link_base = html
      .select(&base_selector)
      .next()
      .and_then(|entry| base.join(entry.attr("href")?).ok())
      .unwrap_or_else(|| base.clone());
    let mut manifest = None;
    for entry in html.select(&links).take(64) {
      let Some(href) = entry
        .attr("href")
        .and_then(|value| link_base.join(value).ok())
      else {
        continue;
      };
      for rel in entry
        .attr("rel")
        .unwrap_or_default()
        .split_ascii_whitespace()
      {
        match rel.to_ascii_lowercase().as_str() {
          "apple-touch-icon" | "apple-touch-icon-precomposed" | "icon" => {
            candidates.push(href.clone())
          }
          "manifest" if manifest.is_none() => manifest = Some(href.clone()),
          _ => {}
        }
      }
    }
    if let Some((manifest_url, bytes)) = manifest.and_then(|url| fetch.get(url, MAX_PAGE))
      && let Ok(document) = serde_json::from_slice::<serde_json::Value>(&bytes)
      && let Some(icons) = document.get("icons").and_then(|icons| icons.as_array())
    {
      let manifest_icons = icons
        .iter()
        .take(16)
        .filter_map(|icon| manifest_url.join(icon.get("src")?.as_str()?).ok());
      candidates.splice(0..0, manifest_icons);
    }
  }
  candidates.truncate(12);
  for path in ["/apple-touch-icon.png", "/favicon.ico"] {
    if let Ok(url) = base.join(path) {
      candidates.push(url);
    }
  }
  let mut seen = std::collections::HashSet::new();
  let mut best = None;
  for candidate in candidates {
    if !seen.insert(candidate.clone()) {
      continue;
    }
    if let Some((size, png)) = fetch
      .get(candidate, MAX_IMAGE)
      .and_then(|(_, bytes)| decode(&bytes))
      && best.as_ref().is_none_or(|(previous, _)| size > *previous)
    {
      best = Some((size, png));
      if size >= 256 {
        break;
      }
    }
  }
  best.map(|(_, png)| png)
}

fn decode(bytes: &[u8]) -> Option<(u32, Vec<u8>)> {
  use image::{DynamicImage, GenericImageView, ImageFormat, ImageReader, Limits, RgbaImage};
  let mut reader = ImageReader::new(Cursor::new(bytes))
    .with_guessed_format()
    .ok()?;
  let image = if reader.format().is_some() {
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(80 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().ok()?
  } else {
    // Site-controlled SVG must remain self-contained. The default usvg
    // resolver can open local files and decode nested images of arbitrary size.
    let options = resvg::usvg::Options {
      image_href_resolver: resvg::usvg::ImageHrefResolver {
        resolve_data: Box::new(|_, _, _| None),
        resolve_string: Box::new(|_, _| None),
      },
      ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(std::str::from_utf8(bytes).ok()?, &options).ok()?;
    let (width, height) = (tree.size().width(), tree.size().height());
    if width > 4096.0 || height > 4096.0 {
      return None;
    }
    let scale = 256.0 / width.max(height);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(
      (width * scale).ceil() as u32,
      (height * scale).ceil() as u32,
    )?;
    resvg::render(
      &tree,
      resvg::tiny_skia::Transform::from_scale(scale, scale),
      &mut pixmap.as_mut(),
    );
    let pixels = pixmap
      .pixels()
      .iter()
      .flat_map(|pixel| {
        let pixel = pixel.demultiply();
        [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()]
      })
      .collect();
    DynamicImage::ImageRgba8(RgbaImage::from_raw(
      pixmap.width(),
      pixmap.height(),
      pixels,
    )?)
  };
  let (width, height) = image.dimensions();
  if width == 0 || height == 0 || width > 4096 || height > 4096 {
    return None;
  }
  let thumbnail = image.thumbnail(256, 256).into_rgba8();
  let mut canvas = RgbaImage::new(256, 256);
  image::imageops::overlay(
    &mut canvas,
    &thumbnail,
    i64::from((256 - thumbnail.width()) / 2),
    i64::from((256 - thumbnail.height()) / 2),
  );
  let mut png = Cursor::new(Vec::new());
  DynamicImage::ImageRgba8(canvas)
    .write_to(&mut png, ImageFormat::Png)
    .ok()?;
  Some((width.min(height), png.into_inner()))
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::{io::Write, net::TcpListener, thread};

  #[test]
  fn discovers_relative_manifest_icons_and_decodes_actual_content() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
      for (path, body) in [
        ("/path/ui", r#"<link href="manifest.json" rel="manifest">"#),
        (
          "/path/manifest.json",
          r#"{"icons":[{"src":"/icon.png","sizes":"256x256"}]}"#,
        ),
        (
          "/icon.png",
          r#"<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256"><rect width="256" height="256" fill="red"/></svg>"#,
        ),
      ] {
        let (mut stream, _) = listener.accept().unwrap();
        stream
          .set_read_timeout(Some(Duration::from_secs(3)))
          .unwrap();
        let mut request = String::new();
        std::io::BufRead::read_line(&mut std::io::BufReader::new(&stream), &mut request).unwrap();
        assert!(request.starts_with(&format!("GET {path} ")), "{request}");
        write!(
          stream,
          "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
          body.len()
        )
        .unwrap();
      }
    });
    let url = Url::parse(&format!("http://{address}/path/ui")).unwrap();
    let prepared = prepare(&Icon::Automatic, &url).unwrap();
    assert!(matches!(prepared, Prepared::Png(ref png) if png.starts_with(b"\x89PNG")));
    server.join().unwrap();
  }

  #[test]
  fn unavailable_network_falls_back_and_invalid_image_is_rejected() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
    drop(listener);
    assert!(
      matches!(prepare(&Icon::Automatic, &url), Ok(Prepared::Theme(ref name)) if name == GENERIC)
    );
    assert!(decode(b"not an image").is_none());
    assert!(read_limited(&b"oversized"[..], 3).is_none());
  }
}
