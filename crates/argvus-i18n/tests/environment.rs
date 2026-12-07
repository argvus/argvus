//! `argvus i18n environment` reports the language saved in `locale.conf`.
use std::fs;
use std::process::Command;

#[test]
fn environment_reports_the_saved_language_not_the_inherited_one() {
  let config = tempfile::tempdir().unwrap();
  fs::write(
    config.path().join("locale.conf"),
    "LANG=en_US.UTF-8\nARGVUS_LANGUAGE=pt-BR\n",
  )
  .unwrap();
  let output = Command::new(env!("CARGO_BIN_EXE_argvus-i18n"))
    .arg("environment")
    .env("XDG_CONFIG_HOME", config.path())
    .env("LANG", "de_DE.UTF-8")
    .env("LANGUAGE", "de_DE")
    .output()
    .unwrap();
  assert!(output.status.success());
  let environment: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
  assert_eq!(
    environment,
    serde_json::json!({
      "LANG": "en_US.UTF-8",
      "LC_MESSAGES": "en_US.UTF-8",
      "LANGUAGE": "pt_BR",
    })
  );
}
