//! On-demand microphone capture and offline transcription.

use std::{
  ffi::OsString,
  fs,
  path::{Path, PathBuf},
  process::{Child, Command, ExitCode, Stdio},
  time::{Duration, Instant},
};

use argvus_config_core::ConfigStore;
use argvus_i18n::Lang;
use gtk::prelude::*;
use gtk4_layer_shell::{Edge, Layer, LayerShell};

use crate::exec::{Failure, Outcome, env_nonempty, find_on_path};

const UNIT: &str = "argvus-dictation.service";
const LANGUAGE: &str = "/extensions/dictation_language";
const USAGE: &str =
  "argvus dictation start|stop|toggle|cancel|status|language [auto|en|pt]|model import FILE";

pub(crate) fn run(arguments: &[OsString]) -> Outcome {
  if arguments == ["status", "--taskbar"] {
    let state = runtime()
      .ok()
      .and_then(|path| fs::read_to_string(path.join("status")).ok());
    return crate::assistive_tools::taskbar(false, state.as_deref().unwrap_or("idle"));
  }
  crate::assistive_tools::require_package()?;
  match arguments {
    [action] if action == "--result-tui" => {
      let directory = runtime()?;
      if fs::read_to_string(directory.join("status")).ok().as_deref() != Some("ready") {
        return Err(Failure::new(USAGE));
      }
      let text = fs::read_to_string(directory.join("transcript.txt")).map_err(Failure::new)?;
      return crate::dictation_result::tui(&text, crate::dictation_result::title(lang()), lang());
    }
    [action] if action == "--help" || action == "-h" => println!("{USAGE}"),
    [action] if action == "start" => start()?,
    [action] if action == "stop" => request_stop()?,
    [action] if action == "cancel" => systemctl("stop")?,
    [action] if action == "toggle" => {
      match fs::read_to_string(runtime()?.join("status")).as_deref() {
        Ok("recording") => request_stop()?,
        Ok("starting" | "transcribing" | "ready") => {}
        _ => start()?,
      }
    }
    [action] if action == "status" => {
      let path = runtime()?.join("status");
      match fs::read_to_string(path) {
        Ok(status) => println!("{status}"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => println!("idle"),
        Err(error) => return Err(Failure::new(error)),
      }
    }
    [action, code] if action == "language" => {
      let code = code
        .to_str()
        .filter(|code| valid_language(code))
        .ok_or_else(|| Failure::new(USAGE))?;
      ConfigStore::from_environment()
        .and_then(|store| store.update(LANGUAGE, serde_json::json!(code)))
        .map_err(Failure::new)?;
    }
    [action, operation, file] if action == "model" && operation == "import" => {
      import_model(Path::new(file))?;
    }
    [action] if action == "--worker" => {
      let microphone = match default_microphone() {
        Ok(Some(microphone)) => microphone,
        Ok(None) => return Err(notify_failure("microphone_muted")),
        Err(error) => {
          notify_failure("failed");
          return Err(error);
        }
      };
      if let Err(error) = worker(&microphone) {
        notify_failure("failed");
        return Err(error);
      }
    }
    _ => return Err(Failure::with_code(USAGE, 64)),
  }
  Ok(ExitCode::SUCCESS)
}

fn runtime() -> Result<PathBuf, Failure> {
  env_nonempty("XDG_RUNTIME_DIR")
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
    .map(|path| path.join("argvus-dictation"))
    .ok_or_else(|| Failure::new("XDG_RUNTIME_DIR"))
}

fn user_model_path() -> Result<PathBuf, Failure> {
  let data = env_nonempty("XDG_DATA_HOME")
    .map(PathBuf::from)
    .or_else(|| env_nonempty("HOME").map(|home| PathBuf::from(home).join(".local/share")))
    .filter(|path| path.is_absolute())
    .ok_or_else(|| Failure::new("XDG_DATA_HOME"))?;
  Ok(data.join("argvus/dictation/ggml-base.bin"))
}

fn model_path() -> Result<PathBuf, Failure> {
  let system_model =
    crate::paths::Layout::from_environment()?.system_config("assistive-tools/models/ggml-base.bin");
  select_model(user_model_path().ok(), system_model)
}

fn select_model(user_model: Option<PathBuf>, system_model: PathBuf) -> Result<PathBuf, Failure> {
  if let Some(path) = user_model.filter(|path| path.is_file()) {
    return Ok(path);
  }
  if system_model.is_file() {
    return Ok(system_model);
  }
  Err(Failure::new(system_model.display()))
}

fn import_model(source: &Path) -> Result<(), Failure> {
  use std::io::Read;
  let mut input = fs::File::open(source).map_err(Failure::new)?;
  let mut magic = [0; 4];
  input.read_exact(&mut magic).map_err(Failure::new)?;
  if magic != 0x67676d6cu32.to_le_bytes() {
    return Err(Failure::new("ggml-base.bin"));
  }
  let destination = user_model_path()?;
  let directory = destination
    .parent()
    .ok_or_else(|| Failure::new("XDG_DATA_HOME"))?;
  fs::create_dir_all(directory).map_err(Failure::new)?;
  let mut temporary = tempfile::NamedTempFile::new_in(directory).map_err(Failure::new)?;
  use std::io::{Seek, SeekFrom};
  input.seek(SeekFrom::Start(0)).map_err(Failure::new)?;
  std::io::copy(&mut input, &mut temporary).map_err(Failure::new)?;
  temporary.persist(destination).map_err(Failure::new)?;
  Ok(())
}

fn valid_language(code: &str) -> bool {
  matches!(code, "auto" | "en" | "pt")
}

fn start() -> Result<(), Failure> {
  for program in ["pactl", "pw-record", "whisper-cli"] {
    if find_on_path(program).is_none() {
      return Err(Failure::new(program));
    }
  }
  model_path()?;
  runtime()?;
  let executable = std::env::current_exe().map_err(Failure::new)?;
  let mut command = Command::new("systemd-run");
  command.args([
    "--user",
    "--quiet",
    "--collect",
    "--unit",
    UNIT,
    "--property=PartOf=graphical-session.target argvus-session.target",
    "--property=RuntimeDirectory=argvus-dictation",
    "--property=RuntimeDirectoryMode=0700",
  ]);
  for key in [
    "WAYLAND_DISPLAY",
    "XDG_RUNTIME_DIR",
    "XDG_DATA_HOME",
    "XDG_CONFIG_HOME",
    "ARGVUS_CONFIG_HOME",
    "ARGVUS_SYSTEM_CONFIG",
    "ARGVUS_I18N_DIR",
    "LANG",
    "LC_ALL",
    "PATH",
  ] {
    if let Some(value) = env_nonempty(key) {
      let mut assignment = OsString::from(format!("--setenv={key}="));
      assignment.push(value);
      command.arg(assignment);
    }
  }
  checked(command.arg(executable).args(["dictation", "--worker"]))
}

fn systemctl(action: &str) -> Result<(), Failure> {
  checked(Command::new("systemctl").args(["--user", action, UNIT]))
}

fn checked(command: &mut Command) -> Result<(), Failure> {
  let status = command.status().map_err(Failure::new)?;
  if status.success() {
    Ok(())
  } else {
    Err(Failure::new(status))
  }
}

fn request_stop() -> Result<(), Failure> {
  let path = runtime()?.join("capture.sock");
  std::os::unix::net::UnixDatagram::unbound()
    .and_then(|socket| socket.send_to(b"stop", path))
    .map_err(Failure::new)?;
  Ok(())
}

fn default_microphone() -> Result<Option<String>, Failure> {
  let output = Command::new("pactl")
    .arg("get-default-source")
    .output()
    .map_err(Failure::new)?;
  let source = String::from_utf8_lossy(&output.stdout).trim().to_owned();
  if !output.status.success() || source.is_empty() || source.ends_with(".monitor") {
    return Err(Failure::new("pactl get-default-source"));
  }
  let inputs = Command::new("pactl")
    .args(["--format=json", "list", "sources"])
    .output()
    .map_err(Failure::new)?;
  if !inputs.status.success() {
    return Err(Failure::new(inputs.status));
  }
  let inputs: Vec<serde_json::Value> =
    serde_json::from_slice(&inputs.stdout).map_err(Failure::new)?;
  match inputs
    .iter()
    .find(|input| input["name"] == source)
    .and_then(|input| input["mute"].as_bool())
  {
    Some(false) => Ok(Some(source)),
    Some(true) => Ok(None),
    None => Err(Failure::new(
      "pactl: default microphone is missing from the source list",
    )),
  }
}

fn lang() -> Lang {
  Lang::for_domain(&argvus_i18n::user_locale(), "dictation")
}

fn notify_failure(key: &str) -> Failure {
  let lang = lang();
  let message = lang.tr(key);
  let _ = Command::new("notify-send")
    .args(["-a", "ARGVUS", "-i", "audio-input-microphone"])
    .args([lang.tr("title"), message.clone()])
    .status();
  Failure::new(message)
}

fn worker(microphone: &str) -> Result<(), Failure> {
  use std::{cell::Cell, os::unix::net::UnixDatagram, rc::Rc};

  let directory = runtime()?;
  if env_nonempty("RUNTIME_DIRECTORY").as_deref() != Some(directory.as_os_str()) {
    return Err(Failure::new(UNIT));
  }
  let model = model_path()?;
  let document = ConfigStore::from_environment()
    .and_then(|store| store.load_effective())
    .map_err(Failure::new)?;
  let language = document
    .get(LANGUAGE)
    .and_then(serde_json::Value::as_str)
    .filter(|code| valid_language(code))
    .unwrap_or("auto");
  let audio = directory.join("audio.wav");
  let transcript = directory.join("transcript");
  let socket_path = directory.join("capture.sock");
  let socket = UnixDatagram::bind(&socket_path).map_err(Failure::new)?;
  socket.set_nonblocking(true).map_err(Failure::new)?;

  gtk::init().map_err(Failure::new)?;
  if !gtk4_layer_shell::is_supported() {
    return Err(Failure::new("gtk4-layer-shell"));
  }
  let locale = argvus_i18n::user_locale();
  let lang = lang();
  let common = Lang::for_domain(&locale, "common");
  let title = crate::dictation_result::title(lang);
  let indicator = argvus_theme_selector::picker::window("argvus-dictation", title, &locale);
  indicator.set_default_size(420, -1);
  indicator.set_resizable(false);
  indicator.set_layer(Layer::Overlay);
  indicator.set_anchor(Edge::Top, true);
  // Respect the exclusive area reserved by the top taskbar.
  indicator.set_exclusive_zone(0);
  indicator.set_margin(Edge::Top, 12);
  indicator.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::OnDemand);

  let panel = argvus_theme_selector::picker::panel(&indicator, title);
  let label = gtk::Label::builder()
    .label(lang.tr("starting"))
    .accessible_role(gtk::AccessibleRole::Status)
    .build();
  let status = gtk::Box::new(gtk::Orientation::Horizontal, 10);
  status.append(&gtk::Image::from_icon_name(
    "audio-input-microphone-symbolic",
  ));
  status.append(&label);
  panel.append(&status);
  let cancel_label = argvus_i18n::tr(common, "cancel");
  let recording_keys = gtk::Box::new(gtk::Orientation::Vertical, 0);
  argvus_theme_selector::picker::footer(
    &recording_keys,
    &[
      ("Enter", argvus_i18n::tr(lang, "stop")),
      ("Esc", cancel_label),
    ],
  );
  recording_keys.set_visible(false);
  let cancel_keys = gtk::Box::new(gtk::Orientation::Vertical, 0);
  argvus_theme_selector::picker::footer(&cancel_keys, &[("Esc", cancel_label)]);
  panel.append(&recording_keys);
  panel.append(&cancel_keys);

  let stopped = Rc::new(Cell::new(false));
  let cancelled = Rc::new(Cell::new(false));
  let can_stop = Rc::new(Cell::new(false));
  let flag = Rc::clone(&cancelled);
  indicator.connect_close_request(move |_| {
    flag.set(true);
    gtk::glib::Propagation::Proceed
  });
  let keyboard = gtk::EventControllerKey::new();
  let flag = Rc::clone(&cancelled);
  let stop = Rc::clone(&stopped);
  let ready = Rc::clone(&can_stop);
  keyboard.connect_key_pressed(move |_, key, _, _| {
    if key == gtk::gdk::Key::Escape {
      flag.set(true);
      gtk::glib::Propagation::Stop
    } else if ready.get() && matches!(key, gtk::gdk::Key::Return | gtk::gdk::Key::KP_Enter) {
      stop.set(true);
      gtk::glib::Propagation::Stop
    } else {
      gtk::glib::Propagation::Proceed
    }
  });
  indicator.add_controller(keyboard);
  indicator.present();
  let context = gtk::glib::MainContext::default();
  let deadline = Instant::now() + Duration::from_secs(5);
  while !indicator.is_mapped() && !cancelled.get() && Instant::now() < deadline {
    tick(&context);
  }
  if cancelled.get() {
    return Ok(());
  }
  if !indicator.is_mapped() {
    return Err(Failure::new(lang.tr("failed")));
  }

  write_status(&directory, "starting")?;
  let mut recording = ChildGuard(
    Command::new("pw-record")
      .args([
        "--target",
        microphone,
        "--rate",
        "16000",
        "--channels",
        "1",
        "--format",
        "s16",
      ])
      .arg(&audio)
      .spawn()
      .map_err(Failure::new)?,
  );
  let started = Instant::now();
  let mut recording_ready = false;
  while argvus_config_core::keybindings::assistive_tools_available()
    && !stopped.get()
    && !cancelled.get()
    && indicator.is_mapped()
    && started.elapsed() < Duration::from_secs(120)
  {
    if recording.0.try_wait().map_err(Failure::new)?.is_some() {
      return Err(Failure::new(lang.tr("failed")));
    }
    if !recording_ready && fs::metadata(&audio).is_ok_and(|metadata| metadata.len() > 44) {
      recording_ready = true;
      label.set_text(&lang.tr("recording"));
      can_stop.set(true);
      recording_keys.set_visible(true);
      cancel_keys.set_visible(false);
      write_status(&directory, "recording")?;
    }
    if !recording_ready && started.elapsed() > Duration::from_secs(5) {
      return Err(Failure::new(lang.tr("failed")));
    }
    let mut request = [0; 4];
    if socket
      .recv(&mut request)
      .is_ok_and(|count| count == 4 && &request == b"stop")
    {
      stopped.set(true);
    }
    tick(&context);
  }
  if cancelled.get()
    || !argvus_config_core::keybindings::assistive_tools_available()
    || !indicator.is_mapped()
    || !recording_ready
  {
    return Ok(());
  }
  // The recorder is still our unreaped child. SIGINT asks it to finish the WAV header.
  let result = unsafe { libc::kill(recording.0.id() as libc::pid_t, libc::SIGINT) };
  if result != 0 {
    return Err(Failure::new(std::io::Error::last_os_error()));
  }
  let deadline = Instant::now() + Duration::from_secs(5);
  while recording.0.try_wait().map_err(Failure::new)?.is_none() {
    if cancelled.get() || !argvus_config_core::keybindings::assistive_tools_available() {
      return Ok(());
    }
    if Instant::now() > deadline {
      return Err(Failure::new(lang.tr("failed")));
    }
    tick(&context);
  }

  fs::remove_file(socket_path).map_err(Failure::new)?;
  can_stop.set(false);
  recording_keys.set_visible(false);
  cancel_keys.set_visible(true);
  label.set_text(&lang.tr("transcribing"));
  write_status(&directory, "transcribing")?;
  let mut inference = ChildGuard(
    Command::new("whisper-cli")
      .arg("-m")
      .arg(model)
      .arg("-f")
      .arg(&audio)
      .args(["-l", language, "-ng", "-nt", "-np", "-otxt", "-of"])
      .arg(&transcript)
      .stdout(Stdio::null())
      .spawn()
      .map_err(Failure::new)?,
  );
  let deadline = Instant::now() + Duration::from_secs(300);
  loop {
    if cancelled.get() || !argvus_config_core::keybindings::assistive_tools_available() {
      return Ok(());
    }
    if let Some(result) = inference.0.try_wait().map_err(Failure::new)? {
      if !result.success() {
        return Err(Failure::new(lang.tr("failed")));
      }
      break;
    }
    if Instant::now() > deadline {
      return Err(Failure::new(lang.tr("failed")));
    }
    tick(&context);
  }
  let text_file = transcript.with_extension("txt");
  let result = fs::read_to_string(&text_file).map_err(Failure::new)?;
  fs::remove_file(audio).map_err(Failure::new)?;
  write_status(&directory, "ready")?;
  indicator.set_visible(false);
  // Flush the layer-surface unmap before handing keyboard focus to the viewer.
  tick(&context);
  let shown = crate::dictation_result::show(&result, lang);
  let cleanup = fs::remove_file(text_file).map_err(Failure::new);
  shown.and(cleanup)
}

