//! The public subcommand table of `argvus`. The first argument selects one route,
//! and the remaining arguments are forwarded to it unchanged.

use crate::commands::{
  GAME_SNAKE, LOADING_THEME_BINARY, PrivateCommand, REMOVABLE_DEVICES, ScriptRoute,
  TASKBAR_CALENDAR, required_executable, resolve_executable,
};
use crate::exec::{Failure, Outcome, is_executable, replace_process};
use crate::{apps, control_center, focus_status, script, setup, usage, welcome};
use argvus_system::virtualization;
use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::process::{Command, ExitCode};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Prints the hypervisor of this machine, or the variables its session needs.
fn virtualization(arguments: &[OsString]) -> Outcome {
  match arguments {
    [] => println!(
      "{}",
      virtualization::hypervisor().unwrap_or_else(|| "none".to_owned())
    ),
    [action] if action == "environment" => print!("{}", virtualization::session_environment()),
    _ => {
      return Err(Failure::with_code(
        "usage: argvus virtualization [environment]",
        2,
      ));
    }
  }
  Ok(ExitCode::SUCCESS)
}

/// Routes the command line. Routes that replace the process only return on
/// failure, so their result is always an error.
pub fn run(arguments: &[OsString]) -> Outcome {
  let Some(first_argument) = arguments.first() else {
    print!("{}", usage::TEXT);
    return Ok(ExitCode::SUCCESS);
  };
  let rest = &arguments[1..];
  let Some(subcommand) = first_argument.to_str() else {
    return Err(unknown_command(&first_argument.to_string_lossy()));
  };

  match subcommand {
    "" | "--help" | "-h" | "help" => {
      print!("{}", usage::TEXT);
      Ok(ExitCode::SUCCESS)
    }
    "--version" | "-V" | "version" => {
      println!("ARGVUS {VERSION}");
      Ok(ExitCode::SUCCESS)
    }
    // The desktop session starts `tty` without forwarding arguments: the shell
    // route never passed them on, and the session depends on that.
    "--start-desktop" => exec_private(PrivateCommand::Tty, &[]),
    "--setup" | "setup" => setup::run(rest),
    "--system-monitor" | "system-monitor" => {
      Ok(argvus_system_monitor::run_command(owned_arguments(rest)?))
    }
    "--control-center" | "control-center" => control_center::run(rest.to_vec()),
    "update" => crate::update::run(rest),
    "dictation" => crate::dictation::run(rest),
    // Shows a text read by ARGVUS Capture, such as a QR code. It recognizes
    // nothing, so it does not need the optional package.
    "ocr" if rest.first().is_some_and(|flag| flag == "--show-text") => {
      crate::ocr::show_text(&rest[1..])
    }
    "ocr" => {
      crate::assistive_tools::require_package()?;
      crate::ocr::run(rest)
    }
    "screen-reader" => crate::assistive_tools::reader(rest),
    "accessibility" => crate::accessibility::run(rest),
    "password-generator" => crate::password_generator::open(rest),
    "lock" if rest.is_empty() => script::run(ScriptRoute::Lock, rest),
    "lock" => Err(Failure::new("usage: argvus lock")),
    "hypr-power-menu" => legacy_power(rest),
    "welcome" => welcome::run(rest.to_vec()),
    // The taskbar indicator of ARGVUS Focus runs in this process, so the bar
    // never loads the GTK application for it.
    "focus" if rest.first().is_some_and(|argument| argument == "status") => {
      focus_status::run(&owned_arguments(&rest[1..])?)
    }
    "tui-terminal" => Ok(argvus_tui_terminal::run_command(owned_arguments(rest)?)),
    "sensors" => Ok(argvus_sensors::run_command(owned_arguments(rest)?)),
    "--terminal" | "terminal" => Ok(argvus_terminal::run_command(owned_arguments(rest)?)),
    "clipboard" => match rest {
      [arg] if arg == "--tui" => picker_terminal("clipboard", rest),
      [arg] if arg == "--gui" => crate::clipboard::run(&[]),
      [] if prefers_terminal("clipboard")? => {
        picker_terminal("clipboard", &[OsString::from("--tui")])
      }
      _ => crate::clipboard::run(rest),
    },
    "web-apps" if rest.is_empty() && prefers_terminal("web_apps")? => {
      Ok(argvus_web_apps::run_command(vec!["--tui".into()]))
    }
    "web-apps" => Ok(argvus_web_apps::run_command(owned_arguments(rest)?)),
    "emoji-picker" => match rest {
      [arg] if arg == "--tui" => exec_private(PrivateCommand::EmojiPicker, rest),
      [arg] if arg == "--gui" => exec_private(PrivateCommand::EmojiPicker, &[]),
      [] if prefers_terminal("emoji_picker")? => {
        exec_private(PrivateCommand::EmojiPicker, &[OsString::from("--tui")])
      }
      [arg, ..] if arg == "--tui" || arg == "--gui" => Err(Failure::with_code(
        "usage: argvus emoji-picker [--gui|--tui]",
        2,
      )),
      _ => exec_private(PrivateCommand::EmojiPicker, rest),
    },
    "weather" => match rest {
      [flag] if flag == "--gui" => crate::weather::app(&[], false),
      [flag] if flag == "--tui" => picker_terminal("weather", rest),
      [] if prefers_terminal("weather")? => picker_terminal("weather", &[OsString::from("--tui")]),
      _ => crate::weather::app(rest, false),
    },
    "weather-location" => crate::weather::run(rest),
    "idle-timeout" if rest.is_empty() => crate::lock_timeout::run(),
    "appearance-picker" => crate::appearance_picker::run(rest),
    "notification-action-picker" => crate::launcher_picker::notification_actions(rest),
    "capture" if rest == ["video", "status", "--taskbar", "--follow"] => {
      crate::recording_taskbar::run()
    }
    "hypr-screenshot" => hypr_screenshot(rest),
    "notifications" if rest == ["taskbar", "--follow"] => crate::notifications_taskbar::run(),
    "calculator" => match rest {
      [arg] if arg == "--help" || arg == "-h" => {
        println!("usage: argvus calculator [--gui|--tui]");
        Ok(ExitCode::SUCCESS)
      }
      [arg] if arg == "--gui" => exec_private(PrivateCommand::Calculator, &[]),
      [arg] if arg == "--tui" => picker_terminal("calculator", rest),
      [] if prefers_terminal("calculator")? => {
        picker_terminal("calculator", &[OsString::from("--tui")])
      }
      [flag, ..] if flag == "--tui" || flag == "--gui" => Err(Failure::with_code(
        "usage: argvus calculator [--gui|--tui]",
        2,
      )),
      _ => exec_private(PrivateCommand::Calculator, rest),
    },
    "wallpapers" => match rest {
      [flag] if flag == "--tui" => picker_terminal("wallpapers", rest),
      [flag] if flag == "--gui" => exec_private(PrivateCommand::Wallpapers, &[]),
      [] if prefers_terminal("wallpapers")? => {
        picker_terminal("wallpapers", &[OsString::from("--tui")])
      }
      // `--pick-file` prints the choice of the native file chooser.
      _ => exec_private(PrivateCommand::Wallpapers, rest),
    },
    "ai-agents" => ai_agents(rest),
    "ferret" | "mind" | "prompt" => {
      optional_command(PrivateCommand::Ferret, "ferret_requires_ai", rest)
    }
    "connect" => optional_command(PrivateCommand::Connect, "connect_not_installed", rest),
    "todo" => optional_command(PrivateCommand::Todo, "todo_not_installed", rest),
    "backup" => optional_command(PrivateCommand::Backup, "backup_not_installed", rest),
    "wellness" => optional_command(PrivateCommand::Wellness, "wellness_not_installed", rest),
    "files" => optional_command(PrivateCommand::Files, "files_not_installed", rest),
    "viewer" => optional_command(PrivateCommand::Viewer, "viewer_not_installed", rest),
    "launcher" => match rest {
      [arg] if arg == "--help" || arg == "-h" => {
        println!("usage: argvus launcher [--gui|--tui]");
        Ok(ExitCode::SUCCESS)
      }
      [arg] if arg == "--tui" => picker_terminal("launcher", rest),
      [arg] if arg == "--gui" => exec_private(PrivateCommand::Launcher, &[]),
      [] if prefers_terminal("launcher")? => {
        picker_terminal("launcher", &[OsString::from("--tui")])
      }
      _ => exec_private(PrivateCommand::Launcher, rest),
    },
    "snippets" => match rest {
      [arg] if arg == "--tui" => picker_terminal("snippets", rest),
      [arg] if arg == "--gui" => exec_private(PrivateCommand::Snippets, &[]),
      [] if prefers_terminal("snippets")? => {
        picker_terminal("snippets", &[OsString::from("--tui")])
      }
      [flag, ..] if flag == "--tui" || flag == "--gui" => Err(Failure::with_code(
        "usage: argvus snippets [--gui|--tui]",
        2,
      )),
      [arg] if arg == "--help" || arg == "-h" || arg == "help" => {
        let lang = argvus_i18n::Lang::for_domain(&argvus_i18n::user_locale(), "launcher");
        println!(
          "{}\n\nargvus snippets [--gui|--tui]",
          argvus_i18n::tr(lang, "help.snippets")
        );
        Ok(ExitCode::SUCCESS)
      }
      _ => exec_private(PrivateCommand::Snippets, rest),
    },
    "launcher-picker" => crate::launcher_picker::run(rest),
    "--launcher-activate-application" => Ok(crate::launcher_tui::activate_application(rest)),
    "launcher-engine" => Ok(argvus_launcher_core::run_command(
      owned_arguments(rest)?,
      crate::launcher_desktop::localize,
    )),
    "projects" => projects(rest),
    "ssh" => crate::ssh::run(rest),
    "widget-telemetry" => widget_telemetry(rest),
    "loading-theme" => exec_program(Path::new(LOADING_THEME_BINARY), rest),
    "network" | "networkctl" => Ok(argvus_network_commands::networkctl::run_command(
      "argvus-networkctl",
      owned_arguments(rest)?,
    )),
    "bluetooth" | "bluetoothctl" => Ok(argvus_network_commands::bluetoothctl::run_command(
      "argvus-bluetoothctl",
      owned_arguments(rest)?,
    )),
    // Compatibility names for the callers moved in a later step: they run the same
    // in-process commands as the subcommands above.
    "widget-telemetry-toggle" => Ok(argvus_widget_telemetry_toggle::run_command(
      owned_arguments(rest)?,
    )),
    "widget-telemetry-block" => Ok(widget_telemetry_block(owned_arguments(rest)?)),
    "--spf" | "spf" | "--superfile" | "superfile" => apps::run_spf(rest),
    "--yazy" | "yazy" | "--yazi" | "yazi" => apps::run_yazi(rest),
    "--about" | "about" => control_center::run(with_leading("--about", rest)),
    "--calendar" | "calendar" => exec_named(TASKBAR_CALENDAR, &default_arguments(rest, "toggle")),
    "--game-snake" | "game-snake" => game_snake(rest),
    "--focus" => exec_private(PrivateCommand::Focus, rest),
    "--clock" => exec_private(PrivateCommand::Clock, rest),
    "--default-apps" | "default-apps" => control_center::run(with_leading("apps", rest)),
    "--removable-devices" | "removable-devices" | "--storage" | "storage" => {
      exec_named(REMOVABLE_DEVICES, &default_arguments(rest, "menu"))
    }
    "--printers" | "printers" => control_center::run(with_leading("printers", rest)),
    "--displays" | "displays" => control_center::run(with_leading("displays", rest)),
    "--network-interfaces" => control_center::run(with_leading_pair("network", "interfaces", rest)),
    // Theme and effect transactions belong to argvus-config; these routes keep
    // the names the keybindings and the callers already use.
    "virtualization" => virtualization(rest),
    "theme-switch" => run_config(&with_leading("theme-apply", rest)),
    "effects-toggle" => run_config(&with_leading("effects", rest)),
    "config" => run_config(rest),
    "windows" => Ok(argvus_config_core::windows::run(&owned_arguments(rest)?)),
    // Theme builds (palette, templates, render); the switch stays `theme-switch`.
    // `theme apply` is the theme switch; the other theme commands are builds.
    "theme" if rest.first().is_some_and(|word| word == "apply") => {
      run_config(&with_leading("theme-apply", &rest[1..]))
    }
    "theme" => Ok(argvus_theme_core::run_command(owned_arguments(rest)?)),
    "gpg" => Ok(argvus_keys::run_command(command_words("gpg", rest)?)),
    "keys" => Ok(argvus_keys::run_command(owned_arguments(rest)?)),
    // Runs in-process: the i18n commands are a library of the workspace.
    "i18n" => Ok(argvus_i18n_cli::run(&owned_arguments(rest)?)),
    other => {
      if let Some(route) = ScriptRoute::from_name(other) {
        return script::run(route, rest);
      }
      let command = PrivateCommand::from_subcommand(other).ok_or_else(|| unknown_command(other))?;
      exec_private(command, rest)
    }
  }
}

