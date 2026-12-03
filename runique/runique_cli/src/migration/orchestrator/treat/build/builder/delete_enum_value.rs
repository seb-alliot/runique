use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn delete_enum_value(
        &mut self,
        removed: &DeleteEnumValue,
    ) -> &mut Self {
        self.case(Instruction::Delete(Delete::EnumValue(removed.clone())))
    }
}
