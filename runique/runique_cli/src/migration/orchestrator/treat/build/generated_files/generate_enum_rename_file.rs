use super::enum_file::nothing_to_run;
use crate::migration::{
    data::enum_type::rename::RenameEnumType, orchestrator::treat::build::builder::BuilderPlan,
    types::EnumStorage,
};

/// Generates the migration file that renames an enum, for a database that
/// keeps its enums as `storage`. `down` gives it its former name back.
///
/// On a database that has nothing to run for the enum, the file is still
/// written, and says so: applied, it is what records the enum under its
/// name.
pub fn generate_enum_rename_file(renamed: &RenameEnumType, storage: EnumStorage) -> String {
    let mut plan = BuilderPlan::plan(storage);
    plan.rename_enum_type(&renamed.from, &renamed.to);
    plan.when_nothing_runs(nothing_to_run(&renamed.to)).build()
}
