use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn delete_enum_type(
        &mut self,
        name: &str,
        values: &[String],
    ) -> &mut Self {
        self.case(Instruction::Delete(Delete::EnumType(DeleteEnumType {
            name: name.to_string(),
            values: values.to_vec(),
        })))
    }
}
