use super::*;

impl BuilderPlan {
    /// `from` and `to`: the name of the key, before and after. `target`: the
    /// name the table it points to has at that moment.
    pub(in crate::migration::orchestrator::treat::build) fn rename_key(
        &mut self,
        table: &str,
        from: &str,
        to: &str,
        key: &ParsedFk,
        target: &str,
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::Key {
            table: table.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            key: key.clone(),
            target: target.to_string(),
        }))
    }
}
