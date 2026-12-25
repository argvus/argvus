//! Controlled external-process execution.
//!
//! The runner receives the program and each argument separately; it never passes the
//! request through a shell. This boundary matters because backends may receive
//! names, filters, and paths from the interface. Timeout handling is also centralized
//! here so a missing or stalled tool cannot block the
//! TUI rendering loop.
use std::ffi::OsStr;
use std::io::{self, BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::{
  Arc, Mutex,
  atomic::{AtomicBool, Ordering},
};
use std::thread;
use std::time::{Duration, Instant};

/// Path that test builds start instead of the requested program. It never
/// exists, so spawning fails with `NotFound` before anything runs.
#[cfg(all(feature = "testing", not(test)))]
const DISABLED_PROGRAM: &str = "/nonexistent/argvus-control-center-test-process";

/// Builds the [`Command`] for an external program. Every process the
/// Control Center starts goes through here, directly or through
/// [`SystemProcessRunner`], so the `testing` feature can guarantee that no
/// test runs a system tool (`pkexec`, `pacman`, `systemctl`, `hyprctl`,
/// `argvus-config`...): the spawn fails as if the tool were not installed,
/// which every caller already handles. Without the feature this is
/// `Command::new(program)`.
pub fn command(program: impl AsRef<OsStr>) -> Command {
  #[cfg(all(feature = "testing", not(test)))]
  let program = {
    let _ = program;
    DISABLED_PROGRAM
  };
  Command::new(program)
}

/// How long a request may run when the caller sets no limit. Queries answer in
/// milliseconds; an operation that waits for a person or for the network must
/// choose its own limit, or [`ProcessRequest::no_timeout`].
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// How long a stopped process may take to exit and close its output.
const STOP_GRACE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone)]
pub struct ProcessRequest {
  /// Executable name resolved by the system, without shell interpolation.
  pub program: String,
  /// Structured arguments in the same order in which they are passed to the process.
  pub args: Vec<String>,
  /// Environment overrides passed directly to the child process.
  pub env: Vec<(String, String)>,
  /// Deadline for terminating the operation; [`DEFAULT_TIMEOUT`] unless the
  /// caller chooses another one. `None` waits for as long as it takes.
  pub timeout: Option<Duration>,
  /// Maximum captured bytes per stream; the pipe is still drained beyond this limit.
  pub output_limit: Option<usize>,
  /// Bytes written to the standard input of the child, which is closed after them.
  /// Without it the child reads an empty, closed input.
  pub stdin: Option<ProcessInput>,
}

/// Bytes for the standard input of a child process.
///
/// Arguments of any process are readable by every local user in `/proc`, so
/// secrets (passwords, private keys) travel through the standard input instead.
/// `Debug` shows only the length, so logging a request never leaks them.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ProcessInput(Vec<u8>);

impl ProcessInput {
  /// The bytes written to the child.
  pub fn as_bytes(&self) -> &[u8] {
    &self.0
  }
}

impl std::fmt::Debug for ProcessInput {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(formatter, "ProcessInput(<{} bytes>)", self.0.len())
  }
}

impl ProcessRequest {
  pub fn new(program: impl Into<String>) -> Self {
    Self {
      program: program.into(),
      args: Vec::new(),
      env: Vec::new(),
      timeout: Some(DEFAULT_TIMEOUT),
      output_limit: None,
      stdin: None,
    }
  }

  pub fn arg(mut self, value: impl Into<String>) -> Self {
    self.args.push(value.into());
    self
  }

  /// Adds an environment override without invoking a shell.
  pub fn env(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
    self.env.push((name.into(), value.into()));
    self
  }

  pub fn timeout(mut self, timeout: Duration) -> Self {
    self.timeout = Some(timeout);
    self
  }

  /// Waits for as long as the operation takes. Only for operations that ask for
  /// a password or whose interruption would leave the system half changed.
  pub fn no_timeout(mut self) -> Self {
    self.timeout = None;
    self
  }

  /// Reject output exceeding this many bytes per stream.
  pub fn output_limit(mut self, bytes: usize) -> Self {
    self.output_limit = Some(bytes);
    self
  }

