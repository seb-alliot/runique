//! `migration down` 1.3: the migrations to roll back, and their status.
use anyhow::Result;

use crate::{
    master::Connection,
    migration::utils::migration_status::{MigrationFile, MigrationStatus, read_known},
};

/// The migrations to roll back, the most recent first, each with its status.
pub(in crate::migration::down) struct CollectStatus {
    pub(in crate::migration::down) to_undo: Vec<MigrationFile>,
}

impl CollectStatus {
    /// How many of them the database applied: the `down` of SeaORM counts
    /// only those, from the end of `lib.rs`.
    pub(in crate::migration::down) fn applied(&self) -> u32 {
        self.to_undo
            .iter()
            .filter(|file| match file.status {
                MigrationStatus::NotFinished | MigrationStatus::Finished => true,
                MigrationStatus::NeverApplied
                | MigrationStatus::NotAppliedHere
                | MigrationStatus::Unknown => false,
            })
            .count() as u32
    }
}

/// `migration down` 1.3: reads the status of every migration (the shared
/// reading), then keeps the last `count` of `lib.rs`, whatever their status.
/// The framework's own are never among them: they are no module of `lib.rs`.
pub(in crate::migration::down) async fn status(
    connection: &Connection,
    migrations_path: &str,
    count: u32,
) -> Result<CollectStatus> {
    let migrations = read_known(&connection.db, migrations_path).await?;
    Ok(CollectStatus {
        to_undo: migrations.into_iter().rev().take(count as usize).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::utils::migration_status::migration_files;

    // Only what the database applied is handed to SeaORM: a migration never
    // applied, or applied elsewhere, is rolled back by its files alone.
    #[test]
    fn only_what_the_database_applied_is_counted() {
        let status = CollectStatus {
            to_undo: migration_files(&[
                ("m4", MigrationStatus::NeverApplied),
                ("m3", MigrationStatus::NotFinished),
                ("m2", MigrationStatus::NotAppliedHere),
                ("m1", MigrationStatus::Finished),
            ]),
        };
        assert_eq!(status.applied(), 2);
        assert_eq!(
            CollectStatus {
                to_undo: Vec::new()
            }
            .applied(),
            0
        );
    }
}
