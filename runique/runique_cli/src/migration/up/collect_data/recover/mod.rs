use crate::{master::Paths, migration::utils::recover::repair_interrupted_crate};
use anyhow::Result;

/// `migration up` 1.2: takes back a run the power cut short, before any file is
/// read.
pub(in crate::migration::up) fn recover(paths: &Paths) -> Result<()> {
    repair_interrupted_crate(paths)
}
