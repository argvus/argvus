//! The theme check of the root setup script (BUG-011). The script itself needs
//! root and reads the real accounts, so only that function is run.

use std::{fs, path::Path, process::Command};

const SETUP: &str = concat!(
  env!("CARGO_MANIFEST_DIR"),
  "/packaging/greetd/argvus-greeter-setup"
);

/// The source of one top-level function of the script.
fn function_source(name: &str) -> String {
  let script = fs::read_to_string(SETUP).unwrap();
  let start = script.find(&format!("\n{name}() {{\n")).unwrap() + 1;
  let length = script[start..].find("\n}\n").unwrap() + 3;
  script[start..start + length].to_owned()
}

fn is_supported(system_config: &Path, theme: &str) -> bool {
  Command::new("sh")
    .arg("-euc")
    .arg(format!(
      "{}is_supported_theme \"$1\"",
      function_source("is_supported_theme")
    ))
    .args(["sh", theme])
    .env("ARGVUS_SYSTEM_CONFIG", system_config)
    .status()
    .unwrap()
    .success()
}

#[test]
fn a_theme_package_is_supported_when_its_manifest_is_installed() {
  let system_config =
    std::env::temp_dir().join(format!("argvus-greeter-setup-test-{}", std::process::id()));
  let theme = system_config.join("themes/nord-light");
  fs::create_dir_all(&theme).unwrap();
  fs::write(theme.join("theme.toml"), "id = \"nord-light\"\n").unwrap();

  for name in ["nord-light", "nord-light-spaced", "nord-light-float"] {
    assert!(is_supported(&system_config, name), "{name}");
  }
  for name in ["iris-light", "../themes/nord-light", "Nord-Light", ""] {
    assert!(!is_supported(&system_config, name), "{name:?}");
  }

  fs::remove_dir_all(&system_config).unwrap();
}
