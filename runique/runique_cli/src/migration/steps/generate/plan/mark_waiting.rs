use super::*;

/// A generated migration as it is written: tagged as waiting, and saying
/// which migration of `starting_points` it starts from for its table or its enum.
pub(super) fn mark_waiting(content: String, module: &str, starting_points: &[String]) -> String {
    let target = module_target(module);
    let from = starting_points
        .iter()
        .rev()
        .find(|m| target.is_some() && module_target(m) == target)
        .map_or("none", String::as_str);
    format!("{WAIT_MIGRATION}\n{FROM_MIGRATION}{from}\n{content}")
}