fn unknown_command(subcommand: &str) -> Failure {
  Failure::new(format!(
    "unknown command: {subcommand} (see 'argvus --help')"
  ))
}

/// Replaces this process with a private command from the table.
pub(crate) fn exec_private(command: PrivateCommand, arguments: &[OsString]) -> Outcome {
  exec_named(command.executable_name(), arguments)
}

/// Replaces this process with an executable at a fixed path, such as the loading
/// overlay, which other packages launch from the same place.
fn exec_program(program: &Path, arguments: &[OsString]) -> Outcome {
  if !is_executable(program) {
    return Err(Failure::new(format!(
      "{} is not installed",
      program.display()
    )));
  }
  Err(replace_process(Command::new(program).args(arguments)))
}

/// Replaces this process with a named private executable.
fn exec_named(name: &str, arguments: &[OsString]) -> Outcome {
  let executable = required_executable(name)?;
  Err(replace_process(Command::new(executable).args(arguments)))
}

/// Runs `argvus-config` in-process with `arguments`. The configuration commands are a
/// library of the workspace, so they need no executable and no PATH lookup.
fn run_config(arguments: &[OsString]) -> Outcome {
  Ok(argvus_config_core::cli::run_command(owned_arguments(
    arguments,
  )?))
}

/// Starts a command that an optional package installs, or tells which package
/// provides it (`missing_key` in the `errors` catalog).
///
/// - ARGVUS Ferret comes with `argvus-ferret`, which the optional `argvus-ai`
///   package installs; it opens its own terminal window when started without one.
/// - ARGVUS Connect comes with the independent `argvus-connect` package, which
///   installs `/usr/bin/argvus-connect`.
/// - ARGVUS TODO comes with the independent `argvus-todo` package, which
///   installs `/usr/bin/argvus-todo`.
/// - ARGVUS Wellness comes with the independent `argvus-wellness` package, which
///   installs `/usr/bin/argvus-wellness`.
/// - ARGVUS Viewer comes with the independent `argvus-viewer` package, which
///   installs `/usr/bin/argvus-viewer`.
/// - ARGVUS Files comes with the independent `argvus-files` package, which
///   installs `/usr/bin/argvus-files`.
/// - ARGVUS Backup comes with the independent `argvus-backup` package, which
///   installs `/usr/lib/argvus/commands/backup` and the `/usr/bin/argvus-backup`
///   link.
fn optional_command(command: PrivateCommand, missing_key: &str, arguments: &[OsString]) -> Outcome {
  let Some(executable) = resolve_executable(command.executable_name()) else {
    let language = argvus_i18n::Lang::for_domain(&argvus_i18n::user_locale(), "errors");
    return Err(Failure::new(argvus_i18n::tr(language, missing_key)));
  };
  Err(replace_process(Command::new(executable).args(arguments)))
}

