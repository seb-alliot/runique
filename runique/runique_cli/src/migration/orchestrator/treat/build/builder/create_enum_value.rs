use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn create_enum_value(
        &mut self,
        enum_name: &str,
        value: &str,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::EnumValue(CreateEnumValue {
            enum_name: enum_name.to_string(),
            value: value.to_string(),
        })))
    }
}
