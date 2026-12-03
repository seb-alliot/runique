use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn modify_column_type(
        &mut self,
        column: &str,
        from: ColumnType,
        to: ColumnType,
    ) -> &mut Self {
        self.case(Instruction::Modify(Modify::ColumnType {
            column: column.to_string(),
            from,
            to,
        }))
    }
}
