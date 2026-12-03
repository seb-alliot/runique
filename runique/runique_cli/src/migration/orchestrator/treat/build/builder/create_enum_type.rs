use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn create_enum_type(
        &mut self,
        name: &str,
        values: &[String],
    ) -> &mut Self {
        self.case(Instruction::Create(Create::EnumType(CreateEnumType {
            name: name.to_string(),
            values: values.to_vec(),
        })))
    }
}
