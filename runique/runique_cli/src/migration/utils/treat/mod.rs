//! What the commands share when they treat the instructions of a
//! migration: its two branches, each a function of its own.
pub(crate) mod destructive;
mod down;
#[cfg(test)]
mod renamed_column;
mod up;

pub(crate) use down::down;
#[cfg(test)]
use renamed_column::renamed_column;
pub(crate) use up::up;
