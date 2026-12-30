use crate::migration::{
    data::enum_type::delete::DeleteEnumType, orchestrator::treat::build::builder::BuilderPlan,
};

/// Generates the migration file that drops an enum. `down` creates it
/// again with its values.
pub fn generate_enum_drop_file(deleted: &DeleteEnumType) -> String {
    let mut plan = BuilderPlan::new();
    plan.delete_enum_type(&deleted.name, &deleted.values);
    plan.build()
}
