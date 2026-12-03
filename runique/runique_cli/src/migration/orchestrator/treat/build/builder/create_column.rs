use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn create_column(
        &mut self,
        table: &str,
        column: &ParsedColumn,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::Column {
            table: table.to_string(),
            column: column.clone(),
        }))
    }
}
