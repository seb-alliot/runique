//! `migration up` 4: what follows a run that succeeded.
pub(crate) mod prepare;

mod action_and_table;
mod applied_renames;
mod dropped_table;
mod enum_target;
mod journal;
mod migration_target;
mod record_applied;
mod renamed_table;
pub(crate) mod report;
mod scan_entities;
mod without_marker;
mod write_files;

pub(crate) use action_and_table::action_and_table;
pub use dropped_table::dropped_table;
pub use enum_target::enum_target;
pub use migration_target::migration_target;
pub use record_applied::{Recorded, record_applied};
pub use renamed_table::renamed_table;
pub use scan_entities::scan_entities;
pub use without_marker::without_marker;

use crate::master::Paths;
use anyhow::Result;
use runique_dsl::ast::PkType;

/// Gives the migrations of `to_finish` the end of their application, see
/// [`record_applied`].
pub(super) fn apply(primary_key: PkType, paths: &Paths, to_finish: &[String]) -> Result<Recorded> {
    // The snapshots are written from the models: `Pk` as the project has it.
    runique_dsl::with_project_pk(primary_key, || {
        record_applied(&paths.entities, &paths.migrations, to_finish)
    })
}
