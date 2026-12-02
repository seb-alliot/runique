use crate::migration::orchestrator::instruction::Instruction;

/// The `up` branch of a migration, from its instructions in any order: the
/// same instructions, each at its place.
pub(crate) fn up(instructions: &[Instruction]) -> Vec<&Instruction> {
    let mut ordered: Vec<&Instruction> = instructions.iter().collect();
    // Stable: the instructions of one step keep the order they were given in.
    ordered.sort_by_key(|instruction| instruction.order());
    ordered
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        data::enum_type::rename::RenameEnumType,
        orchestrator::instruction::{Rename, write},
    };

    fn column(from: &str, to: &str) -> Instruction {
        Instruction::Rename(Rename::Column {
            table: "books".into(),
            from: from.into(),
            to: to.into(),
        })
    }

    #[test]
    fn each_instruction_comes_at_its_place_and_two_of_one_place_keep_their_order() {
        let given = [
            column("title", "name"),
            Instruction::Rename(Rename::Table {
                from: "shelf".into(),
                to: "books".into(),
            }),
            column("year", "date"),
            Instruction::Rename(Rename::EnumType(RenameEnumType {
                from: "kind".into(),
                to: "genre".into(),
            })),
        ];
        let branch: Vec<String> = up(&given).into_iter().map(write).collect();
        let expected = [&given[3], &given[1], &given[0], &given[2]].map(write);
        assert_eq!(branch, expected);
    }

    #[test]
    fn no_instruction_gives_an_empty_branch() {
        assert!(up(&[]).is_empty());
    }
}
