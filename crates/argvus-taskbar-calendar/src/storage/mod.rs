//! Persistent storage of the calendar.

pub mod database;
pub mod migrations;

pub use database::*;

mod location;
pub(crate) use location::prepare_database;