  /// Writes `input` to the standard input of the child and then closes it.
  pub fn stdin(mut self, input: impl Into<Vec<u8>>) -> Self {
    self.stdin = Some(ProcessInput(input.into()));
    self
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOutput {
  /// Standard output preserved as bytes so each backend can choose its decoding.
  pub stdout: Vec<u8>,
  /// Error output kept separate from data output for diagnosis without polluting the UI.
  pub stderr: Vec<u8>,
  /// Exit code when the process finished normally.
  pub status: Option<i32>,
  /// Indicates that the runner terminated the process after the configured deadline.
  pub timed_out: bool,
  /// The job cancellation token, rather than the deadline, stopped the process.
  pub cancelled: bool,
}

#[derive(Debug)]
pub enum ProcessError {
  Io(io::Error),
  EmptyProgram,
  OutputLimit,
  /// The process was told to stop but part of it is still running, which
  /// happens once `pkexec` has raised its privileges. The result is unknown.
  StillRunning,
}

impl std::fmt::Display for ProcessError {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::Io(error) => write!(formatter, "process failed: {error}"),
      Self::EmptyProgram => formatter.write_str("process program cannot be empty"),
      Self::OutputLimit => formatter.write_str("process output exceeded the configured limit"),
      Self::StillRunning => formatter.write_str(
        "the operation could not be stopped and may still be running; its result is unknown",
      ),
    }
  }
}

impl std::error::Error for ProcessError {}

#[derive(Debug, Default)]
pub struct LiveProcess {
  /// State shared by stdout/stderr readers and the rendering thread.
  inner: Arc<LiveInner>,
}
#[derive(Debug, Default)]
struct LiveInner {
  /// Lines already received, kept in order for incremental display.
  lines: Mutex<LiveBuffer>,
  /// Atomic signal that avoids blocking readers during shutdown.
  finished: AtomicBool,
  truncated: AtomicBool,
}

const LIVE_BYTES: usize = 4 * 1024 * 1024;
const LIVE_LINES: usize = 10000;
const LIVE_LINE_BYTES: usize = 64 * 1024;
const LIVE_CAPTURE_BYTES: usize = 8 * 1024 * 1024;
#[derive(Debug, Default)]
struct LiveBuffer {
  lines: Vec<String>,
  text: String,
}

/// Part of a [`LiveProcess`] output that is on the screen.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LiveWindow {
  pub text: String,
  /// Rows of the first line of `text` that are above the screen.
  pub skip: u16,
  /// Rows of the whole output.
  pub total: usize,
}

impl LiveProcess {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn push_line(&self, line: &str) {
    let sanitized = crate::sanitize::terminal_text(line);
    if let Ok(mut buffer) = self.inner.lines.lock() {
      for line in sanitized.lines() {
        if buffer.lines.len() >= LIVE_LINES {
          self.inner.truncated.store(true, Ordering::Release);
          break;
        }
        let separator = usize::from(!buffer.lines.is_empty());
        if buffer.text.len().saturating_add(separator) > LIVE_BYTES {
          self.inner.truncated.store(true, Ordering::Release);
          break;
        }
        let remaining = LIVE_BYTES.saturating_sub(buffer.text.len() + separator);
        let mut end = line.len().min(remaining).min(LIVE_LINE_BYTES);
        while !line.is_char_boundary(end) {
          end -= 1;
        }
        if end < line.len() {
          self.inner.truncated.store(true, Ordering::Release);
        }
        if end == 0 && !line.is_empty() {
          break;
        }
        if separator > 0 {
          buffer.text.push('\n');
        }
        buffer.text.push_str(&line[..end]);
        buffer.lines.push(line[..end].to_owned());
      }
    }
  }

  pub fn output(&self) -> String {
    self
      .inner
      .lines
      .lock()
      .map(|buffer| buffer.text.clone())
      .unwrap_or_default()
  }

  /// Number of lines received. It only grows, so an unchanged value means that
  /// there is nothing new to draw.
  pub fn line_count(&self) -> usize {
    self
      .inner
      .lines
      .lock()
      .map(|buffer| buffer.lines.len())
      .unwrap_or_default()
  }

  /// Screen rows of the whole output; `rows_of` gives those of one line.
  pub fn rows(&self, rows_of: impl Fn(&str) -> usize) -> usize {
    self
      .inner
      .lines
      .lock()
      .map(|buffer| buffer.lines.iter().map(|line| rows_of(line)).sum())
      .unwrap_or_default()
  }

  /// Copies only the lines that fill `height` rows after the first `scroll`.
  pub fn window(
    &self,
    rows_of: impl Fn(&str) -> usize,
    scroll: usize,
    height: usize,
  ) -> LiveWindow {
    let mut window = LiveWindow::default();
    let Ok(buffer) = self.inner.lines.lock() else {
      return window;
    };
    for line in &buffer.lines {
      let start = window.total;
      window.total += rows_of(line);
      if window.total <= scroll || start >= scroll.saturating_add(height) {
        continue;
      }
      if window.text.is_empty() {
        window.skip = u16::try_from(scroll.saturating_sub(start)).unwrap_or(u16::MAX);
      } else {
        window.text.push('\n');
      }
      window.text.push_str(line);
    }
    window
  }

