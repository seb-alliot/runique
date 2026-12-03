use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn delete_table(
        &mut self,
        name: &str,
        if_exists: bool,
    ) -> &mut Self {
        self.case(Instruction::Delete(Delete::Table {
            name: name.to_string(),
            if_exists,
        }))
    }
}
