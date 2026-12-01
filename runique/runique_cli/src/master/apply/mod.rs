//! Step 4, what the master does once the project holds: it connects, then
//! hands what it has to the command.
mod connection;
mod transmit;

pub(in crate::master) use connection::ApplyConnection;
pub(crate) use transmit::FromMaster;
pub use transmit::{Command, Paths};
