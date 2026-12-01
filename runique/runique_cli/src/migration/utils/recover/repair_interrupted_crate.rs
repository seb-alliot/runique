use super::{repair_interrupted_run, repair_interrupted_run_with_entities};
use crate::master::{Paths, crate_dir, runnable};
use anyhow::Result;
use std::path::Path;

/// Repairs what a run cut short left in the migration crate, whichever
/// command it was: the crate itself, then its `src`, whose runs may also
/// have rewritten entity files. A creation of the crate cut short is undone
/// whole: the crate is then refused as missing, as the master refuses it.
pub(crate) fn repair_interrupted_crate(paths: &Paths) -> Result<()> {
    repair_interrupted_run(Path::new(crate_dir(&paths.migrations)))?;
    repair_interrupted_run_with_entities(Path::new(&paths.migrations), Path::new(&paths.entities))?;
    runnable(&paths.migrations)
}
