use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn create_table(
        &mut self,
        schema: &ParsedSchema,
        forward: &[&ParsedFk],
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::Table {
            schema: schema.clone(),
            forward: forward.iter().map(|key| (*key).clone()).collect(),
            file,
        }))
    }
}
