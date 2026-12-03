//! Semantic announcements for the optional accessible terminal.
use std::{cell::RefCell, os::unix::net::UnixDatagram};

#[derive(Default)]
struct Frame {
  parts: Option<Vec<String>>,
  previous: String,
}

thread_local! {
  static FRAME: RefCell<Frame> = RefCell::default();
}

pub fn begin() {
  if std::env::var_os("ARGVUS_ACCESSIBLE_TUI_SOCKET").is_some() {
    FRAME.with_borrow_mut(|frame| frame.parts = Some(Vec::new()));
  }
}

pub(crate) fn active() -> bool {
  FRAME.with_borrow(|frame| frame.parts.is_some())
}

pub fn add(text: &str) {
  if !text.is_empty() {
    FRAME.with_borrow_mut(|frame| {
      if let Some(parts) = &mut frame.parts {
        parts.push(text.to_owned());
      }
    });
  }
}

pub fn finish() {
  FRAME.with_borrow_mut(|frame| {
    let Some(parts) = frame.parts.take() else {
      return;
    };
    let message = parts.join(". ");
    if message == frame.previous || message.len() > 4096 {
      return;
    }
    frame.previous = message;
    if !frame.previous.is_empty()
      && let Some(path) = std::env::var_os("ARGVUS_ACCESSIBLE_TUI_SOCKET")
      && let Ok(socket) = UnixDatagram::unbound()
    {
      let _ = socket.set_nonblocking(true);
      let _ = socket.send_to(frame.previous.as_bytes(), std::path::Path::new(&path));
    }
  });
}
