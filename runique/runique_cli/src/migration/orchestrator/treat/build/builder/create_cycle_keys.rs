use super::*;

impl BuilderPlan {
    pub(in crate::migration::orchestrator::treat::build) fn create_cycle_keys(
        &mut self,
        keys: &[(String, ParsedFk)],
    ) -> &mut Self {
        self.case(Instruction::Create(Create::CycleKeys {
            keys: keys.to_vec(),
        }))
    }
}