/// Starts the game directly in a terminal, or inside the terminal wrapper when
/// the dispatcher has no terminal of its own.
fn game_snake(arguments: &[OsString]) -> Outcome {
  let game = required_executable(GAME_SNAKE)?;
  if io::stdin().is_terminal() && io::stdout().is_terminal() {
    return Err(replace_process(Command::new(game).args(arguments)));
  }
  let argvus = std::env::current_exe()
    .map_err(|error| Failure::new(format!("cannot locate argvus: {error}")))?;
  // One game window: an open one is focused instead of starting another.
  let mut command = Command::new(argvus);
  command
    .arg("tui-terminal")
    .args([
      "--class",
      "argvus-game-snake",
      "--term",
      "kitty",
      "--profile",
      "control-center",
      "--",
    ])
    .arg(game)
    .args(arguments);
  match argvus_single_instance::spawn_once(
    "game-snake",
    argvus_single_instance::Target::Class("argvus-game-snake"),
    &mut command,
  )
  .map_err(|error| Failure::new(format!("cannot open the game window: {error}")))?
  {
    argvus_single_instance::Spawned::Started(Some(status)) if !status.success() => Err(
      Failure::exit_status(crate::control_center::status_code(status)),
    ),
    _ => Ok(ExitCode::SUCCESS),
  }
}