fn tick(context: &gtk::glib::MainContext) {
  while context.pending() {
    context.iteration(false);
  }
  std::thread::sleep(Duration::from_millis(25));
}

fn write_status(directory: &Path, value: &str) -> Result<(), Failure> {
  use std::io::Write;
  let mut temporary = tempfile::NamedTempFile::new_in(directory).map_err(Failure::new)?;
  temporary
    .write_all(value.as_bytes())
    .map_err(Failure::new)?;
  temporary
    .persist(directory.join("status"))
    .map_err(Failure::new)?;
  Ok(())
}

struct ChildGuard(Child);

impl Drop for ChildGuard {
  fn drop(&mut self) {
    if self.0.try_wait().is_ok_and(|state| state.is_none()) {
      let _ = self.0.kill();
      let _ = self.0.wait();
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn uses_packaged_model_on_first_run_and_preserves_imported_models() {
    let directory = tempfile::tempdir().unwrap();
    let user_model = directory.path().join("user-model.bin");
    let system_model = directory.path().join("system-model.bin");

    assert!(select_model(Some(user_model.clone()), system_model.clone()).is_err());
    fs::write(&system_model, b"packaged").unwrap();
    assert_eq!(
      select_model(Some(user_model.clone()), system_model.clone()).unwrap(),
      system_model
    );
    assert!(!user_model.exists());

    fs::write(&user_model, b"imported").unwrap();
    assert_eq!(
      select_model(Some(user_model.clone()), system_model).unwrap(),
      user_model
    );
  }
}