  /// Copies only complete lines appended after the caller's cursor.
  pub fn lines_since(&self, cursor: &mut usize) -> Vec<String> {
    self
      .inner
      .lines
      .lock()
      .map(|buffer| {
        let lines = buffer.lines.get(*cursor..).unwrap_or_default().to_vec();
        *cursor = buffer.lines.len();
        lines
      })
      .unwrap_or_default()
  }

  pub fn is_truncated(&self) -> bool {
    self.inner.truncated.load(Ordering::Acquire)
  }

  pub fn is_finished(&self) -> bool {
    self.inner.finished.load(Ordering::Acquire)
  }

  pub fn finish(&self) {
    self.inner.finished.store(true, Ordering::Release);
  }
}

impl Clone for LiveProcess {
  fn clone(&self) -> Self {
    Self {
      inner: Arc::clone(&self.inner),
    }
  }
}

pub trait ProcessRunner: Send + Sync {
  fn run(&self, request: &ProcessRequest) -> Result<ProcessOutput, ProcessError>;

  fn run_live(
    &self,
    request: &ProcessRequest,
    _live: &LiveProcess,
  ) -> Result<ProcessOutput, ProcessError> {
    self.run(request)
  }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemProcessRunner;

impl ProcessRunner for SystemProcessRunner {
  fn run(&self, request: &ProcessRequest) -> Result<ProcessOutput, ProcessError> {
    let limit = request.output_limit;
    let reader = move |pipe: Pipe| read_pipe(pipe, limit);
    run_with_readers(request, reader, reader)
  }

  fn run_live(
    &self,
    request: &ProcessRequest,
    live: &LiveProcess,
  ) -> Result<ProcessOutput, ProcessError> {
    let limit = request.output_limit.unwrap_or(LIVE_CAPTURE_BYTES);
    let reader = |live: LiveProcess| {
      move |pipe: Pipe| read_pipe_live_limited(BufReader::new(pipe), &live, limit)
    };
    let output = run_with_readers(request, reader(live.clone()), reader(live.clone()));
    // Also when the program could not start: nothing else will arrive.
    live.finish();
    output
  }
}

type Pipe = Box<dyn io::Read + Send>;

/// Starts the program and reads each pipe with the function given for it.
fn run_with_readers(
  request: &ProcessRequest,
  read_stdout: impl FnOnce(Pipe) -> (Vec<u8>, bool) + Send + 'static,
  read_stderr: impl FnOnce(Pipe) -> (Vec<u8>, bool) + Send + 'static,
) -> Result<ProcessOutput, ProcessError> {
  let _measurement = ProcessMeasurement::new(request);
  if request.program.trim().is_empty() {
    return Err(ProcessError::EmptyProgram);
  }
  let mut child = command(&request.program)
    .process_group(0)
    .args(&request.args)
    .envs(request.env.iter().map(|(name, value)| (name, value)))
    .stdin(stdin_mode(request))
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .map_err(ProcessError::Io)?;
  feed_stdin(&mut child, request);
  let missing = |name: &str| ProcessError::Io(io::Error::other(format!("{name} was not captured")));
  let stdout = child.stdout.take().ok_or_else(|| missing("stdout"))?;
  let stderr = child.stderr.take().ok_or_else(|| missing("stderr"))?;
  // Drain both pipes on dedicated threads so commands with large output
  // (e.g. `pacman -Sl`, which emits hundreds of KB) do not fill the pipe
  // buffer while the parent polls `try_wait`, which would block the child
  // until the timeout kills it.
  let stdout_reader = thread::spawn(move || read_stdout(Box::new(stdout)));
  let stderr_reader = thread::spawn(move || read_stderr(Box::new(stderr)));
  supervise(child, stdout_reader, stderr_reader, request.timeout)
}

/// Pause between two checks of a process. Most queries answer in a few
/// milliseconds, and pages make several in a row.
fn check_pause(elapsed: Duration) -> Duration {
  Duration::from_millis(if elapsed.as_millis() < 50 { 1 } else { 10 })
}

/// A thread that drains one pipe: the bytes kept and whether some were dropped.
type PipeReader = thread::JoinHandle<(Vec<u8>, bool)>;

/// Waits for `child`, stopping it when the job is cancelled or `timeout` ends.
fn supervise(
  mut child: Child,
  stdout: PipeReader,
  stderr: PipeReader,
  timeout: Option<Duration>,
) -> Result<ProcessOutput, ProcessError> {
  // An absolute deadline prevents polling delays from accumulating on each iteration.
  let started = Instant::now();
  let deadline = timeout.map(|timeout| started + timeout);
  loop {
    if let Some(status) = child.try_wait().map_err(ProcessError::Io)? {
      // Managed commands own their process group. Once the parent exits,
      // terminate remaining workers before joining readers of inherited pipes.
      // Services intended to outlive the action must be started by their manager.
      terminate_descendants(child.id());
      return collect(stdout, stderr, status.code(), None);
    }
    let cancelled = crate::jobs::current_cancelled();
    if cancelled || deadline.is_some_and(|value| Instant::now() >= value) {
      return stop(child, stdout, stderr, cancelled);
    }
    thread::sleep(check_pause(started.elapsed()));
  }
}

/// Stops `child` without waiting forever for it: a process running as root
/// ignores the signal and keeps the pipes open.
fn stop(
  mut child: Child,
  stdout: PipeReader,
  stderr: PipeReader,
  cancelled: bool,
) -> Result<ProcessOutput, ProcessError> {
  terminate_descendants(child.id());
  let _ = child.kill();
  let deadline = Instant::now() + STOP_GRACE;
  loop {
    let status = child.try_wait().map_err(ProcessError::Io)?;
    if let Some(status) = status
      && stdout.is_finished()
      && stderr.is_finished()
    {
      // An exit code means that it finished before the signal arrived, so its
      // own result is the true one.
      let interrupted = status.code().is_none().then_some(cancelled);
      return collect(stdout, stderr, status.code(), interrupted);
    }
    if Instant::now() >= deadline {
      // Reaped when it ends; nobody reads its result anymore.
      thread::spawn(move || child.wait());
      return Err(ProcessError::StillRunning);
    }
    thread::sleep(Duration::from_millis(10));
  }
}

/// Joins the readers of a finished process. `interrupted` tells why it was
/// stopped: by a cancelled job (`true`) or by its deadline (`false`).
fn collect(
  stdout: PipeReader,
  stderr: PipeReader,
  status: Option<i32>,
  interrupted: Option<bool>,
) -> Result<ProcessOutput, ProcessError> {
  let (stdout, stdout_exceeded) = stdout.join().unwrap_or_default();
  let (stderr, stderr_exceeded) = stderr.join().unwrap_or_default();
  if stdout_exceeded || stderr_exceeded {
    return Err(ProcessError::OutputLimit);
  }
  Ok(ProcessOutput {
    stdout,
    stderr,
    status,
    timed_out: interrupted == Some(false),
    cancelled: interrupted == Some(true),
  })
}

/// [`Command::output`] and [`Command::status`] with [`DEFAULT_TIMEOUT`], for
/// callers that build a [`Command`] themselves. The input is closed. Processes
/// that the command leaves in the background on purpose keep running.
pub trait BoundedCommand {
  /// Captures the output, like [`Command::output`].
  fn bounded_output(&mut self) -> io::Result<Output>;
  /// Discards the output, which would otherwise be drawn over the interface.
  fn bounded_status(&mut self) -> io::Result<ExitStatus>;
}

impl BoundedCommand for Command {
  fn bounded_output(&mut self) -> io::Result<Output> {
    run_bounded(
      self.stdout(Stdio::piped()).stderr(Stdio::piped()),
      DEFAULT_TIMEOUT,
    )
  }

