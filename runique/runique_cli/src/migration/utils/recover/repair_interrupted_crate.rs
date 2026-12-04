use std::path::Path;

use anyhow::Result;

use super::repair_interrupted_run_with_entities;
use crate::master::{Paths, display::run_repaired};

/// Repairs what a run cut short left in the migrations folder, whichever
/// command it was, entity files included. The crate itself is not looked
/// at: no command creates it any more (`runique new` does, and repairs its
/// own run), and the master refused a project without it.
pub(crate) fn repair_interrupted_crate(paths: &Paths) -> Result<()> {
    let migrations = Path::new(&paths.migrations);
    // Said here until `migration up`, `down` and `status` hand their result
    // to the master (morceaux 8 and 12).
    if repair_interrupted_run_with_entities(migrations, Path::new(&paths.entities))? {
        run_repaired(migrations);
    }
    Ok(())
}
