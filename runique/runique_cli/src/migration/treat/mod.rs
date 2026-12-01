//! What the commands share when they treat the instructions of a
//! migration: its two branches, each a function of its own.
mod down;
mod up;

pub(crate) use down::down;
pub(crate) use up::up;
