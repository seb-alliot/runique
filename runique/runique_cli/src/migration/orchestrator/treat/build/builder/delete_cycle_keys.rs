use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn delete_cycle_keys(
        &mut self,
        keys: &[(&str, &ParsedFk)],
    ) -> &mut Self {
        self.case(Instruction::Delete(Delete::CycleKeys { keys: owned(keys) }))
    }
}
