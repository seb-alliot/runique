//! Step 4, what the master does once the project holds: it connects, then
//! hands what it has to the command.
mod connection;
pub(crate) mod display;
mod transmit;

pub(in crate::master) use connection::ApplyConnection;
pub(crate) use connection::Connection;
pub use transmit::{Command, Paths};
pub(crate) use transmit::{FromMaster, Project, crate_dir};
