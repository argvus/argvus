//! `argvus-tui-terminal`: launches an ARGVUS-owned TUI window with its font
//! profile. The window runs in the terminal backend (`--term`): Kitty by
//! default, or `argvus-terminal`, Alacritty, or any command that takes `-e`.
//!
//! Usage: argvus-tui-terminal [--class C] [--term T] [--profile P] [--title TITLE] [--tab-title TITLE] [--materialize-kitty] [--] COMMAND...

mod messages;
mod mouse;
mod panel;

use argvus_tui_terminal_core::font::FontState;
use argvus_tui_terminal_core::kitty;
use argvus_tui_terminal_core::locale;
use argvus_tui_terminal_core::opacity::{background_opacity, managed_app_background_opacity};
use argvus_tui_terminal_core::profile::{self, Selection};
use std::env;
use std::fs;
use std::io::{self, IsTerminal};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::OnceLock;

/// The options of one launch.
struct Options {
  class: String,
  term: Option<String>,
  profile: String,
  title: Option<String>,
  tab_title: Option<String>,
  materialize: bool,
  command: Vec<String>,
}

/// Runs one command of this crate. `arguments` are the words after the command
/// name. The `argvus` dispatcher and the binary both call this function.
pub fn run_command(arguments: Vec<String>) -> ExitCode {
  if arguments.first().map(String::as_str) == Some("--frame") {
    if arguments.len() < 4 {
      return ExitCode::from(2);
    }
    return panel::run(
      &arguments[3],
      &arguments[4..],
      arguments[1].clone(),
      arguments[2].clone(),
    )
    .unwrap_or_else(|error| {
      eprintln!("argvus-tui-terminal: {error}");
      ExitCode::FAILURE
    });
  }
  let options = match parse(&arguments) {
    Ok(options) => options,
    Err(code) => return code,
  };
  run(options)
}

/// The child of a dedicated Kitty window renders directly on its TTY.
pub fn in_application_window(class: &str) -> bool {
  env::var("ARGVUS_APP_WINDOW").as_deref() == Ok(class)
    && io::stdin().is_terminal()
    && io::stdout().is_terminal()
}

/// Opens this executable with its current arguments in a single Kitty window.
pub fn open_application_window(class: &str, title: &str) -> ExitCode {
  open_application_window_with_args(class, title, env::args().skip(1))
}

/// Opens this executable in Kitty with explicit arguments for its TUI child.
pub fn open_application_window_with_args(
  class: &str,
  title: &str,
  args: impl IntoIterator<Item = String>,
) -> ExitCode {
  let executable = match env::current_exe() {
    Ok(path) => path,
    Err(error) => {
      eprintln!("argvus-tui-terminal: {error}");
      return ExitCode::FAILURE;
    }
  };
  let Some(executable) = executable.to_str() else {
    eprintln!("argvus-tui-terminal: invalid executable path");
    return ExitCode::FAILURE;
  };
  let command = std::iter::once(executable.to_owned()).chain(args);
  run(Options {
    class: class.into(),
    title: Some(title.strip_prefix("ARGVUS ").unwrap_or(title).into()),
    term: None,
    profile: "tui-app".into(),
    tab_title: None,
    materialize: false,
    command: command.collect(),
  })
}

