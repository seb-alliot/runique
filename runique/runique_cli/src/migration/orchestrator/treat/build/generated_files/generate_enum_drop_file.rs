use crate::migration::{
    data::enum_type::delete::DeleteEnumType,
    orchestrator::treat::build::{builder::BuilderPlan, instruction::Delete},
};

/// Generates the migration file that drops an enum. `down` creates it
/// again with its values.
pub fn generate_enum_drop_file(deleted: &DeleteEnumType) -> String {
    let mut plan = BuilderPlan::new();
    plan.case(Delete::EnumType(deleted.clone()));
    plan.build()
}
