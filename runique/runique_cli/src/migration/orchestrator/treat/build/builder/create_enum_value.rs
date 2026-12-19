use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn create_enum_value(
        &mut self,
        added: &CreateEnumValue,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::EnumValue(added.clone())))
    }
}