fn run(options: Options) -> ExitCode {
  let selection = profile::select(&options.class, &options.command);
  if options.materialize {
    return match runtime_kitty_config(&options, selection) {
      Ok(_) => ExitCode::SUCCESS,
      Err(code) => code,
    };
  }
  let root = env::var_os("ARGVUS_SYSTEM_CONFIG")
    .map(PathBuf::from)
    .unwrap_or_else(|| PathBuf::from("/usr/share/argvus"));
  let helper = root.join("assistive-tools/accessible-terminal");
  let backend = options.term.as_deref().unwrap_or_else(|| {
    if options.profile != "greeter"
      && helper.is_file()
      && Command::new("systemctl")
        .args([
          "--user",
          "is-active",
          "--quiet",
          "argvus-screen-reader.service",
        ])
        .status()
        .is_ok_and(|status| status.success())
    {
      "accessible"
    } else {
      "kitty"
    }
  });
  let mut command = match backend {
    "accessible" => {
      if !helper.is_file() {
        eprintln!(
          "{}",
          argvus_i18n::Lang::for_domain(&argvus_i18n::user_locale(), "dictation")
            .tr("package_required")
        );
        return ExitCode::from(127);
      }
      let mut command = Command::new(helper);
      if let Ok(style) = runtime_kitty_config(&options, selection) {
        command.env("ARGVUS_ACCESSIBLE_TERMINAL_STYLE", style);
      }
      command
        .arg(&options.class)
        .arg(options.title.as_deref().unwrap_or(&options.class));
      command
    }
    "argvus-terminal" => {
      let mut command = Command::new("argvus");
      command.args([
        "terminal",
        "--class",
        &options.class,
        "--font-profile",
        selection.font.name(),
        "--tui",
        "-e",
      ]);
      command
    }
    "kitty" => {
      let config = match runtime_kitty_config(&options, selection) {
        Ok(config) => config,
        Err(code) => return code,
      };
      let launcher = options.profile == "tui-launcher";
      let mut command = Command::new("kitty");
      if launcher {
        // Like the GTK Launcher, the TUI is a full-screen layer-shell surface on
        // the overlay layer: above the taskbar, blurred by Hyprland as a layer,
        // with the keyboard grabbed while it is open.
        command.args(kitty::LAUNCHER_PANEL_ARGUMENTS);
      }
      command
        .args(["--class", &options.class, "--config"])
        .arg(config);
      if let Some(title) = options.title.as_ref().filter(|_| !launcher) {
        command.args(["--title", title]);
      }
      let close_watcher = std::path::Path::new("/usr/share/argvus/terminal/close-watcher.py");
      if options.profile != "greeter" && !launcher && close_watcher.is_file() {
        // A previously generated profile may predate the watcher.
        command.args([
          "--override",
          &format!("watcher={}", close_watcher.display()),
        ]);
      }
      // A per-launch override avoids changing the shared profile file when
      // another TUI (for example System Monitor) uses the same font profile.
      if let Some(value) = kitty::close_override(&options.class) {
        command.args(["--override", value]);
      }
      for setting in kitty::initial_grid_overrides(&options.class) {
        command.args(["--override", setting]);
      }
      // The panel kitten takes the command line directly, without `-e`.
      if !launcher {
        command.arg("-e");
      }
      command
    }
    "alacritty" => {
      let mut command = Command::new("alacritty");
      command.args(["--class", &options.class, "-e"]);
      command
    }
    other => {
      let mut command = Command::new(other);
      command.arg("-e");
      command
    }
  };
  if matches!(options.profile.as_str(), "tui-app" | "tui-launcher") {
    command.env("ARGVUS_APP_WINDOW", &options.class);
  }
  // Started from the desktop, the window inherits the session's empty LC_ALL
  // and LC_CTYPE, which leave Kitty without dead keys (see `locale`).
  locale::prepare_compose_environment(&mut command, argvus_i18n::user_regional_locale);
  command.args(&options.command);
  let error = command.exec();
  eprintln!("argvus-tui-terminal: cannot run {backend}: {error}");
  ExitCode::from(127)
}

/// Reads the options in the order the launcher always read them. The first word
/// that is not an option starts the command.
fn parse(arguments: &[String]) -> Result<Options, ExitCode> {
  let mut options = Options {
    class: "argvus-tui".to_string(),
    term: None,
    profile: "default".to_string(),
    title: None,
    tab_title: None,
    materialize: false,
    command: Vec::new(),
  };
  let mut index = 0;
  while index < arguments.len() {
    let argument = arguments[index].as_str();
    match argument {
      "--materialize-kitty" => {
        options.materialize = true;
        index += 1;
      }
      "--class" | "--term" | "--terminal" | "--profile" | "--title" | "--tab-title" => {
        let Some(value) = arguments.get(index + 1) else {
          if argument == "--class" {
            messages::error("launcher.class_requires_value", &[]);
          } else {
            messages::error(
              "launcher.option_requires_value",
              &[format!("option={argument}")],
            );
          }
          return Err(ExitCode::from(1));
        };
        match argument {
          "--class" => options.class = value.clone(),
          "--profile" => options.profile = value.clone(),
          "--title" => options.title = Some(value.clone()),
          "--tab-title" => options.tab_title = Some(value.clone()),
          _ => options.term = Some(value.clone()),
        }
        index += 2;
      }
      "--" => {
        index += 1;
        break;
      }
      _ => {
        if let Some(value) = argument.strip_prefix("--class=") {
          options.class = value.to_string();
        } else if let Some(value) = argument
          .strip_prefix("--term=")
          .or_else(|| argument.strip_prefix("--terminal="))
        {
          options.term = Some(value.to_string());
        } else if let Some(value) = argument.strip_prefix("--title=") {
          options.title = Some(value.to_string());
        } else if let Some(value) = argument.strip_prefix("--tab-title=") {
          options.tab_title = Some(value.to_string());
        } else if let Some(value) = argument.strip_prefix("--profile=") {
          options.profile = value.to_string();
        } else {
          break;
        }
        index += 1;
      }
    }
  }
  options.command = arguments[index..].to_vec();
  if options.term.as_deref() == Some("") {
    options.term = None;
  }
  Ok(options)
}

