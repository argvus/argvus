//! Executable entry point and terminal lifecycle.
use std::time::{Duration, Instant};

use anyhow::Result;
use argvus_control_center::app::App;
use argvus_control_center::{cli, event, ui};
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};

/// Time between two checks of a request made by another window.
const LAUNCHER_CHECK: Duration = Duration::from_millis(250);

/// Most movements handled before a drawing.
const MAX_MOVEMENTS: usize = 64;

/// Polls one domain when its feature is compiled in and folds its change flag
/// into `$dirty`. The `cfg` is evaluated where the macro is expanded.
// A build with no optional domain features has no polling sites.
#[allow(unused_macros)]
macro_rules! poll_domain {
  ($dirty:ident, $feature:literal, $domain:expr) => {
    #[cfg(feature = $feature)]
    {
      $dirty |= $domain.poll();
    }
  };
}

fn main() -> Result<()> {
  let args: Vec<String> = std::env::args().skip(1).collect();
  if args.as_slice() == ["--search-catalog"] {
    let mut registry = argvus_control_center::app::search_catalog::build_search_registry(
      argvus_i18n::Lang::detect(),
    );
    let lang = argvus_i18n::Lang::detect();
    use argvus_control_center_settings::system::keybindings;
    for binding in keybindings::load()
      .into_iter()
      .filter(|binding| binding.enabled)
    {
      let title = binding
        .custom
        .as_ref()
        .map(|custom| custom.description.clone())
        .or_else(|| keybindings::binding_description(lang, &binding))
        .unwrap_or_else(|| argvus_i18n::tr(lang, &binding.description_key).into());
      if title == binding.description_key || title.trim().is_empty() {
        continue;
      }
      registry
        .register(argvus_control_center_core::search::SearchEntry {
          id: format!("shortcut:{}", binding.id),
          category: "help".into(),
          title: format!("{title} — {}", binding.keys),
          keywords: vec![binding.keys, binding.context],
          route: "settings/shortcuts-list".into(),
        })
        .map_err(anyhow::Error::msg)?;
    }
    println!("{}", serde_json::to_string(registry.entries())?);
    return Ok(());
  }
  if args.first().is_some_and(|arg| arg == "system-settings") {
    if let Err(error) = argvus_control_center_settings::system::command::run(&args[1..]) {
      eprintln!("argvus-control-center: {error}");
      std::process::exit(1);
    }
    return Ok(());
  }

  let search_id = if args.first().is_some_and(|arg| arg == "--search-id") && args.len() == 2 {
    Some(args[1].clone())
  } else {
    None
  };
  let initial = if search_id.is_some() {
    Some(argvus_control_center::app::InitialRoute::Home)
  } else {
    cli::parse_or_print()?
  };
  let Some(initial) = initial else {
    return Ok(());
  };

  install_panic_hook();
  let mut app = App::new(initial);
  if let Some(id) = search_id {
    let route = app
      .search_registry
      .entries()
      .iter()
      .find(|entry| entry.id == id)
      .map(|entry| entry.route.clone());
    if let Some(route) = route {
      app.open_search_route(&route);
    } else {
      anyhow::bail!("unknown search destination: {id}");
    }
  }
  let mut terminal = TerminalGuard::new()?;
  let mut dirty = true;
  let mut launcher_checked = Instant::now();
  let mut next_event = None;
  while !app.quit {
    dirty |= app.poll_welcome_request();
    dirty |= app.launcher.poll();
    if launcher_checked.elapsed() >= LAUNCHER_CHECK {
      launcher_checked = Instant::now();
      dirty |= app.poll_launcher_request();
    }
    app.load_open_page();
    #[cfg(feature = "audio")]
    if app.route != argvus_control_center::app::Route::Audio {
      app.audio.cancel_microphone_test();
    }
    if dirty {
      argvus_tui::announcements::begin();
      terminal
        .terminal_mut()
        .draw(|frame| ui::draw(&mut app, frame))?;
      argvus_tui::announcements::finish();
      dirty = false;
    }
    if next_event.is_none() && crossterm::event::poll(Duration::from_millis(100))? {
      next_event = Some(crossterm::event::read()?);
    }
    if let Some(first) = next_event.take() {
      let mut repeats = event::is_movement(&first);
      event::handle(&mut app, first);
      dirty = true;
      // Fast scrolling queues many events: handle them before drawing. Any
      // other event waits for the drawing, since it may depend on it.
      let mut handled = 1;
      while repeats
        && handled < MAX_MOVEMENTS
        && !app.quit
        && crossterm::event::poll(Duration::ZERO)?
      {
        let event = crossterm::event::read()?;
        repeats = event::is_movement(&event);
        if repeats {
          event::handle(&mut app, event);
          handled += 1;
        } else {
          next_event = Some(event);
        }
      }
    }
    #[cfg(feature = "system")]
    if app.poll_search_accounts() {
      dirty = true;
    }
    if app.settings.expire_status() {
      dirty = true;
    }
    if app.settings.poll() {
      app.refresh_active_search();
      dirty = true;
    }
    if app.config.poll() {
      dirty = true;
    }
    if app.poll_search_cursor() {
      dirty = true;
    }
    if app.poll_assistive() {
      dirty = true;
    }
    if app.poll_theme_change() {
      dirty = true;
    }
    #[cfg(feature = "about")]
    if app.about.poll() {
      dirty = true;
    }
    #[cfg(any(
      feature = "hardware",
      feature = "services",
      feature = "dev-services",
      feature = "network",
      feature = "audio",
      feature = "bluetooth",
      feature = "boot",
      feature = "packages",
      feature = "storage",
      feature = "printers",
      feature = "snapshot",
      feature = "diagnostics",
      feature = "power",
      feature = "session",
      feature = "displays",
      feature = "appearance"
    ))]
    {
      let mut domain_dirty = false;
      poll_domain!(domain_dirty, "hardware", app.hardware);
      poll_domain!(domain_dirty, "services", app.services);
      poll_domain!(domain_dirty, "dev-services", app.dev_services);
      poll_domain!(domain_dirty, "network", app.network);
      poll_domain!(domain_dirty, "audio", app.audio);
      poll_domain!(domain_dirty, "bluetooth", app.bluetooth);
      poll_domain!(domain_dirty, "boot", app.boot);
      poll_domain!(domain_dirty, "packages", app.packages);
      poll_domain!(domain_dirty, "storage", app.storage);
      poll_domain!(domain_dirty, "printers", app.printers);
      poll_domain!(domain_dirty, "snapshot", app.snapshot);
      poll_domain!(domain_dirty, "diagnostics", app.diagnostics);
      poll_domain!(domain_dirty, "power", app.power);
      poll_domain!(domain_dirty, "session", app.session);
      poll_domain!(domain_dirty, "displays", app.displays);
      #[cfg(feature = "appearance")]
      {
        domain_dirty |= app.appearance.poll();
        if app.appearance.take_theme_dirty() {
          app.refresh_theme();
          domain_dirty = true;
        }
      }
      if domain_dirty {
        app.refresh_active_search();
        dirty = true;
      }
    }
  }
  Ok(())
}
