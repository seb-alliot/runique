use std::path::Path;

use anyhow::Result;

use super::repaired::repaired;

/// `repair_interrupted_run` for the migrations folder, whose runs may also have been
/// rewriting entity files (`migration up` taking out a `changed_from`).
pub(crate) fn repair_interrupted_run_with_entities(dir: &Path, entities: &Path) -> Result<bool> {
    repaired(dir, crate::atomic::recover_from_both(dir, Some(entities)))
}
