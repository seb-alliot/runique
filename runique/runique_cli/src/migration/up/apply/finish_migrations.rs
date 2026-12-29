//! The end of the application of the migrations that ran.
use anyhow::Result;
use runique_dsl::ast::PkType;

use super::{Recorded, record_applied};
use crate::master::Paths;

/// Gives the migrations of `to_finish` the end of their application, see
/// [`record_applied`].
pub(in crate::migration::up) fn apply(
    primary_key: PkType,
    paths: &Paths,
    to_finish: &[String],
) -> Result<Recorded> {
    // The snapshots are written from the models: `Pk` as the project has it.
    runique_dsl::with_project_pk(primary_key, || {
        record_applied(&paths.entities, &paths.migrations, to_finish)
    })
}
