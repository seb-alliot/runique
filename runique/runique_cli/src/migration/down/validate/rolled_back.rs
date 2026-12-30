use anyhow::Result;

use crate::migration::{
    down::collect_data::TakenBack,
    utils::migration_status::{MigrationFile, MigrationStatus, read_by_url},
};

/// Of the migrations `taken`, the most recent first, those that come before
/// the first one the database still holds: MySQL keeps what it rolled back
/// before an error. Read by the address the crate was given, the master's
/// connection being closed.
pub(in crate::migration::down) async fn rolled_back(
    url: &str,
    migrations_path: &str,
    taken: Vec<TakenBack>,
) -> Result<Vec<TakenBack>> {
    if !taken.iter().any(|migration| migration.applied) {
        return Ok(taken);
    }
    let files = read_by_url(url, migrations_path).await?;
    Ok(before_the_first_held(taken, &files))
}

fn before_the_first_held(taken: Vec<TakenBack>, files: &[MigrationFile]) -> Vec<TakenBack> {
    let held = |module: &str| {
        files.iter().any(|file| {
            file.name == module
                && match file.status {
                    MigrationStatus::Finished
                    | MigrationStatus::NotFinished
                    | MigrationStatus::Unknown => true,
                    MigrationStatus::NeverApplied | MigrationStatus::NotAppliedHere => false,
                }
        })
    };
    taken
        .into_iter()
        .take_while(|migration| !held(&migration.module))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        down::collect_data::LeftInFiles, utils::migration_status::migration_files,
    };

    #[test]
    fn what_the_database_still_holds_and_what_is_older_stay() {
        let of = |held: MigrationStatus| {
            let taken = ["m4", "m3", "m2", "m1"]
                .map(|module| TakenBack {
                    module: module.to_string(),
                    applied: true,
                    left: LeftInFiles::ItsFileOnly,
                })
                .into();
            let files = migration_files(&[
                ("m1", MigrationStatus::NotAppliedHere),
                ("m2", held),
                ("m3", MigrationStatus::NotAppliedHere),
                ("m4", MigrationStatus::NeverApplied),
            ]);
            before_the_first_held(taken, &files)
                .into_iter()
                .map(|migration| migration.module)
                .collect::<Vec<_>>()
        };
        assert_eq!(of(MigrationStatus::Finished), ["m4", "m3"]);
        assert_eq!(of(MigrationStatus::NotFinished), ["m4", "m3"]);
        assert_eq!(
            of(MigrationStatus::NotAppliedHere),
            ["m4", "m3", "m2", "m1"]
        );
    }
}
