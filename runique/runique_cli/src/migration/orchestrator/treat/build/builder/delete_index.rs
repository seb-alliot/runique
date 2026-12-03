use super::*;

impl BuilderPlan {
    /// `named_for`: the table name the index is named for.
    pub(in crate::migration::orchestrator::treat::build) fn delete_index(
        &mut self,
        table: &str,
        named_for: &str,
        index: &ParsedIndex,
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Delete(Delete::Index {
            table: table.to_string(),
            named_for: named_for.to_string(),
            index: index.clone(),
            file,
        }))
    }
}
