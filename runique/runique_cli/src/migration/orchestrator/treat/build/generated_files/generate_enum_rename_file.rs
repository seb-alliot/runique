use crate::migration::{
    data::enum_type::rename::RenameEnumType, orchestrator::treat::build::builder::BuilderPlan,
};

/// Generates the migration file that renames an enum. `down` gives it its
/// former name back.
pub fn generate_enum_rename_file(renamed: &RenameEnumType) -> String {
    let mut plan = BuilderPlan::new();
    plan.rename_enum_type(&renamed.from, &renamed.to);
    plan.build()
}
