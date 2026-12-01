use super::repaired::repaired;
use anyhow::Result;
use std::path::Path;

/// Repairs a run the power cut short in `dir`, before the command reads
/// anything there. When files changed since, the repair touches nothing: they
/// are listed for the user to put right.
pub(crate) fn repair_interrupted_run(dir: &Path) -> Result<()> {
    repaired(dir, crate::atomic::recover_from(dir))
}
