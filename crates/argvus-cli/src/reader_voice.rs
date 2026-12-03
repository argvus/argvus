//! Bind the ARGVUS Orca profile to the configured interface language.

use std::process::Command;

pub(crate) const PROFILE: &str = "argvus";

pub(crate) fn locale() -> String {
  argvus_i18n::resolve_installed_locale(&argvus_i18n::user_locale())
    .unwrap_or_else(|| "en-US".into())
}

fn voice_language(locale: &str) -> &str {
  match locale {
    "pt-PT" => "pt",
    "zh-CN" => "cmn",
    "en-US" | "pt-BR" | "fr-FR" => locale,
    _ => locale.split('-').next().unwrap_or("en"),
  }
}

fn available(language: &str) -> bool {
  Command::new("spd-say")
    .env("LC_ALL", "C")
    .args(["-o", "espeak-ng", "-l", language, "-L"])
    .output()
    .is_ok_and(|output| {
      output.status.success()
        && String::from_utf8_lossy(&output.stdout).lines().any(|row| {
          let mut columns = row.split_whitespace().rev();
          columns.next() == Some("none")
            && columns
              .next()
              .is_some_and(|code| code.eq_ignore_ascii_case(language))
        })
    })
}

pub(crate) fn configure() -> bool {
  let locale = locale();
  let requested = voice_language(&locale);
  let language = if available(requested) {
    requested
  } else {
    super::assistive_tools::notify_voice_unavailable();
    if requested == "en-US" || !available("en-US") {
      return false;
    }
    "en-US"
  };
  let (language, dialect) = language.split_once('-').unwrap_or((language, ""));
  let settings = [
    ("ProfileMetadata", "metadata", "display-name", "ARGVUS"),
    ("ProfileMetadata", "metadata", "internal-name", PROFILE),
    (
      "Speech",
      "speech",
      "speech-server-factory",
      "speechdispatcherfactory",
    ),
    ("Speech", "speech", "synthesizer", "espeak-ng"),
    (
      "Voice",
      "voice-sets/primary/default",
      "family-lang",
      language,
    ),
    (
      "Voice",
      "voice-sets/primary/default",
      "family-dialect",
      dialect,
    ),
    ("Voice", "voice-sets/primary/default", "family-name", ""),
  ];
  for (schema, path, key, value) in settings {
    let target = format!("org.gnome.Orca.{schema}:/org/gnome/orca/{PROFILE}/{path}/");
    let value = format!("'{value}'");
    if !Command::new("gsettings")
      .args([
        "--schemadir",
        "/usr/share/glib-2.0/schemas",
        "set",
        &target,
        key,
        &value,
      ])
      .status()
      .is_ok_and(|status| status.success())
    {
      eprintln!("Orca: could not configure {target} {key}");
      return false;
    }
  }
  true
}
