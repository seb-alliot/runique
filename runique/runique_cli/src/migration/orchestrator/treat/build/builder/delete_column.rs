use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn delete_column(
        &mut self,
        table: &str,
        column: &ParsedColumn,
    ) -> &mut Self {
        self.case(Instruction::Delete(Delete::Column {
            table: table.to_string(),
            column: column.clone(),
        }))
    }
}