/// Replaces the arguments with `default` when none were given.
fn default_arguments(arguments: &[OsString], default: &str) -> Vec<OsString> {
  if arguments.is_empty() {
    vec![OsString::from(default)]
  } else {
    arguments.to_vec()
  }
}

/// The words of an in-process command: the command name, then `arguments`.
fn command_words(command: &str, arguments: &[OsString]) -> Result<Vec<String>, Failure> {
  Ok(
    std::iter::once(command.to_owned())
      .chain(owned_arguments(arguments)?)
      .collect(),
  )
}

/// `argvus widget-telemetry block|toggle ...`: the Taskbar block and the toggle.
fn widget_telemetry(arguments: &[OsString]) -> Outcome {
  match arguments.first().and_then(|argument| argument.to_str()) {
    Some("block") => Ok(widget_telemetry_block(owned_arguments(&arguments[1..])?)),
    Some("toggle") => Ok(argvus_widget_telemetry_toggle::run_command(
      owned_arguments(&arguments[1..])?,
    )),
    _ => {
      eprintln!("usage: argvus widget-telemetry <block|toggle> [arguments...]");
      Ok(ExitCode::from(2))
    }
  }
}

/// The arguments of an in-process command as strings. A non-UTF-8 argument (a
/// file name in a legacy encoding, for example) is refused rather than altered,
/// so a command never acts on a different path than the one it was given.
fn owned_arguments(arguments: &[OsString]) -> Result<Vec<String>, Failure> {
  arguments
    .iter()
    .map(|argument| {
      argument.to_str().map(str::to_owned).ok_or_else(|| {
        Failure::with_code(
          format!(
            "argument is not valid UTF-8: {}",
            argument.to_string_lossy()
          ),
          2,
        )
      })
    })
    .collect()
}

