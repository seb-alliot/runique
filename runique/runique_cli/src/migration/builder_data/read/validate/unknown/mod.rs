//! Read 3.3: a migration the database applied that `lib.rs` doesn't name.
use super::ValidateParallel;
use crate::migration::{builder_data::read::ReadState, utils::migration_status::MigrationStatus};
use anyhow::Result;
use runique_i18n::tf;

pub(in crate::migration::builder_data::read) struct ValidateUnknown {
    pub(in crate::migration::builder_data::read) state: ReadState,
}

impl ValidateParallel {
    /// Refuses every migration of status `Unknown`, all named at once: the
    /// database is not the one of this project.
    pub(in crate::migration::builder_data::read) fn validate_unknown(
        self,
    ) -> Result<ValidateUnknown> {
        let unknown: Vec<&str> = self
            .state
            .migrations
            .iter()
            .filter_map(|file| match file.status {
                MigrationStatus::Unknown => Some(file.name.as_str()),
                MigrationStatus::NeverApplied
                | MigrationStatus::NotAppliedHere
                | MigrationStatus::NotFinished
                | MigrationStatus::Finished => None,
            })
            .collect();
        if !unknown.is_empty() {
            anyhow::bail!(
                "{}",
                tf(
                    runique_i18n::keys::cli::makemigrations::error::APPLIED_UNKNOWN,
                    &[unknown.join("\n  ")]
                )
            );
        }
        Ok(ValidateUnknown { state: self.state })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::utils::migration_status::MigrationFile;

    fn read_with(migrations: &[(&str, MigrationStatus)]) -> ValidateParallel {
        ValidateParallel {
            state: ReadState {
                migrations: migrations
                    .iter()
                    .map(|(name, status)| MigrationFile {
                        name: name.to_string(),
                        status: *status,
                    })
                    .collect(),
                ..ReadState::default()
            },
        }
    }

    #[test]
    fn every_other_status_passes_and_keeps_what_was_read() {
        let read = read_with(&[
            ("m1", MigrationStatus::NeverApplied),
            ("m2", MigrationStatus::NotAppliedHere),
            ("m3", MigrationStatus::NotFinished),
            ("m4", MigrationStatus::Finished),
        ])
        .validate_unknown()
        .unwrap();
        assert_eq!(read.state.migrations.len(), 4);
        assert!(read_with(&[]).validate_unknown().is_ok());
    }

    // Every unknown migration is named, in the order of the status, and no
    // other one.
    #[test]
    fn the_unknown_migrations_are_refused_all_named_at_once() {
        let error = read_with(&[
            ("m1", MigrationStatus::Unknown),
            ("m2", MigrationStatus::Finished),
            ("m3", MigrationStatus::Unknown),
        ])
        .validate_unknown()
        .err()
        .expect("refused")
        .to_string();
        assert_eq!(
            error,
            tf(
                runique_i18n::keys::cli::makemigrations::error::APPLIED_UNKNOWN,
                &["m1\n  m3"]
            )
        );
    }
}
