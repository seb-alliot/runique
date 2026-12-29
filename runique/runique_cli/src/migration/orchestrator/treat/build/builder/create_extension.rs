use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn create_extension(
        &mut self,
        name: &str,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::Extension {
            name: name.to_string(),
        }))
    }
}
