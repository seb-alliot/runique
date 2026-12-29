//! A column under its former name.

/// The column `from` of the table `books` renamed `to`.
pub(super) fn renamed_column(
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
