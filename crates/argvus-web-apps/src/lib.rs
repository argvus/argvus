mod gtk_view;
mod tui;

use argvus_i18n::{Lang, tr};
use argvus_web_apps_core::{App, Draft, Error, Icon, Store};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::{io::IsTerminal, path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(name = "argvus web-apps", args_conflicts_with_subcommands = true)]
struct Arguments {
  #[arg(long, alias = "gui", conflicts_with = "tui")]
  gtk: bool,
  #[arg(long)]
  tui: bool,
  #[command(subcommand)]
  command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
  List {
    #[arg(long, default_value = "")]
    query: String,
  },
  Create {
    #[arg(long)]
    name: String,
    #[arg(long)]
    url: String,
    #[command(flatten)]
    change: Change,
  },
  Edit {
    id: String,
    #[arg(long)]
    name: Option<String>,
    #[arg(long)]
    url: Option<String>,
    #[command(flatten)]
    change: Change,
  },
  Launch {
    id: String,
    #[arg(long, hide = true)]
    desktop: bool,
  },
  Remove {
    id: String,
    #[arg(long, required = true)]
    yes: bool,
    #[arg(long)]
    delete_profile: bool,
  },
}

#[derive(Clone, ValueEnum)]
enum Profile {
  Shared,
  Isolated,
}

#[derive(Args, Default)]
#[group(skip)]
struct Change {
  #[arg(long)]
  browser: Option<String>,
  #[arg(long, value_enum)]
  profile: Option<Profile>,
  #[arg(long, group = "icon")]
  icon_file: Option<PathBuf>,
  #[arg(long, group = "icon")]
  icon_url: Option<String>,
  #[arg(long, group = "icon")]
  icon_theme: Option<String>,
  #[arg(long, group = "icon")]
  icon_auto: bool,
  #[arg(long, group = "icon")]
  icon_generic: bool,
}

impl Change {
  fn apply(self, draft: &mut Draft) {
    if let Some(browser) = self.browser {
      draft.browser = (browser != "auto").then_some(browser);
    }
    if let Some(profile) = self.profile {
      draft.isolated = matches!(profile, Profile::Isolated);
    }
    if let Some(path) = self.icon_file {
      draft.icon = Icon::File(path);
    }
    if let Some(url) = self.icon_url {
      draft.icon = Icon::Url(url);
    }
    if let Some(name) = self.icon_theme {
      draft.icon = Icon::Theme(name);
    }
    if self.icon_auto {
      draft.icon = Icon::Automatic;
    }
    if self.icon_generic {
      draft.icon = Icon::Generic;
    }
  }
}

pub fn run_command(arguments: Vec<String>) -> ExitCode {
  let args =
    match Arguments::try_parse_from(std::iter::once("argvus web-apps".into()).chain(arguments)) {
      Ok(args) => args,
      Err(error) => {
        let code = error.exit_code();
        let _ = error.print();
        return ExitCode::from(if code == 0 { 0 } else { 2 });
      }
    };
  if let Err(error) = argvus_i18n::I18n::new("web-apps") {
    eprintln!("{error}");
    return ExitCode::FAILURE;
  }
  let lang = Lang::for_domain(&argvus_i18n::user_locale(), "web-apps");
  let desktop = matches!(&args.command, Some(Action::Launch { desktop: true, .. }));
  let result = (|| {
    let store = Store::from_environment()?;
    if let Some(action) = args.command {
      return run_action(&store, action).map(|()| ExitCode::SUCCESS);
    }
    if args.tui {
      if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        tui::run(store, lang)?;
      } else {
        return Ok(argvus_tui_terminal::open_application_window_with_args(
          "argvus-web-apps-tui",
          tr(lang, "title"),
          ["web-apps".into(), "--tui".into()],
        ));
      }
    } else {
      return Ok(gtk_view::run(store, lang));
    }
    Ok(ExitCode::SUCCESS)
  })();
  result.unwrap_or_else(|error: Error| {
    let message = tr(lang, error.key());
    eprintln!("{message}");
    if desktop {
      argvus_runtime::process::notify("argvus-webapps", tr(lang, "title"), message);
    }
    ExitCode::FAILURE
  })
}

