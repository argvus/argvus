//! Closed list of printer operations; reached only through validated system-settings.
use argvus_control_center_core::process::SystemProcessRunner;
use argvus_control_center_printers::helper::Operation;

pub(super) fn validate(action: &str, values: &[String]) -> Result<(), String> {
  Operation::parse(action, values).map(|_| ())
}

pub(super) fn run(action: &str, values: &[String]) -> Result<(), String> {
  // Do not trust the inherited elevation marker.
  if super::privileges::effective_uid() != 0 {
    return Err("printer helper requires authenticated root privileges".into());
  }
  Operation::parse(action, values)?.run(&SystemProcessRunner)
}