  fn bounded_status(&mut self) -> io::Result<ExitStatus> {
    run_bounded(
      self.stdout(Stdio::null()).stderr(Stdio::null()),
      DEFAULT_TIMEOUT,
    )
    .map(|output| output.status)
  }
}

fn run_bounded(command: &mut Command, timeout: Duration) -> io::Result<Output> {
  let mut child = command.process_group(0).stdin(Stdio::null()).spawn()?;
  let started = Instant::now();
  let stdout = child
    .stdout
    .take()
    .map(|pipe| thread::spawn(move || read_pipe(pipe, None)));
  let stderr = child
    .stderr
    .take()
    .map(|pipe| thread::spawn(move || read_pipe(pipe, None)));
  let drained = |reader: &Option<PipeReader>| reader.as_ref().is_none_or(PipeReader::is_finished);
  let bytes = |reader: Option<PipeReader>| {
    reader
      .and_then(|reader| reader.join().ok())
      .unwrap_or_default()
      .0
  };
  loop {
    if let Some(status) = child.try_wait()?
      && drained(&stdout)
      && drained(&stderr)
    {
      return Ok(Output {
        status,
        stdout: bytes(stdout),
        stderr: bytes(stderr),
      });
    }
    let elapsed = started.elapsed();
    if elapsed >= timeout || crate::jobs::current_cancelled() {
      terminate_descendants(child.id());
      thread::spawn(move || child.wait());
      return Err(io::Error::new(
        io::ErrorKind::TimedOut,
        format!("no answer after {} s", elapsed.as_secs()),
      ));
    }
    thread::sleep(check_pause(elapsed));
  }
}

fn terminate_descendants(pid: u32) {
  if let Ok(pid) = i32::try_from(pid) {
    // Each managed child owns its process group; never target our own group.
    unsafe {
      libc::kill(-pid, libc::SIGKILL);
    }
  }
}

/// Opt-in timings omit arguments, output and environment (which may contain secrets).
struct ProcessMeasurement {
  started: Instant,
  program: String,
  log: Option<std::ffi::OsString>,
}

impl ProcessMeasurement {
  fn new(request: &ProcessRequest) -> Self {
    Self {
      started: Instant::now(),
      program: std::path::Path::new(&request.program)
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned(),
      log: std::env::var_os("ARGVUS_PERFORMANCE_LOG"),
    }
  }
}

impl Drop for ProcessMeasurement {
  fn drop(&mut self) {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    if let Some(path) = &self.log
      && let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
    {
      let _ = writeln!(
        file,
        "program={} elapsed_ms={} cancelled={}",
        crate::sanitize::terminal_text(&self.program),
        self.started.elapsed().as_millis(),
        crate::jobs::current_cancelled()
      );
    }
  }
}

/// A pipe when the request carries input, else a closed, empty input.
fn stdin_mode(request: &ProcessRequest) -> Stdio {
  if request.stdin.is_some() {
    Stdio::piped()
  } else {
    Stdio::null()
  }
}

/// Writes the request input on its own thread, so a child that reads slowly
/// (or not at all) never blocks the deadline loop, and closes the pipe after it.
fn feed_stdin(child: &mut std::process::Child, request: &ProcessRequest) {
  if let (Some(mut pipe), Some(input)) = (child.stdin.take(), request.stdin.clone()) {
    std::thread::spawn(move || {
      use std::io::Write;
      // A child that exits before reading closes the pipe; the exit status
      // reports that failure, not this write.
      let _ = pipe.write_all(input.as_bytes());
    });
  }
}

fn read_pipe(mut pipe: impl std::io::Read, limit: Option<usize>) -> (Vec<u8>, bool) {
  let mut output = Vec::new();
  let mut buffer = [0_u8; 8192];
  let mut exceeded = false;
  while let Ok(count) = pipe.read(&mut buffer) {
    if count == 0 {
      break;
    }
    let remaining = limit.map_or(count, |maximum| {
      maximum.saturating_sub(output.len()).min(count)
    });
    output.extend_from_slice(&buffer[..remaining]);
    exceeded |= remaining < count;
  }
  (output, exceeded)
}

#[cfg(test)]
fn read_pipe_live(pipe: impl BufRead, live: &LiveProcess) -> Vec<u8> {
  read_pipe_live_limited(pipe, live, LIVE_CAPTURE_BYTES).0
}
fn read_pipe_live_limited(
  mut pipe: impl BufRead,
  live: &LiveProcess,
  limit: usize,
) -> (Vec<u8>, bool) {
  let mut output = Vec::new();
  let mut exceeded = false;
  let mut line = Vec::new();
  loop {
    let buffer = match pipe.fill_buf() {
      Ok([]) => break,
      Ok(buffer) => buffer,
      Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
      Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
        thread::sleep(Duration::from_millis(1));
        continue;
      }
      Err(_) => break,
    };
    let retained = buffer.len().min(limit.saturating_sub(output.len()));
    output.extend_from_slice(&buffer[..retained]);
    exceeded |= retained < buffer.len();
    for byte in buffer {
      if matches!(byte, b'\n' | b'\r') {
        if !line.is_empty() {
          live.push_line(&String::from_utf8_lossy(&line));
          line.clear();
        }
      } else {
        line.push(*byte);
        if line.len() == LIVE_LINE_BYTES {
          live.push_line(&String::from_utf8_lossy(&line));
          line.clear();
        }
      }
    }
    let consumed = buffer.len();
    pipe.consume(consumed);
  }
  if !line.is_empty() {
    live.push_line(&String::from_utf8_lossy(&line));
  }
  (output, exceeded)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn every_request_has_a_limit_unless_the_caller_waives_it() {
    assert_eq!(ProcessRequest::new("x").timeout, Some(DEFAULT_TIMEOUT));
    assert_eq!(ProcessRequest::new("x").no_timeout().timeout, None);
  }

