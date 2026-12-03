use super::{Instruction, write};

/// The instructions of a migration body, one after the other, as given.
pub(crate) fn chain(instructions: &[Instruction]) -> String {
    instructions.iter().map(write).collect()
}
