//! Every instruction a migration can hold: an action, then the object it
//! applies to. Four things are asked of an instruction, each by a `match`
//! on the action then on the object:
//!
//! - [`write`]: its text, given to the one function that writes that case;
//! - [`Instruction::order`]: when it runs in `up`;
//! - [`Instruction::inverse`]: what undoes it (in `utils::treat::down`);
//! - [`Instruction::runs_on`]: whether there is anything to run for it, by
//!   the way the database keeps an enum;
//! - [`body`]: a whole `up` or `down`, by its [`Direction`].
//!
//! A `down` is never written on its own: it is the `up` read backwards, each
//! instruction replaced by its inverse.
//!
//! An instruction owns what it acts on: it outlives what it was found in.
mod borrowed;
mod chain;
mod instruction_kinds;
mod write;

use crate::migration::data::{
    self,
    enum_type::{create::CreateEnumType, delete::DeleteEnumType, rename::RenameEnumType},
    enum_value::{create::CreateEnumValue, rename::RenameEnumValue},
};
use borrowed::borrowed;
pub(crate) use chain::chain;
pub(in crate::migration::orchestrator::treat::build) use instruction_kinds::body;
pub(crate) use instruction_kinds::{Create, Delete, File, Instruction, Modify, Rename};
pub(crate) use write::write;