fn run_action(store: &Store, action: Action) -> Result<(), Error> {
  match action {
    Action::List { query } => {
      for app in store.list()?.into_iter().filter(|app| app.matches(&query)) {
        println!("{}\t{}\t{}", app.id, app.name, app.url);
      }
    }
    Action::Create { name, url, change } => {
      let mut draft = Draft {
        name,
        url,
        ..Draft::default()
      };
      change.apply(&mut draft);
      println!("{}", store.save(None, draft)?.id);
    }
    Action::Edit {
      id,
      name,
      url,
      change,
    } => {
      let app = store.get(&id)?;
      let mut draft = app.draft();
      if let Some(name) = name {
        draft.name = name;
      }
      if let Some(url) = url {
        draft.url = url;
      }
      change.apply(&mut draft);
      store.save(Some(&app), draft)?;
    }
    Action::Launch { id, .. } => store.launch(&id)?,
    Action::Remove {
      id, delete_profile, ..
    } => store.remove(&id, delete_profile)?,
  }
  Ok(())
}

const FIELDS: [&str; 6] = [
  "name",
  "url",
  "browser",
  "profile",
  "icon_kind",
  "icon_value",
];
const ICONS: [&str; 5] = ["auto", "generic", "theme", "file", "image_url"];

#[derive(Clone)]
struct Form {
  previous: Option<App>,
  values: [String; 6],
  browsers: Vec<String>,
}

impl Form {
  fn new(previous: Option<App>) -> Self {
    let draft = previous.as_ref().map_or_else(Draft::default, App::draft);
    let (kind, value) = match draft.icon {
      Icon::Automatic => ("auto", String::new()),
      Icon::Generic => ("generic", String::new()),
      Icon::Theme(name) => ("theme", name),
      Icon::File(path) => ("file", path.to_string_lossy().into_owned()),
      Icon::Url(url) => ("image_url", url),
    };
    let browser = draft.browser.unwrap_or_else(|| "auto".into());
    let mut browsers = vec!["auto".into()];
    browsers.extend(
      argvus_web_apps_core::browsers()
        .into_iter()
        .map(|browser| browser.id.into()),
    );
    if !browsers.contains(&browser) {
      browsers.push(browser.clone());
    }
    Self {
      previous,
      browsers,
      values: [
        draft.name,
        draft.url,
        browser,
        if draft.isolated { "isolated" } else { "shared" }.into(),
        kind.into(),
        value,
      ],
    }
  }

  fn choices(&self, field: usize) -> Vec<&str> {
    match field {
      2 => self.browsers.iter().map(String::as_str).collect(),
      3 => vec!["shared", "isolated"],
      4 => ICONS.to_vec(),
      _ => vec![],
    }
  }

  fn save(&self, store: &Store) -> Result<App, Error> {
    let [name, url, browser, profile, kind, value] = &self.values;
    let icon = match kind.as_str() {
      "generic" => Icon::Generic,
      "theme" => Icon::Theme(value.clone()),
      "file" => Icon::File(value.into()),
      "image_url" => Icon::Url(value.clone()),
      _ => Icon::Automatic,
    };
    store.save(
      self.previous.as_ref(),
      Draft {
        name: name.clone(),
        url: url.clone(),
        browser: (browser != "auto").then(|| browser.clone()),
        isolated: profile == "isolated",
        icon,
      },
    )
  }
}

fn choice_label(lang: Lang, value: &str) -> String {
  if ICONS.contains(&value) || matches!(value, "shared" | "isolated") {
    return tr(lang, value).into();
  }
  match value {
    "chrome" => "Google Chrome",
    "brave" => "Brave",
    "chromium" => "Chromium",
    "vivaldi" => "Vivaldi",
    "edge" => "Microsoft Edge",
    "opera" => "Opera",
    other => other,
  }
  .into()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_frontends_and_noninteractive_commands() {
    use clap::CommandFactory;
    Arguments::command().debug_assert();
    assert!(
      Arguments::try_parse_from(["web-apps", "--gui"])
        .unwrap()
        .gtk
    );
    assert!(
      Arguments::try_parse_from(["web-apps", "--tui"])
        .unwrap()
        .tui
    );
    assert!(Arguments::try_parse_from(["web-apps", "--tui", "list"]).is_err());
    assert!(Arguments::try_parse_from(["web-apps", "remove", "id"]).is_err());
    assert!(matches!(
      Arguments::try_parse_from(["web-apps", "launch", "id", "--desktop"])
        .unwrap()
        .command,
      Some(Action::Launch { desktop: true, .. })
    ));
    assert!(
      Arguments::try_parse_from([
        "web-apps",
        "create",
        "--name",
        "Example",
        "--url",
        "example.org",
        "--icon-auto",
        "--icon-generic"
      ])
      .is_err()
    );
  }
}
