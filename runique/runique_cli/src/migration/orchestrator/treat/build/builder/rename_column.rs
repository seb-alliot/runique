use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn rename_column(
        &mut self,
        table: &str,
        from: &str,
        to: &str,
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::Column {
            table: table.to_string(),
            from: from.to_string(),
            to: to.to_string(),
        }))
    }
}
