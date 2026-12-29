//! Master 4.2: one value, `FromMaster`, handed to the command.
mod command_input;
mod crate_dir;
mod hand_over;

pub(in crate::master) use command_input::Transmit;
pub use command_input::{Command, Paths};
pub(crate) use command_input::{FromMaster, Project};
pub(crate) use crate_dir::crate_dir;
