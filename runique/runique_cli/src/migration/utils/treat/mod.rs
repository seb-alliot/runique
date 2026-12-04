//! What the commands share when they treat the instructions of a
//! migration: its two branches, each a function of its own.
pub(crate) mod destructive;
mod down;
mod up;

pub(crate) use down::down;
pub(crate) use up::up;

/// The column `from` of the table `books` renamed `to`.
#[cfg(test)]
fn renamed_column(
    from: &str,
    to: &str,
) -> crate::migration::orchestrator::instruction::Instruction {
    use crate::migration::orchestrator::instruction::{Instruction, Rename};
    Instruction::Rename(Rename::Column {
        table: "books".into(),
        from: from.into(),
        to: to.into(),
    })
}
