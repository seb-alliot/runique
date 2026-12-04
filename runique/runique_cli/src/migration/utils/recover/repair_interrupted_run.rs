use std::path::Path;

use anyhow::Result;

use super::repaired::repaired;

/// Repairs a run the power cut short in `dir`, before the command reads
/// anything there. When files changed since, the repair touches nothing: they
/// are listed for the user to put right. True when a cut run was taken back.
pub(crate) fn repair_interrupted_run(dir: &Path) -> Result<bool> {
    repaired(dir, crate::atomic::recover_from(dir))
}
