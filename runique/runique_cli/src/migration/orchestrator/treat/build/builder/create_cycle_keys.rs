use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn create_cycle_keys(
        &mut self,
        keys: &[(&str, &ParsedFk)],
    ) -> &mut Self {
        self.case(Instruction::Create(Create::CycleKeys { keys: owned(keys) }))
    }
}
