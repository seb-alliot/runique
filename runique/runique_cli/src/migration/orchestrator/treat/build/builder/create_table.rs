use super::*;

impl BuilderPlan {
    /// `renamed`: the tables that have another name at that moment than the
    /// one `schema` points to.
    pub(in crate::migration::orchestrator::treat::build) fn create_table(
        &mut self,
        schema: &ParsedSchema,
        forward: &[ParsedFk],
        renamed: &[RenameTable],
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::Table {
            schema: schema.clone(),
            forward: forward.to_vec(),
            renamed: renamed.to_vec(),
            file,
        }))
    }
}
