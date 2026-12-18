//! One window per application for the GTK overlays that run in this process.

use crate::exec::Failure;
use argvus_single_instance::{Claim, Guard, Target};

/// Claims the single instance of an overlay. `Some(guard)` means nothing was open:
/// keep the guard for as long as the window lives. `None` means the overlay is
/// already open (or another launch is opening it), so the caller returns without
/// opening a second one. `namespace` is the layer-shell namespace of the overlay.
pub(crate) fn overlay(name: &str, namespace: &str) -> Result<Option<Guard>, Failure> {
  match argvus_single_instance::claim(name, Target::Namespace(namespace))
    .map_err(|error| Failure::new(format!("cannot claim the {name} window: {error}")))?
  {
    Claim::Existing => Ok(None),
    Claim::Start(guard) => Ok(Some(guard)),
  }
}
