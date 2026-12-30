use crate::migration::{
    data::enum_type::create::CreateEnumType,
    orchestrator::treat::build::{builder::BuilderPlan, instruction::Create},
};

/// Generates the migration file that creates an enum. `down` drops it, once
/// nothing uses it.
pub fn generate_enum_create_file(created: &CreateEnumType) -> String {
    let mut plan = BuilderPlan::new();
    plan.case(Create::EnumType(created.clone()));
    plan.build()
}
