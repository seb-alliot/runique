use super::enum_file::nothing_to_run;
use crate::migration::{
    data::enum_type::create::CreateEnumType, orchestrator::treat::build::builder::BuilderPlan,
    types::EnumStorage,
};

/// Generates the migration file that creates an enum, for a database that
/// keeps its enums as `storage`. `down` drops it, once nothing uses it.
///
/// On a database that has nothing to run for the enum, the file is still
/// written, and says so: applied, it is what records the enum, its name and
/// its values.
pub fn generate_enum_create_file(created: &CreateEnumType, storage: EnumStorage) -> String {
    let mut plan = BuilderPlan::plan(storage);
    plan.create_enum_type(&created.name, &created.values);
    plan.when_nothing_runs(nothing_to_run(&created.name))
        .build()
}