fn with_leading(first: &str, arguments: &[OsString]) -> Vec<OsString> {
  std::iter::once(OsString::from(first))
    .chain(arguments.iter().cloned())
    .collect()
}

fn with_leading_pair(first: &str, second: &str, arguments: &[OsString]) -> Vec<OsString> {
  [OsString::from(first), OsString::from(second)]
    .into_iter()
    .chain(arguments.iter().cloned())
    .collect()
}

fn legacy_power(arguments: &[OsString]) -> Outcome {
  use argvus_session_actions::Action;

  let action = match arguments {
    [] => return Err(replace_process(&mut Command::new("argvus-lifecycle"))),
    [flag] => match flag.to_str() {
      Some("--lock") => return script::run(ScriptRoute::Lock, &[]),
      Some("--suspend") => Action::Suspend,
      Some("--logout") => Action::LogOut,
      Some("--reboot") => Action::Reboot,
      Some("--shutdown" | "--poweroff") => Action::Shutdown,
      _ => return Err(Failure::new("invalid hypr-power-menu argument")),
    },
    _ => return Err(Failure::new("hypr-power-menu accepts at most one argument")),
  };
  argvus_session_actions::run(action, || {})
    .map(|_| ExitCode::SUCCESS)
    .map_err(|error| Failure::new(error.to_string()))
}

fn widget_telemetry_block(arguments: Vec<String>) -> ExitCode {
  let translator = std::cell::OnceCell::new();
  argvus_widget_telemetry_blocks::run_with_process_labels(arguments, |key| {
    translator
      .get_or_init(|| argvus_i18n::I18n::new("widget-telemetry").ok())
      .as_ref()
      .map_or_else(
        || key.to_owned(),
        |i18n| {
          i18n
            .tr_args(key, std::iter::empty::<(&str, &str)>())
            .trim_end()
            .to_owned()
        },
      )
  })
}

