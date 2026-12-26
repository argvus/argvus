//! Printers page of the ARGVUS Control Center: finds USB and network printers,
//! adds and removes them, and shows the print queue.
//!
//! CUPS does the work through its own commands. Everything a normal user may do
//! runs as that user; [`helper`] holds the few operations that need root.
pub mod backend;
pub mod helper;
pub mod model;
pub mod ui;
pub use ui::PrintersApp;
