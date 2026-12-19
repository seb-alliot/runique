use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn create_index(
        &mut self,
        table: &str,
        index: &ParsedIndex,
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::Index {
            table: table.to_string(),
            index: index.clone(),
            file,
        }))
    }
}
