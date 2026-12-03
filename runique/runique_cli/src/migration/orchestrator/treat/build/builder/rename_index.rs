use super::*;

impl BuilderPlan {
    /// `from` and `to`: the index, and the table name it is named for.
    pub(in crate::migration::orchestrator::treat::build) fn rename_index(
        &mut self,
        table: &str,
        from: (&ParsedIndex, &str),
        to: (&ParsedIndex, &str),
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::Index {
            table: table.to_string(),
            from: (from.0.clone(), from.1.to_string()),
            to: (to.0.clone(), to.1.to_string()),
        }))
    }
}
