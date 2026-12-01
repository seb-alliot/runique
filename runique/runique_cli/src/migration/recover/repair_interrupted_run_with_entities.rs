use super::repaired::repaired;
use anyhow::Result;
use std::path::Path;

/// `repair_interrupted_run` for the migrations folder, whose runs may also have been
/// rewriting entity files (`migration up` taking out a `renamed_from`).
pub(crate) fn repair_interrupted_run_with_entities(dir: &Path, entities: &Path) -> Result<()> {
    repaired(dir, crate::atomic::recover_from_both(dir, Some(entities)))
}
