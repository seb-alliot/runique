use crate::migration::{
    data::enum_value::{create::CreateEnumValue, delete::DeleteEnumValue, rename::RenameEnumValue},
    orchestrator::treat::build::{
        builder::BuilderPlan,
        instruction::{Create, Delete, Rename},
    },
};

/// Generates the migration file that changes the values of an
/// enum: the values added, renamed and removed. A run writes one
/// before the tables and one after them (`run_files`).
///
/// `down` is `up` read backwards, each instruction replaced by its inverse:
/// a renamed value takes its former name back; a value that was added leaves
/// the enum, its rows taking another; a merged value comes back
/// to the enum, not to the rows. A value taken out with no word on its rows
/// is not migrated: the file says so.
pub fn generate_enum_alter_file(
    renamed: &[RenameEnumValue],
    created: &[CreateEnumValue],
    deleted: &[DeleteEnumValue],
) -> String {
    let mut plan = BuilderPlan::new();
    for rename in renamed {
        plan.case(Rename::EnumValue(rename.clone()));
    }
    for value in created {
        plan.case(Create::EnumValue(value.clone()));
    }
    for value in deleted {
        plan.case(Delete::EnumValue(value.clone()));
    }
    plan.build()
}
