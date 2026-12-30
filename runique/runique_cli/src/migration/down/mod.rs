//! `migration down`: rolls back the last migrations of `lib.rs`. The
//! database is rolled back, with the values its rows need, then the
//! snapshots, the models and the files of the migrations follow it.
mod apply;
mod collect_data;
mod migrate_down;
mod treat;
mod validate;

pub(crate) use apply::report::DownReport;
pub(crate) use migrate_down::down;

/// Takes the last `count` migrations of `files` out of the files of a
/// project, as `down` does once the database rolled them back.
#[cfg(test)]
pub(crate) fn files_rolled_back(
    paths: &crate::master::Paths,
    mut files: Vec<crate::migration::utils::migration_status::MigrationFile>,
    count: usize,
) -> anyhow::Result<DownReport> {
    files.reverse();
    files.truncate(count);
    let taken = collect_data::taken_back(&paths.migrations, &files)?;
    apply::apply(runique_dsl::ast::PkType::I32, paths, taken)
}
