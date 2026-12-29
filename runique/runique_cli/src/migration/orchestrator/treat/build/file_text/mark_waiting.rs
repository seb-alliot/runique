use crate::migration::orchestrator::treat::build::*;

/// A generated migration as it is written: tagged as waiting, and saying
/// which migration it starts from for its table or its enum (`from`, as the
/// sort worked it out).
pub(crate) fn mark_waiting(content: String, from: &str) -> String {
    format!("{WAIT_MIGRATION}\n{FROM_MIGRATION}{from}\n{content}")
}
