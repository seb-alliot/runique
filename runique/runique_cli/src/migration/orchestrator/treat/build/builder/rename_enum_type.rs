use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn rename_enum_type(
        &mut self,
        from: &str,
        to: &str,
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::EnumType(RenameEnumType {
            from: from.to_string(),
            to: to.to_string(),
        })))
    }
}
