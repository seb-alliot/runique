use crate::migration::{
    data::enum_type::create::CreateEnumType, orchestrator::treat::build::builder::BuilderPlan,
};

/// Generates the migration file that creates an enum. `down` drops it, once
/// nothing uses it.
pub fn generate_enum_create_file(created: &CreateEnumType) -> String {
    let mut plan = BuilderPlan::new();
    plan.create_enum_type(&created.name, &created.values);
    plan.build()
}
