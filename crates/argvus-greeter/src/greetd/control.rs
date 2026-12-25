//! Cancellation shared by the login screen and the greetd worker.
//!
//! The worker blocks while PAM works, so a command in its queue cannot stop an
//! attempt. The login screen cancels through this handle instead: it closes the
//! attempt's socket, which wakes the worker.

use std::{
  io,
  net::Shutdown,
  os::unix::net::UnixStream,
  sync::{Arc, Mutex, MutexGuard, PoisonError},
};

/// Identifies one login attempt. Later attempts have higher values, so an
/// answer or event of an abandoned attempt never reaches the current one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct AttemptId(u64);

impl AttemptId {
  pub fn next(self) -> Self {
    Self(self.0 + 1)
  }
}

#[derive(Debug, Default)]
struct ControlState {
  /// The newest cancelled attempt; the ones before it are over as well.
  cancelled: AttemptId,
  /// The newest attempt whose session is being started.
  committed: AttemptId,
  /// The socket of the attempt in progress.
  stream: Option<UnixStream>,
}

/// Decides, under one lock, whether an attempt is cancelled or starts its
/// session, so a session never starts after the user gave the attempt up.
#[derive(Debug, Clone, Default)]
pub struct AttemptControl(Arc<Mutex<ControlState>>);

impl AttemptControl {
  /// Cancels `attempt` and wakes the worker if it waits for greetd. Returns
  /// `false` when the session is already being started.
  pub fn cancel(&self, attempt: AttemptId) -> bool {
    let mut state = self.state();
    if state.committed >= attempt {
      return false;
    }
    state.cancelled = state.cancelled.max(attempt);
    if let Some(stream) = state.stream.take() {
      // An error means that greetd has already closed the connection.
      let _ = stream.shutdown(Shutdown::Both);
    }
    true
  }

  pub(super) fn is_cancelled(&self, attempt: AttemptId) -> bool {
    self.state().cancelled >= attempt
  }

  /// Registers the socket that `cancel` closes.
  pub(super) fn attach(&self, attempt: AttemptId, stream: &UnixStream) -> io::Result<()> {
    let registered = stream.try_clone()?;
    let mut state = self.state();
    if state.cancelled >= attempt {
      return registered.shutdown(Shutdown::Both);
    }
    state.stream = Some(registered);
    Ok(())
  }

  /// Makes `attempt` final before its session starts. Returns `false` when it
  /// was cancelled first.
  pub fn commit(&self, attempt: AttemptId) -> bool {
    let mut state = self.state();
    if state.cancelled >= attempt {
      return false;
    }
    state.committed = attempt;
    state.stream = None;
    true
  }

  /// Forgets the socket of an attempt that ended, so greetd sees it close.
  pub(super) fn detach(&self) {
    self.state().stream = None;
  }

  /// Every update leaves the state consistent, so a panic elsewhere while the
  /// lock was held does not invalidate it.
  fn state(&self) -> MutexGuard<'_, ControlState> {
    self.0.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
