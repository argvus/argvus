//! Monochrome glyphs for Launcher entries.
//!
//! A terminal cell cannot show the themed icon of a desktop entry, so its icon
//! name is matched with the closest glyph of the shared catalog.
use argvus_launcher_core::search::{Action, Entry};
use argvus_tui::icons;

/// Fragments of icon names, desktop IDs and window classes with their glyph.
/// The first match wins, so specific names come before generic ones.
const GLYPHS: &[(&[&str], &str)] = &[
  (&["argvus-ai", "claude", "codex"], icons::ROBOT),
  (&["todo", "planner"], icons::CHECKLIST),
  (
    &["argvus.connect", "argvus-connect", "sharing"],
    icons::SHARE,
  ),
  (&["backup", "timeshift"], icons::RESTORE),
  (&["argvus.wellness", "argvus-wellness"], icons::HEART_PULSE),
  (&["argvus.viewer", "argvus-viewer"], icons::IMAGE),
  (&["argvus.files", "argvus-files"], icons::FOLDER_OUTLINE),
  (
    &[
      "argvus-du",
      "baobab",
      "diskutility",
      "gparted",
      "gsmartcontrol",
    ],
    icons::STORAGE,
  ),
  (&["removable", "volman", "usb"], icons::USB),
  (
    &["password", "keepass", "bitwarden", "wallet", "seahorse"],
    icons::KEY,
  ),
  (&["layout-mode", "workspaces"], icons::LAYOUT),
  (
    &["theme", "appearance", "kvantum", "nwg-look", "tweaks"],
    icons::PALETTE,
  ),
  (&["wallpaper", "xfdesktop"], icons::WALLPAPER),
  (&["weather"], icons::WEATHER),
  (&["emoji", "characters", "character-map"], icons::EMOTICON),
  (&["clipboard", "copyq"], icons::CLIPBOARD),
  (&["calculator", "galculator"], icons::CALCULATOR),
  (
    &[
      "system-monitor",
      "systemmonitor",
      "htop",
      "btop",
      "conky",
      "resources",
    ],
    icons::TELEMETRY,
  ),
  (&["brave"], icons::SHIELD),
  (&["chrome", "chromium"], icons::CHROME),
  (&["firefox", "librewolf"], icons::FIREFOX),
  (
    &[
      "browser", "web-app", "webapp", "epiphany", "vivaldi", "opera",
    ],
    icons::WEB,
  ),
  (
    &[
      "sublime",
      "visualstudio",
      "vscode",
      "code-oss",
      "cursor",
      "zed",
      "rustrover",
      "pycharm",
      "idea",
      "jetbrains",
      "emacs",
      "vim",
      "devhelp",
      "designer",
      "cmake",
      "antigravity",
    ],
    icons::CODE,
  ),
  (
    &[
      "screenshot",
      "screenshooter",
      "flameshot",
      "satty",
      "swappy",
      "snapshot",
      "kooha",
      "camera",
    ],
    icons::CAMERA,
  ),
  (
    &[
      "nautilus",
      "thunar",
      "dolphin",
      "nemo",
      "pcmanfm",
      "yazi",
      "xplr",
      "hyprfm",
      "file-manager",
      "folder",
    ],
    icons::FOLDER_OUTLINE,
  ),
  (
    &[
      "terminal",
      "kitty",
      "foot",
      "alacritty",
      "console",
      "putty",
      "terminator",
    ],
    icons::TERMINAL,
  ),
  (&["thunderbird", "geary", "evolution", "mail"], icons::EMAIL),
  (
    &[
      "telegram", "discord", "signal", "element", "whatsapp", "slack", "fractal", "dino", "nheko",
    ],
    icons::CHAT,
  ),
  (
    &[
      "spotify",
      "music",
      "audacious",
      "decibels",
      "songrec",
      "rhythmbox",
    ],
    icons::MUSIC,
  ),
  (
    &[
      "vlc",
      "mpv",
      "smplayer",
      "showtime",
      "parole",
      "video",
      "handbrake",
      "obsproject",
      "recorder",
    ],
    icons::VIDEO,
  ),
  (
    &[
      "steam",
      "retroarch",
      "game",
      "snes",
      "mame",
      "snake",
      "reversi",
    ],
    icons::GAMEPAD,
  ),
  (
    &[
      "gimp",
      "inkscape",
      "draw",
      "photo",
      "loupe",
      "ristretto",
      "image",
      "darktable",
      "imv",
      "feh",
    ],
    icons::IMAGE,
  ),
  (
    &["okular", "evince", "zathura", "papers", "pdf"],
    icons::PDF,
  ),
  (
    &["virtualbox", "virt-", "qemu", "connections"],
    icons::VIRTUAL_MACHINE,
  ),
  (
    &["mysql", "sqlite", "dbeaver", "libreoffice-base"],
    icons::DATABASE,
  ),
  (&["transmission", "deluge", "qbittorrent"], icons::DOWNLOAD),
  (
    &["xarchiver", "fileroller", "file-roller", "ark"],
    icons::ARCHIVE,
  ),
  (&["software", "package"], icons::PACKAGES),
  (&["trash"], icons::TRASH),
  (&["printer", "cups"], icons::PRINTER),
  (&["bluetooth", "blueman"], icons::BLUETOOTH),
  (
    &["wireless", "network", "wireshark", "nm-device"],
    icons::NETWORK,
  ),
  (
    &[
      "volume",
      "sound",
      "audio",
      "pavucontrol",
      "easyeffects",
      "helvum",
      "carla",
      "speakers",
    ],
    icons::AUDIO,
  ),
  (
    &["veracrypt", "firewall", "gufw", "security", "privacy"],
    icons::LOCK,
  ),
  (&["calendar", "orage"], icons::CALENDAR),
  (&["focus"], icons::TIMER),
  (&["clock", "time-symbolic"], icons::CLOCK),
  (&["keyboard", "ibus", "scim", "tecla"], icons::KEYBOARD),
  (&["mouse", "piper"], icons::MOUSE),
  (&["font"], icons::FONTS),
  (&["display"], icons::MONITOR),
  (&["power"], icons::BATTERY),
  (&["users", "contacts", "accounts"], icons::USERS),
  (&["maps", "map-globe"], icons::MAP),
  (&["yelp", "help", "zeal", "assistant"], icons::HELP),
  (&["logs"], icons::LOGS),
  (
    &[
      "libreoffice",
      "onlyoffice",
      "texteditor",
      "text-editor",
      "mousepad",
      "obsidian",
      "notebook",
      "xournal",
      "retext",
      "document",
    ],
    icons::DOCUMENT,
  ),
  (&["launcher", "rofi"], icons::LAUNCHER),
  (
    &["control-center", "settings", "preferences", "system"],
    icons::SETTINGS,
  ),
];