fn ai_agents(arguments: &[OsString]) -> Outcome {
  let mode = arguments
    .first()
    .filter(|arg| *arg == "--gui" || *arg == "--tui");
  let remaining = if mode.is_some() {
    &arguments[1..]
  } else {
    arguments
  };
  match remaining {
    [arg] if arg == "--help" || arg == "-h" => {
      println!("usage: argvus ai-agents [--gui|--tui]");
      Ok(ExitCode::SUCCESS)
    }
    [] => {
      let mut command = Command::new("argvus-ai");
      command.arg("menu");
      if let Some(mode) = mode {
        command.arg(mode);
      } else if prefers_terminal("ai_agents")? {
        command.arg("--tui");
      }
      Err(replace_process(&mut command))
    }
    [flag, ..] if flag == "--selector" || flag == "--uninstall" => {
      let terminal = match mode {
        Some(mode) => mode == "--tui",
        None => prefers_terminal("ai_agents")?,
      };
      if terminal {
        let args: Vec<_> = std::iter::once(OsString::from("--tui"))
          .chain(remaining.iter().cloned())
          .collect();
        picker_terminal("ai-agents", &args)
      } else {
        exec_private(PrivateCommand::AiAgents, remaining)
      }
    }
    [flag, message] if flag == "--error" && mode.is_none() && prefers_terminal("ai_agents")? => {
      eprintln!("{}", message.to_string_lossy());
      Ok(ExitCode::SUCCESS)
    }
    _ if mode.is_some() => Err(Failure::with_code(
      "usage: argvus ai-agents [--gui|--tui]",
      2,
    )),
    _ => exec_private(PrivateCommand::AiAgents, remaining),
  }
}

/// `argvus hypr-screenshot`: the previous name of `argvus capture`. A copy of the
/// script kept by the user still replaces it.
fn hypr_screenshot(arguments: &[OsString]) -> Outcome {
  if arguments == ["status", "--taskbar", "--follow"] {
    return crate::recording_taskbar::run();
  }
  if script::has_user_copy(ScriptRoute::HyprScreenshot) {
    return script::run(ScriptRoute::HyprScreenshot, arguments);
  }
  let words = match arguments {
    [option] => match option.to_str() {
      Some("--image-region") => ["image", "region"],
      Some("--image-window") => ["image", "window"],
      Some("--image-full") => ["image", "monitor"],
      Some("--video-full") => ["video", "toggle"],
      Some("--video-full-stop") => ["video", "stop"],
      Some("--video-full-status") => ["video", "status"],
      _ => return Err(hypr_screenshot_usage()),
    },
    _ => return Err(hypr_screenshot_usage()),
  };
  exec_private(PrivateCommand::Capture, &words.map(OsString::from))
}

fn hypr_screenshot_usage() -> Failure {
  Failure::with_code(
    "usage: argvus hypr-screenshot --image-region|--image-window|--image-full|--video-full|--video-full-stop|--video-full-status (see 'argvus capture --help')",
    2,
  )
}

/// `argvus projects`: the list opens in the interface chosen for it. The other
/// commands have none.
fn projects(arguments: &[OsString]) -> Outcome {
  match arguments {
    [flag] if flag == "--gui" => Ok(argvus_projects::run_command(Vec::new())),
    [flag, ..] if flag == "--tui" => picker_terminal("projects", arguments),
    [] if prefers_terminal("projects")? => picker_terminal("projects", &[OsString::from("--tui")]),
    [command, prompt @ ..] if command == "pick" && prefers_terminal("projects")? => {
      pick_project_in_terminal(prompt.first())
    }
    _ => Ok(argvus_projects::run_command(owned_arguments(arguments)?)),
  }
}