  /// `setsid` leaves the process group, as a process out of reach of the
  /// signal does, and keeps the inherited pipes open.
  #[test]
  fn a_process_that_cannot_be_stopped_does_not_block_the_caller() {
    let request = ProcessRequest::new("sh")
      .arg("-c")
      .arg("setsid sleep 8 & wait")
      .timeout(Duration::from_millis(200));
    let started = Instant::now();
    let result = SystemProcessRunner.run(&request);
    assert!(matches!(result, Err(ProcessError::StillRunning)));
    let live = LiveProcess::new();
    let result = SystemProcessRunner.run_live(&request, &live);
    assert!(matches!(result, Err(ProcessError::StillRunning)));
    assert!(live.is_finished());
    assert!(started.elapsed() < Duration::from_secs(7));
  }

  #[test]
  fn an_operation_that_ended_before_the_signal_keeps_its_result() {
    let mut child = Command::new("true").spawn().unwrap();
    while child.try_wait().unwrap().is_none() {
      thread::sleep(Duration::from_millis(5));
    }
    let reader = || thread::spawn(|| (Vec::new(), false));
    let output = stop(child, reader(), reader(), true).unwrap();
    assert_eq!(output.status, Some(0));
    assert!(!output.cancelled);
  }

  #[test]
  fn bounded_commands_report_status_output_and_timeouts() {
    let output = Command::new("sh")
      .args(["-c", "printf out; exit 3"])
      .bounded_output()
      .unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(output.stdout, b"out");
    let mut stuck = Command::new("sleep");
    let error = run_bounded(stuck.arg("30"), Duration::from_millis(50)).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
  }

