mod inverse;

use super::up;
use crate::migration::steps::generate::instruction::Instruction;

/// The `down` branch of a migration, from the instructions of its `up` in
/// any order: the order of `up` backwards, each instruction replaced by its
/// inverse. What nothing undoes is left out.
pub(crate) fn down<'a>(instructions: &[Instruction<'a>]) -> Vec<Instruction<'a>> {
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
        data,
        steps::generate::instruction::{Create, Rename, write},
    };

    fn column<'a>(from: &'a str, to: &'a str) -> Instruction<'a> {
        Instruction::Rename(Rename::Column {
            table: "books",
            from,
            to,
        })
    }

    // A value added to an enum has no inverse: it is not in the branch.
    #[test]
    fn the_order_of_up_runs_backwards_with_inverses_and_without_what_nothing_undoes() {
        let given = [
            column("title", "name"),
            Instruction::Create(Create::EnumValue {
                enum_name: "genre",
                value: "Essai",
            }),
            Instruction::Rename(Rename::Table {
                from: "shelf",
                to: "books",
            }),
            column("year", "date"),
        ];
        let branch: Vec<String> = down(&given).iter().map(write).collect();
        assert_eq!(
            branch,
            [
                data::column::rename::write("books", "date", "year"),
                data::column::rename::write("books", "name", "title"),
                data::table::rename::write("books", "shelf"),
            ]
        );
    }

    #[test]
    fn no_instruction_gives_an_empty_branch() {
        assert!(down(&[]).is_empty());
    }
}
