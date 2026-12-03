use super::{repair_interrupted_run, repair_interrupted_run_with_entities};
use crate::master::{Paths, crate_dir, display::run_repaired, runnable};
use anyhow::Result;
use std::path::Path;

/// Repairs what a run cut short left in the migration crate, whichever
/// command it was: the crate itself, then its `src`, whose runs may also
/// have rewritten entity files. A creation of the crate cut short is undone
/// whole: the crate is then refused as missing, as the master refuses it.
pub(crate) fn repair_interrupted_crate(paths: &Paths) -> Result<()> {
    let (crate_folder, migrations) = (
        Path::new(crate_dir(&paths.migrations)),
        Path::new(&paths.migrations),
    );
    // Said here until `migration up`, `down` and `status` hand their result
    // to the master (morceaux 8 and 12).
    if repair_interrupted_run(crate_folder)? {
        run_repaired(crate_folder);
    }
    if repair_interrupted_run_with_entities(migrations, Path::new(&paths.entities))? {
        run_repaired(migrations);
    }
    runnable(&paths.migrations)
}
