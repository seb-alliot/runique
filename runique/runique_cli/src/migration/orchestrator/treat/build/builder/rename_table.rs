use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn rename_table(
        &mut self,
        from: &str,
        to: &str,
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::Table {
            from: from.to_string(),
            to: to.to_string(),
        }))
    }
}
