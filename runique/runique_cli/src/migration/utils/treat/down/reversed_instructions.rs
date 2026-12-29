//! The instructions of `down`: those of `up`, read backwards.
use super::super::up;
use crate::migration::orchestrator::instruction::Instruction;

/// The `down` branch of a migration, from the instructions of its `up` in
/// any order: the order of `up` backwards, each instruction replaced by its
/// inverse. What nothing undoes is left out.
pub(crate) fn down(instructions: &[Instruction]) -> Vec<Instruction> {
    up(instructions)
        .into_iter()
        .rev()
        .filter_map(Instruction::inverse)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        data::{self, enum_value::create::CreateEnumValue},
        orchestrator::instruction::{Create, Delete, Rename, write},
        utils::treat::renamed_column,
    };

    // A dropped table has no inverse: it is not in the branch.
    #[test]
    fn the_order_of_up_runs_backwards_with_inverses_and_without_what_nothing_undoes() {
        let essai = CreateEnumValue {
            enum_name: "genre".into(),
            value: "Essai".into(),
            former_values: vec!["Roman".into()],
            ..CreateEnumValue::default()
        };
        let given = [
            renamed_column("title", "name"),
            Instruction::Create(Create::EnumValue(essai.clone())),
            Instruction::Delete(Delete::Table {
                name: "drafts".into(),
                if_exists: true,
            }),
            Instruction::Rename(Rename::Table {
                from: "shelf".into(),
                to: "books".into(),
            }),
            renamed_column("year", "date"),
        ];
        let branch: Vec<String> = down(&given).iter().map(write).collect();
        assert_eq!(
            branch,
            [
                data::column::rename::write("books", "date", "year"),
                data::column::rename::write("books", "name", "title"),
                data::table::rename::write("books", "shelf"),
                data::enum_value::remove::write(&essai),
            ]
        );
    }

    #[test]
    fn no_instruction_gives_an_empty_branch() {
        assert!(down(&[]).is_empty());
    }
}
