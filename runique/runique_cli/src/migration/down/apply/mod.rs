//! `migration down` 4: the files of the project follow the database, in one
//! batch: prepared (`prepare`), declared with its journal (`journal`), then
//! written (`write_files`).
mod journal;
mod prepare;
pub(crate) mod report;
mod write_files;

use anyhow::Result;
use runique_dsl::ast::PkType;

use self::report::DownReport;
use super::collect_data::TakenBack;
use crate::master::Paths;

/// Takes the migrations `taken`, the most recent first, out of the files of
/// the project.
pub(super) fn apply(
    primary_key: PkType,
    paths: &Paths,
    taken: Vec<TakenBack>,
) -> Result<DownReport> {
    // The snapshots are read and written with `Pk` as the project has it.
    runique_dsl::with_project_pk(primary_key, || {
        prepare::prepare(paths, taken)?.journal(paths)?.write()
    })
}