  #[test]
  fn a_bounded_command_does_not_wait_for_or_stop_what_it_leaves_running() {
    let mark = std::env::temp_dir().join(format!("argvus-bounded-{}", std::process::id()));
    let _ = std::fs::remove_file(&mark);
    let started = Instant::now();
    let status = Command::new("sh")
      .args(["-c", "( sleep 1; touch \"$0\" ) &"])
      .arg(&mark)
      .bounded_status()
      .unwrap();
    assert!(status.success());
    assert!(started.elapsed() < Duration::from_millis(900));
    while !mark.exists() {
      assert!(
        started.elapsed() < Duration::from_secs(10),
        "it was stopped"
      );
      thread::sleep(Duration::from_millis(10));
    }
    let _ = std::fs::remove_file(&mark);
  }

  #[test]
  fn limited_pipe_drains_and_rejects_oversized_output() {
    let data = vec![b'x'; 100_000];
    let (captured, exceeded) = read_pipe(std::io::Cursor::new(data), Some(32));
    assert_eq!(captured.len(), 32);
    assert!(exceeded);
    let (captured, exceeded) = read_pipe(std::io::Cursor::new(b"small"), Some(32));
    assert_eq!(captured, b"small");
    assert!(!exceeded);
  }

  #[test]
  fn stdin_reaches_the_child_and_is_closed_after_it() {
    let output = SystemProcessRunner
      .run(
        &ProcessRequest::new("cat")
          .stdin("set psk secret\n")
          .timeout(Duration::from_secs(5)),
      )
      .unwrap();
    assert_eq!(output.status, Some(0));
    assert_eq!(output.stdout, b"set psk secret\n");
  }

  #[test]
  fn debug_never_shows_the_input() {
    let request = ProcessRequest::new("nmcli").stdin("hunter2");
    let shown = format!("{request:?}");
    assert!(!shown.contains("hunter2"));
    assert!(shown.contains("<7 bytes>"));
  }

  #[test]
  fn timeout_closes_inherited_pipes() {
    let started = Instant::now();
    let output = SystemProcessRunner
      .run(
        &ProcessRequest::new("sh")
          .arg("-c")
          .arg("sleep 30 & wait")
          .timeout(Duration::from_millis(80)),
      )
      .unwrap();
    assert!(output.timed_out);
    assert!(started.elapsed() < Duration::from_secs(10));
  }

  #[test]
  fn completed_parent_does_not_wait_for_background_pipe() {
    let started = Instant::now();
    let output = SystemProcessRunner
      .run(
        &ProcessRequest::new("sh")
          .arg("-c")
          .arg("sleep 30 & exit 0")
          .timeout(Duration::from_secs(1)),
      )
      .unwrap();
    assert_eq!(output.status, Some(0));
    assert!(started.elapsed() < Duration::from_secs(10));
  }

  #[test]
  fn completed_parent_without_timeout_closes_inherited_pipes() {
    let started = Instant::now();
    let output = SystemProcessRunner
      .run(&ProcessRequest::new("sh").arg("-c").arg("sleep 2 & exit 0"))
      .unwrap();
    assert_eq!(output.status, Some(0));
    assert!(started.elapsed() < Duration::from_secs(1));
  }

  #[test]
  fn live_parent_without_timeout_closes_inherited_pipes() {
    let started = Instant::now();
    let output = SystemProcessRunner
      .run_live(
        &ProcessRequest::new("sh").arg("-c").arg("sleep 2 & exit 0"),
        &LiveProcess::new(),
      )
      .unwrap();
    assert_eq!(output.status, Some(0));
    assert!(started.elapsed() < Duration::from_secs(1));
  }

