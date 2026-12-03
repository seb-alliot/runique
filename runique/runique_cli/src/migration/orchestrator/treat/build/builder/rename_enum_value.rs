use super::*;

impl BuilderPlan {
    /// Once for the enum: `places` are every column that uses it.
    pub(in crate::migration::orchestrator::treat::build) fn rename_enum_value(
        &mut self,
        enum_name: &str,
        from: &str,
        to: &str,
        places: &[EnumPlace],
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::EnumValue(RenameEnumValue {
            enum_name: enum_name.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            places: places.to_vec(),
        })))
    }
}
