use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn delete_key(
        &mut self,
        table: &str,
        name: String,
        key: &ParsedFk,
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Delete(Delete::Key {
            table: table.to_string(),
            name,
            key: key.clone(),
            file,
        }))
    }
}
