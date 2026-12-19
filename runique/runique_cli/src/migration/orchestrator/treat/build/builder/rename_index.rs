use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn rename_index(
        &mut self,
        table: &str,
        from: &ParsedIndex,
        to: &ParsedIndex,
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::Index {
            table: table.to_string(),
            from: from.clone(),
            to: to.clone(),
        }))
    }
}