  #[test]
  fn cancelled_query_terminates_process_tree() {
    let manager = crate::jobs::JobManager::default();
    let job = manager.spawn(|_| {
      SystemProcessRunner
        .run(
          &ProcessRequest::new("sh")
            .arg("-c")
            .arg("sleep 30 & wait")
            .timeout(Duration::from_secs(5)),
        )
        .map_err(|e| e.to_string())
    });
    std::thread::sleep(Duration::from_millis(40));
    job.cancel();
    let start = Instant::now();
    loop {
      if let crate::jobs::JobState::Finished(result) = job.try_state() {
        let output = result.unwrap();
        assert!(!output.timed_out);
        assert!(output.cancelled);
        break;
      }
      assert!(start.elapsed() < Duration::from_secs(10));
      std::thread::sleep(Duration::from_millis(5));
    }
  }

  #[test]
  fn cancelled_live_query_is_not_a_timeout() {
    let manager = crate::jobs::JobManager::default();
    let job = manager.spawn(|_| {
      SystemProcessRunner
        .run_live(
          &ProcessRequest::new("sh")
            .arg("-c")
            .arg("sleep 30 & wait")
            .timeout(Duration::from_secs(5)),
          &LiveProcess::new(),
        )
        .map_err(|error| error.to_string())
    });
    std::thread::sleep(Duration::from_millis(40));
    job.cancel();
    let started = Instant::now();
    loop {
      if let crate::jobs::JobState::Finished(result) = job.try_state() {
        let output = result.unwrap();
        assert!(output.cancelled);
        assert!(!output.timed_out);
        break;
      }
      assert!(started.elapsed() < Duration::from_secs(2));
      std::thread::sleep(Duration::from_millis(5));
    }
  }

  #[test]
  fn builds_arguments_without_a_shell() {
    let request = ProcessRequest::new("printf")
      .arg("%s")
      .arg("hello;not-a-command");
    let output = SystemProcessRunner.run(&request).unwrap();
    assert_eq!(output.stdout, b"hello;not-a-command");
  }

  #[test]
  fn passes_environment_without_a_shell() {
    let output = SystemProcessRunner
      .run(
        &ProcessRequest::new("sh")
          .arg("-c")
          .arg("printf '%s' \"$ARGVUS_TEST_VALUE\"")
          .env("ARGVUS_TEST_VALUE", "static-mode"),
      )
      .unwrap();
    assert_eq!(output.stdout, b"static-mode");
  }

  #[test]
  fn rejects_empty_program() {
    assert!(matches!(
      SystemProcessRunner.run(&ProcessRequest::new(" ")),
      Err(ProcessError::EmptyProgram)
    ));
  }

  #[test]
  fn drains_large_stdout_without_deadlocking() {
    let request = ProcessRequest::new("head")
      .arg("-c")
      .arg("500000")
      .arg("/dev/zero")
      .timeout(Duration::from_secs(30));
    let output = SystemProcessRunner.run(&request).unwrap();
    assert_eq!(output.stdout.len(), 500_000);
    assert_eq!(output.status, Some(0));
    assert!(!output.timed_out);
  }

  #[test]
  fn run_live_streams_lines_into_the_sink() {
    let live = LiveProcess::new();
    let request = ProcessRequest::new("printf").arg("%s").arg("alpha\nbeta\n");
    let output = SystemProcessRunner.run_live(&request, &live).unwrap();
    assert_eq!(output.stdout, b"alpha\nbeta\n");
    assert_eq!(output.status, Some(0));
    assert_eq!(live.output(), "alpha\nbeta");
    assert!(live.is_finished());
  }

  #[test]
  fn run_live_captures_stderr_but_only_streams_non_empty_lines() {
    let live = LiveProcess::new();
    let request = ProcessRequest::new("sh")
      .arg("-c")
      .arg("printf 'oops\\n' >&2")
      .timeout(Duration::from_secs(30));
    let output = SystemProcessRunner.run_live(&request, &live).unwrap();
    assert_eq!(output.stderr, b"oops\n");
    assert_eq!(output.stdout, Vec::<u8>::new());
    assert_eq!(live.output(), "oops");
    assert!(live.is_finished());
  }

  #[test]
  fn live_reader_drains_non_utf8_and_progress_bytes() {
    let mut bytes = vec![0xff, b'\n'];
    bytes.extend(std::iter::repeat_n(b'x', 1024 * 1024));
    bytes.extend_from_slice(b"\rnext\rfinal\n");
    let live = LiveProcess::new();
    let captured = read_pipe_live(std::io::Cursor::new(&bytes), &live);
    assert_eq!(captured.len(), bytes.len());
    assert!(captured == bytes);
    assert!(live.output().starts_with("\u{fffd}\n"));
    assert!(live.output().ends_with("\nnext\nfinal"));
  }