/// Glyph shown before the title of an entry.
pub(super) fn glyph(entry: &Entry) -> &'static str {
  match &entry.action {
    // The icon describes the application; the desktop ID is only a fallback.
    Action::Application(id) => named(&entry.icon)
      .or_else(|| named(id))
      .unwrap_or(icons::APPS),
    // A window carries its class as description.
    Action::Window(_) => named(&entry.description).unwrap_or(icons::WINDOW),
    Action::Settings(_) | Action::Configure => icons::SETTINGS,
    Action::Project(_) => icons::PROJECTS,
    Action::Ssh(_) => icons::SERVICES,
    Action::File(_) => icons::DOCUMENT,
    Action::AudioOutputs | Action::AudioOutput(_) => icons::SPEAKER,
    Action::Help => icons::HELP,
  }
}

fn named(name: &str) -> Option<&'static str> {
  // An icon given as a path is known by its file name, not by its directories.
  let name = name.rsplit('/').next().unwrap_or(name).to_lowercase();
  GLYPHS
    .iter()
    .find(|(fragments, _)| fragments.iter().any(|fragment| name.contains(fragment)))
    .map(|(_, glyph)| *glyph)
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  fn application(icon: &str, id: &str) -> Entry {
    serde_json::from_value(json!({
      "id":format!("app:{id}"),"title":"App","category":"applications","icon":icon,
      "action":{"kind":"application","value":id}
    }))
    .unwrap()
  }

  #[test]
  fn known_applications_get_their_own_glyph() {
    for (icon, expected) in [
      ("org.argvus.Todo", icons::CHECKLIST),
      ("google-chrome", icons::CHROME),
      ("argvus-du", icons::STORAGE),
      ("brave-desktop", icons::SHIELD),
      ("org.argvus.Connect", icons::SHARE),
      ("org.argvus.Wellness", icons::HEART_PULSE),
      ("org.argvus.Viewer", icons::IMAGE),
      ("org.argvus.Files", icons::FOLDER_OUTLINE),
      ("sublime-text", icons::CODE),
      ("org.gnome.Nautilus", icons::FOLDER_OUTLINE),
      ("argvus-ai-cursor", icons::ROBOT),
      ("sh.argvus.Focus", icons::TIMER),
    ] {
      assert_eq!(glyph(&application(icon, "x.desktop")), expected, "{icon}");
    }
  }

  #[test]
  fn an_unknown_icon_falls_back_to_the_desktop_id_and_then_to_the_generic_glyph() {
    let by_id = application("custom", "firefox.desktop");
    assert_eq!(glyph(&by_id), icons::FIREFOX);
    let unknown = application("", "zzz.desktop");
    assert_eq!(glyph(&unknown), icons::APPS);
  }

  #[test]
  fn directories_of_an_icon_path_are_ignored() {
    let entry = application("/opt/kitty/logo.png", "zzz.desktop");
    assert_eq!(glyph(&entry), icons::APPS);
  }
}
