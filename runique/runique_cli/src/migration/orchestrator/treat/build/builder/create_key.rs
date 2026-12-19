use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn create_key(
        &mut self,
        table: &str,
        name: String,
        key: &ParsedFk,
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::Key {
            table: table.to_string(),
            name,
            key: key.clone(),
            target: key.to_table.clone(),
            file,
        }))
    }
}
