use super::enum_file::nothing_to_run;
use crate::migration::{
    data::enum_type::delete::DeleteEnumType, orchestrator::treat::build::builder::BuilderPlan,
    types::EnumStorage,
};

/// Generates the migration file that drops an enum, for a database that
/// keeps its enums as `storage`. `down` creates it again with its values.
///
/// On a database that has nothing to run for the enum, the file is still
/// written, and says so, as the one that creates an enum is.
pub fn generate_enum_drop_file(deleted: &DeleteEnumType, storage: EnumStorage) -> String {
    let mut plan = BuilderPlan::plan(storage);
    plan.delete_enum_type(&deleted.name, &deleted.values);
    plan.when_nothing_runs(nothing_to_run(&deleted.name))
        .build()
}
