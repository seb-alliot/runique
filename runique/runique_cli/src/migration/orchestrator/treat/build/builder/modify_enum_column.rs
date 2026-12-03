use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn modify_enum_column(
        &mut self,
        table: &str,
        from: &ParsedColumn,
        to: &ParsedColumn,
    ) -> &mut Self {
        self.case(Instruction::Modify(Modify::EnumColumn {
            table: table.to_string(),
            from: from.clone(),
            to: to.clone(),
        }))
    }
}