/// Prints the project chosen in the terminal interface, or nothing when it is
/// closed. The interface runs in another window, so the path comes back in a
/// private file.
fn pick_project_in_terminal(prompt: Option<&OsString>) -> Outcome {
  let result_file = tempfile::NamedTempFile::new_in(argvus_single_instance::runtime_dir())
    .map_err(|error| Failure::new(format!("cannot create the project result: {error}")))?;
  let mut arguments = vec![
    OsString::from("--tui"),
    OsString::from("--result"),
    result_file.path().into(),
  ];
  arguments.extend(prompt.cloned());
  let _ = picker_window("projects", &arguments, WindowWait::Closed)?;
  let path = std::fs::read_to_string(result_file.path())
    .map_err(|error| Failure::new(format!("cannot read the project result: {error}")))?;
  if !path.is_empty() {
    println!("{path}");
  }
  Ok(ExitCode::SUCCESS)
}

/// How long [`picker_window`] keeps the caller waiting.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WindowWait {
  /// Until Hyprland shows the window.
  Shown,
  /// Until the user closes it.
  Closed,
}

pub(crate) fn picker_terminal(name: &str, args: &[OsString]) -> Outcome {
  let class = format!("argvus-{name}-tui");
  let from_terminal = io::stdin().is_terminal() && io::stdout().is_terminal();
  if matches!(
    name,
    "launcher" | "clipboard" | "snippets" | "weather" | "ssh" | "projects"
  ) && std::env::var("ARGVUS_APP_WINDOW").as_deref() == Ok(class.as_str())
    && from_terminal
  {
    return match name {
      "launcher" => crate::launcher_tui::run()
        .map(|()| ExitCode::SUCCESS)
        .map_err(|error| Failure::new(error.to_string())),
      "snippets" => crate::snippets_tui::run()
        .map(|()| ExitCode::SUCCESS)
        .map_err(|error| Failure::new(error.to_string())),
      "clipboard" => crate::clipboard::run(args),
      "weather" => crate::weather::app(&[], true),
      "ssh" => crate::ssh::pick_in_terminal(),
      "projects" => Ok(argvus_projects::run_command(owned_arguments(args)?)),
      _ => Err(Failure::new("invalid application terminal route")),
    };
  }

  picker_window(name, args, WindowWait::Shown)
}

