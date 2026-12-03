use super::*;

impl BuilderPlan {
    /// `from` and `to`: the (table, target) names the key is named for,
    /// before and after. `target`: the name its target has at that moment.
    pub(in crate::migration::orchestrator::treat::build) fn rename_key(
        &mut self,
        table: &str,
        from: (&str, &str),
        to: (&str, &str),
        key: &ParsedFk,
        target: &str,
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::Key {
            table: table.to_string(),
            from: (from.0.to_string(), from.1.to_string()),
            to: (to.0.to_string(), to.1.to_string()),
            key: key.clone(),
            target: target.to_string(),
        }))
    }
}