  #[test]
  fn live_process_captures_large_non_utf8_output_without_stalling() {
    let request = ProcessRequest::new("sh")
      .arg("-c")
      .arg("printf '\\377\\n'; head -c 1048576 /dev/zero")
      .timeout(Duration::from_secs(5));
    let output = SystemProcessRunner
      .run_live(&request, &LiveProcess::new())
      .unwrap();
    assert_eq!(output.status, Some(0));
    assert!(!output.timed_out);
    assert_eq!(output.stdout.len(), 1048578);
    assert_eq!(output.stdout[0], 0xff);
  }

  #[test]
  fn live_reader_retries_interrupted_reads() {
    struct InterruptedOnce {
      cursor: std::io::Cursor<Vec<u8>>,
      interrupted: bool,
    }
    impl std::io::Read for InterruptedOnce {
      fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        std::io::Read::read(&mut self.cursor, buffer)
      }
    }
    impl BufRead for InterruptedOnce {
      fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if !self.interrupted {
          self.interrupted = true;
          return Err(io::ErrorKind::Interrupted.into());
        }
        self.cursor.fill_buf()
      }
      fn consume(&mut self, amount: usize) {
        self.cursor.consume(amount);
      }
    }
    let live = LiveProcess::new();
    let pipe = InterruptedOnce {
      cursor: std::io::Cursor::new(b"first\rsecond".to_vec()),
      interrupted: false,
    };
    assert_eq!(read_pipe_live(pipe, &live), b"first\rsecond");
    assert_eq!(live.output(), "first\nsecond");
  }

  #[test]
  fn live_output_limit_is_enforced_after_draining() {
    let live = LiveProcess::new();
    let request = ProcessRequest::new("sh")
      .arg("-c")
      .arg("head -c 4096 /dev/zero")
      .output_limit(32)
      .timeout(Duration::from_secs(5));
    assert!(matches!(
      SystemProcessRunner.run_live(&request, &live),
      Err(ProcessError::OutputLimit)
    ));
    assert!(live.is_finished());
  }

  #[test]
  fn live_lines_are_sanitized_before_storage() {
    let live = LiveProcess::new();
    live.push_line("\x1b[31mred\x1b[0m");
    assert_eq!(live.output(), "red");
  }

  #[test]
  fn live_buffer_bounds_lines_and_serves_only_new_lines() {
    let live = LiveProcess::new();
    let mut cursor = 0;
    live.push_line("first");
    assert_eq!(live.lines_since(&mut cursor), ["first"]);
    assert!(live.lines_since(&mut cursor).is_empty());
    for _ in 0..LIVE_LINES {
      live.push_line("next");
    }
    assert!(live.is_truncated());
    assert_eq!(live.output().lines().count(), LIVE_LINES);
    assert!(live.output().len() <= LIVE_BYTES);
  }

  #[test]
  fn run_live_default_falls_back_to_buffered_run() {
    #[derive(Debug, Default)]
    struct RecordingRunner(std::sync::Mutex<Option<ProcessRequest>>);
    impl ProcessRunner for RecordingRunner {
      fn run(&self, request: &ProcessRequest) -> Result<ProcessOutput, ProcessError> {
        *self.0.lock().unwrap() = Some(request.clone());
        Ok(ProcessOutput {
          stdout: b"recorded".to_vec(),
          stderr: Vec::new(),
          status: Some(0),
          timed_out: false,
          cancelled: false,
        })
      }
    }
    let runner = RecordingRunner::default();
    let live = LiveProcess::new();
    let request = ProcessRequest::new("echo").arg("hello");
    let output = runner.run_live(&request, &live).unwrap();
    assert_eq!(output.stdout, b"recorded");
    assert!(live.output().is_empty());
    assert!(!live.is_finished());
    assert_eq!(runner.0.lock().unwrap().clone().unwrap().args, ["hello"]);
  }

  #[test]
  fn a_live_program_that_cannot_start_is_finished() {
    for program in ["", "/nonexistent/argvus-program"] {
      let live = LiveProcess::new();
      let result = SystemProcessRunner.run_live(&ProcessRequest::new(program), &live);
      assert!(result.is_err() && live.is_finished(), "{program}");
    }
  }

  #[test]
  fn a_window_copies_only_the_visible_lines() {
    let live = LiveProcess::new();
    for line in ["aa", "bbbbbb", "cc", "dd"] {
      live.push_line(line);
    }
    let rows_of = |line: &str| line.len().div_ceil(2).max(1);
    assert_eq!((live.line_count(), live.rows(rows_of)), (4, 6));
    let window = |scroll, height| live.window(rows_of, scroll, height);
    assert_eq!(window(0, 1).text, "aa");
    let middle = window(2, 3);
    assert_eq!((middle.text.as_str(), middle.skip), ("bbbbbb\ncc", 1));
    assert_eq!(middle.total, 6);
    assert_eq!(window(4, 9).text, "cc\ndd");
    assert_eq!(window(6, 9).text, "");
  }
}