/// Opens the terminal window of an application.
fn picker_window(name: &str, args: &[OsString], wait: WindowWait) -> Outcome {
  let class = format!("argvus-{name}-tui");
  let from_terminal = io::stdin().is_terminal() && io::stdout().is_terminal();
  // One window per application: an open one is focused (Hyprland switches to its
  // workspace) and this launch ends.
  // The Launcher is a layer-shell surface named after its class; the other
  // pickers are windows.
  let target = if name == "launcher" {
    argvus_single_instance::Target::Namespace(&class)
  } else {
    argvus_single_instance::Target::Class(&class)
  };
  let guard = match argvus_single_instance::claim(&format!("{name}-tui"), target)
    .map_err(|error| Failure::new(format!("cannot claim the {name} window: {error}")))?
  {
    argvus_single_instance::Claim::Existing => return Ok(ExitCode::SUCCESS),
    argvus_single_instance::Claim::Start(guard) => guard,
  };

  let argvus = std::env::current_exe().map_err(|error| Failure::new(error.to_string()))?;
  let locale = argvus_i18n::user_locale();
  let title = match name {
    "launcher" => argvus_i18n::tr(
      argvus_i18n::Lang::for_domain(&locale, "launcher"),
      "universal.grid_title",
    ),
    "clipboard" => argvus_i18n::tr(argvus_i18n::Lang::for_domain(&locale, "clipboard"), "title"),
    "ai-agents" => argvus_i18n::tr(
      argvus_i18n::Lang::for_domain(&locale, "control-center"),
      "control_center.taskbar_ai_agents",
    ),
    "calculator" => argvus_i18n::tr(
      argvus_i18n::Lang::for_domain(&locale, "calculator"),
      "app.name",
    ),
    "wallpapers" => argvus_i18n::tr(
      argvus_i18n::Lang::for_domain(&locale, "appearance"),
      "wallpapers.title",
    ),
    "weather" => argvus_i18n::tr(
      argvus_i18n::Lang::for_domain(&locale, "control-panel"),
      "weather.notification.title",
    ),
    "snippets" => argvus_i18n::tr(
      argvus_i18n::Lang::for_domain(&locale, "launcher"),
      "picker.snippets",
    ),
    "projects" => argvus_i18n::tr(
      argvus_i18n::Lang::for_domain(&locale, "launcher"),
      "project.picker_title",
    ),
    "ssh" => "SSH",
    _ => return Err(Failure::new("invalid application terminal route")),
  };
  let profile = if name == "launcher" {
    "tui-launcher"
  } else {
    "tui-app"
  };
  let mut command = Command::new(&argvus);
  command.args([
    "tui-terminal",
    "--class",
    &class,
    "--title",
    title.strip_prefix("ARGVUS ").unwrap_or(title),
    "--profile",
    profile,
    "--",
  ]);
  let private = match name {
    "calculator" => Some(PrivateCommand::Calculator),
    "ai-agents" => Some(PrivateCommand::AiAgents),
    "wallpapers" => Some(PrivateCommand::Wallpapers),
    _ => None,
  };
  if let Some(private) = private {
    command
      .arg(required_executable(private.executable_name())?)
      .args(args);
  } else {
    command.arg(&argvus).arg(name).args(args);
  }
  command.env_remove("ARGVUS_SNIPPETS_TARGET");
  if name == "launcher" {
    // Its rows leave room beside each icon, so icons keep their full size.
    command.env("ARGVUS_ICON_SCALE", "off");
  }
  if !from_terminal
    && matches!(name, "emoji-picker" | "snippets")
    && let Some(address) =
      crate::snippets_tui::active_window().and_then(|window| window.valid_address())
  {
    command.env("ARGVUS_SNIPPETS_TARGET", address);
  }
  if wait == WindowWait::Closed {
    // The caller prints a result for scripts; the terminal must not add to it.
    command.stdout(std::process::Stdio::null());
  }
  // Spawn instead of `exec`: the lock must outlive this process until the window
  // registers with Hyprland, or a second key press could open another one.
  let mut child = command.spawn().map_err(|error| {
    Failure::with_code(format!("cannot run {}: {error}", argvus.display()), 127)
  })?;
  let wait_failure = |error| Failure::new(format!("cannot wait for the terminal: {error}"));
  let mut exit_status = guard
    .wait_for_registration(&mut child)
    .map_err(wait_failure)?;
  if wait == WindowWait::Closed && exit_status.is_none() {
    exit_status = Some(child.wait().map_err(wait_failure)?);
  }
  match exit_status {
    Some(status) if !status.success() => Err(Failure::exit_status(
      crate::control_center::status_code(status),
    )),
    _ => Ok(ExitCode::SUCCESS),
  }
}

fn application_config() -> Result<argvus_config_core::ConfigDocument, Failure> {
  argvus_config_core::ConfigStore::from_environment()
    .and_then(|store| store.load_effective())
    .map_err(Failure::new)
}

/// Whether `app` opens in the terminal, the default unless `gui` was chosen.
pub(crate) fn prefers_terminal(app: &str) -> Result<bool, Failure> {
  let config = application_config()?;
  Ok(
    config
      .get(&format!("/appearance/application_interfaces/{app}"))
      .and_then(serde_json::Value::as_str)
      != Some("gui"),
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn default_arguments_apply_only_when_empty() {
    assert_eq!(
      default_arguments(&[], "toggle"),
      vec![OsString::from("toggle")]
    );
    let given = [OsString::from("show")];
    assert_eq!(default_arguments(&given, "toggle"), given.to_vec());
  }

  #[test]
  fn non_utf8_arguments_are_refused_instead_of_altered() {
    use std::os::unix::ffi::OsStringExt as _;
    let invalid = OsString::from_vec(b"caf\xe9.txt".to_vec());
    let failure = owned_arguments(&[OsString::from("open"), invalid]).unwrap_err();
    assert_eq!(failure.code(), 2);
    assert!(failure.message().contains("not valid UTF-8"));
    assert_eq!(
      owned_arguments(&[OsString::from("café.txt")]).unwrap(),
      vec!["café.txt".to_owned()]
    );
  }

  #[test]
  fn leading_arguments_precede_the_forwarded_ones() {
    let forwarded = [OsString::from("list")];
    assert_eq!(
      with_leading("gpg", &forwarded),
      vec![OsString::from("gpg"), OsString::from("list")]
    );
  }
}