/// The ARGVUS cache directory, where the runtime profiles are written.
fn cache_home() -> PathBuf {
  if let Some(home) = env::var_os("ARGVUS_CACHE_HOME").filter(|value| !value.is_empty()) {
    return PathBuf::from(home);
  }
  let base = env::var_os("XDG_CACHE_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".cache"));
  base.join("argvus")
}

fn config_home() -> PathBuf {
  if let Some(home) = env::var_os("ARGVUS_CONFIG_HOME").filter(|value| !value.is_empty()) {
    return PathBuf::from(home);
  }
  env::var_os("XDG_CONFIG_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".config"))
}

/// The file a reader sees for a packaged configuration path.
fn packaged_config(relative: &str) -> PathBuf {
  let output = Command::new("argvus")
    .args(["config", "read-path", relative])
    .stderr(Stdio::null())
    .output();
  match output {
    Ok(output) if output.status.success() => PathBuf::from(
      String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string(),
    ),
    _ => {
      let system = env::var("ARGVUS_SYSTEM_CONFIG").unwrap_or_else(|_| "/usr/share/argvus".into());
      PathBuf::from(system).join(relative)
    }
  }
}

/// Whether `argvus` is on the path, as `command -v argvus` checked.
fn argvus_on_path() -> bool {
  env::var_os("PATH")
    .map(|paths| env::split_paths(&paths).any(|dir| dir.join("argvus").is_file()))
    .unwrap_or(false)
}

/// A configuration value of `argvus config get`, or empty when it fails.
/// One effective configuration value, formatted as `argvus config get POINTER
/// --effective --raw` prints it. The document is read once per process, in
/// place of one `argvus config` process for every value.
fn config_value(pointer: &str) -> String {
  static DOCUMENT: OnceLock<Option<argvus_config_core::ConfigDocument>> = OnceLock::new();
  let document = DOCUMENT.get_or_init(|| {
    argvus_config_core::ConfigStore::from_environment()
      .and_then(|store| store.load_effective())
      .ok()
  });
  let Some(document) = document else {
    return String::new();
  };
  raw_value(document.get(pointer))
}

fn raw_value(value: Option<&serde_json::Value>) -> String {
  match value {
    Some(serde_json::Value::String(text)) => text.clone(),
    Some(other) => other.to_string(),
    None => serde_json::Value::Null.to_string(),
  }
}

/// The Control Center background opacity from the effect settings. Without the
/// `argvus` command the defaults apply: transparency at 15 percent, both on.
fn control_center_opacity() -> String {
  let (transparency, value, blur) = if argvus_on_path() {
    (
      config_value("/effects/transparency_control-center_enabled"),
      config_value("/effects/transparency_control-center_value"),
      config_value("/effects/blur_control-center_enabled"),
    )
  } else {
    ("true".to_string(), "15".to_string(), "true".to_string())
  };
  background_opacity(&transparency, &value, &blur)
}

/// The Kitty configuration of a window. It is written from the source
/// configuration with the font of the profile, and the policy of the greeter or
/// the Control Center is appended. Returns the path of the written file.
fn runtime_kitty_config(options: &Options, selection: Selection) -> Result<PathBuf, ExitCode> {
  let fonts =
    FontState::new(fs::read_to_string(config_home().join("argvus/data/generated/fonts.conf")).ok());
  let family = fonts.family(selection.font);
  let size = fonts.size(selection);
  let cache = cache_home();

  let runtime = cache.join("argvus-terminal/kitty-tui-apps.conf");
  let terminal_profile = matches!(
    options.profile.as_str(),
    "greeter" | "control-center" | "ai-agents" | "password-generator"
  );
  let source = if (terminal_profile || !runtime.is_file()) && argvus_on_path() {
    let output = Command::new("argvus")
      .args(["terminal", "--print-tui-config"])
      .stderr(Stdio::inherit())
      .output()
      .map_err(|_| ExitCode::from(1))?;
    if !output.status.success() {
      return Err(ExitCode::from(1));
    }
    PathBuf::from(
      String::from_utf8_lossy(&output.stdout)
        .trim_end_matches('\n')
        .to_string(),
    )
  } else if runtime.is_file() && !terminal_profile {
    runtime
  } else {
    packaged_config("terminal/config/kitty-tui/kitty.conf")
  };

  let destination = match options.profile.as_str() {
    "password-generator" => cache.join("kitty-tui/kitty-password-generator.conf"),
    "ai-agents" => cache.join("kitty-tui/kitty-ai-agents.conf"),
    "greeter" => cache.join("kitty-tui/kitty-greeter.conf"),
    "control-center" => cache.join("kitty-tui/kitty-control-center.conf"),
    "taskbar-monitor" => cache.join("kitty-tui/kitty-taskbar-monitor.conf"),
    "tui-app" => cache.join("kitty-tui/kitty-application.conf"),
    "tui-launcher" => cache.join("kitty-tui/kitty-launcher.conf"),
    _ if selection.file_manager => cache.join("kitty-tui/kitty-file-manager.conf"),
    _ => cache.join(format!("kitty-tui/kitty-{}.conf", selection.font.name())),
  };

  let text = match fs::read_to_string(&source) {
    Ok(text) => text,
    Err(error) => {
      eprintln!(
        "argvus-tui-terminal: cannot read {}: {error}",
        source.display()
      );
      return Err(ExitCode::from(1));
    }
  };
  let mut output = kitty::rewrite_fonts(&text, &family, &size);
  match options.profile.as_str() {
    "password-generator" => output.push_str(kitty::password_generator_policy()),
    "ai-agents" => output.push_str(kitty::ai_agents_policy()),
    "greeter" => output.push_str(kitty::greeter_policy()),
    "control-center" => output.push_str(&kitty::control_center_policy(&control_center_opacity())),
    "tui-app" => output.push_str(&kitty::application_policy(&managed_app_background_opacity(
      &config_value("/effects/transparency_terminal_enabled"),
      &config_value("/effects/transparency_terminal_value"),
    ))),
    "tui-launcher" => output.push_str(&kitty::launcher_policy()),
    "taskbar-monitor" => output.push_str(&kitty::taskbar_monitor_policy(
      options
        .tab_title
        .as_deref()
        .or(options.title.as_deref())
        .unwrap_or("System monitor"),
    )),
    _ => {}
  }
  if limits_inherited_transparency(&options.profile) {
    let opacity = managed_app_background_opacity(
      &config_value("/effects/transparency_terminal_enabled"),
      &config_value("/effects/transparency_terminal_value"),
    );
    output.push_str(&format!("background_opacity {opacity}\n"));
  }
  write_file(&destination, &output)?;
  Ok(destination)
}

/// Whether the managed app opacity replaces the one inherited from the regular
/// terminal. `tui-app` and `control-center` set their own opacity in their policy.
fn limits_inherited_transparency(profile: &str) -> bool {
  matches!(
    profile,
    "default" | "taskbar-monitor" | "password-generator"
  )
}

/// Writes a file, creating its directory first. A file that already holds
/// `content` is left alone: most windows open with an unchanged profile.
fn write_file(path: &Path, content: &str) -> Result<(), ExitCode> {
  if fs::read(path).is_ok_and(|current| current == content.as_bytes()) {
    return Ok(());
  }
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent).map_err(|_| ExitCode::from(1))?;
  }
  fs::write(path, content).map_err(|error| {
    eprintln!(
      "argvus-tui-terminal: cannot write {}: {error}",
      path.display()
    );
    ExitCode::from(1)
  })
}

