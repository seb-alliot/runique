use super::*;

impl BuilderPlan {
    /// `target`: the name the table it points to has at that moment.
    pub(in crate::migration::orchestrator::treat::build) fn delete_key(
        &mut self,
        table: &str,
        name: String,
        key: &ParsedFk,
        target: &str,
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Delete(Delete::Key {
            table: table.to_string(),
            name,
            key: key.clone(),
            target: target.to_string(),
            file,
        }))
    }
}