#[cfg(test)]
mod tests {
  use super::{limits_inherited_transparency, parse, raw_value};

  #[test]
  fn password_generator_shares_the_managed_app_transparency() {
    for profile in ["default", "taskbar-monitor", "password-generator"] {
      assert!(limits_inherited_transparency(profile), "{profile}");
    }
    for profile in ["greeter", "control-center", "ai-agents", "tui-launcher"] {
      assert!(!limits_inherited_transparency(profile), "{profile}");
    }
  }

  #[test]
  fn raw_values_match_the_config_command_output() {
    assert_eq!(raw_value(Some(&serde_json::json!("15"))), "15");
    assert_eq!(raw_value(Some(&serde_json::json!(true))), "true");
    assert_eq!(raw_value(Some(&serde_json::json!(15))), "15");
    assert_eq!(raw_value(None), "null");
  }

  fn arguments(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
  }

  #[test]
  fn parses_title_and_keeps_command_arguments_after_separator() {
    let options = parse(&arguments(&[
      "--title",
      "ARGVUS Memory Monitor",
      "--tab-title",
      "Press q to close",
      "--profile",
      "taskbar-monitor",
      "--",
      "argvus",
      "--system-monitor",
      "--mem",
    ]))
    .expect("valid launcher arguments");

    assert_eq!(options.title.as_deref(), Some("ARGVUS Memory Monitor"));
    assert_eq!(options.tab_title.as_deref(), Some("Press q to close"));
    assert_eq!(options.profile, "taskbar-monitor");
    assert_eq!(
      options.command,
      arguments(&["argvus", "--system-monitor", "--mem"])
    );
  }

  #[test]
  fn parses_inline_title() {
    let options =
      parse(&arguments(&["--title=Press q to close", "btop"])).expect("valid launcher arguments");

    assert_eq!(options.title.as_deref(), Some("Press q to close"));
    assert_eq!(options.command, arguments(&["btop"]));
  }
}
