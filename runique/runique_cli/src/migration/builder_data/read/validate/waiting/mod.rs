//! Read 3.4: a migration that is not applied, or not finished.
use anyhow::Result;
#[cfg(test)]
use runique_i18n::tf;

use super::ValidateUnknown;
use crate::{
    migration::{builder_data::read::ReadState, utils::migration_status::MigrationStatus},
    utils::Refusal,
};

pub(in crate::migration::builder_data::read) struct ValidateWaiting {
    pub(in crate::migration::builder_data::read) state: ReadState,
}

impl ValidateUnknown {
    /// Stops on every migration of status `NeverApplied`, `NotAppliedHere`
    /// or `NotFinished`, all named at once, and sends to `migration up`:
    /// `makemigrations` never writes over a migration, and what it compares
    /// with is only true once every migration is applied and finished.
    pub(in crate::migration::builder_data::read) fn validate_waiting(
        self,
    ) -> Result<ValidateWaiting> {
        let waiting: Vec<&str> = self
            .state
            .migrations
            .iter()
            .filter_map(|file| match file.status {
                MigrationStatus::NeverApplied
                | MigrationStatus::NotAppliedHere
                | MigrationStatus::NotFinished => Some(file.name.as_str()),
                // `Unknown` is refused by the step before.
                MigrationStatus::Finished | MigrationStatus::Unknown => None,
            })
            .collect();
        if !waiting.is_empty() {
            return Err(Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::MIGRATIONS_WAITING,
                [waiting.join("\n  ")],
            )
            .into());
        }
        Ok(ValidateWaiting { state: self.state })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::utils::migration_status::MigrationFile;

    fn read_with(migrations: &[(&str, MigrationStatus)]) -> ValidateUnknown {
        ValidateUnknown {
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
    fn migrations_all_finished_pass_and_keep_what_was_read() {
        let read = read_with(&[
            ("m1", MigrationStatus::Finished),
            ("m2", MigrationStatus::Finished),
        ])
        .validate_waiting()
        .unwrap();
        assert_eq!(read.state.migrations.len(), 2);
        assert!(read_with(&[]).validate_waiting().is_ok());
    }

    // Each of the three statuses stops the command on its own.
    #[test]
    fn each_status_that_waits_stops_the_command() {
        for status in [
            MigrationStatus::NeverApplied,
            MigrationStatus::NotAppliedHere,
            MigrationStatus::NotFinished,
        ] {
            let error = read_with(&[("m1", MigrationStatus::Finished), ("m2", status)])
                .validate_waiting()
                .err()
                .unwrap_or_else(|| panic!("{status:?} passed"));
            assert_eq!(
                error.to_string(),
                tf(
                    runique_i18n::keys::cli::makemigrations::error::MIGRATIONS_WAITING,
                    &["m2"]
                ),
                "{status:?}"
            );
            // Told in the console, with the command to run: never a file
            // of `errors/`.
            assert!(Refusal::about_of(&error).is_empty(), "{status:?}");
        }
    }

    // Every one of them is named, in the order of the status, and no
    // finished one.
    #[test]
    fn the_waiting_migrations_are_all_named_at_once() {
        let error = read_with(&[
            ("m1", MigrationStatus::NotFinished),
            ("m2", MigrationStatus::Finished),
            ("m3", MigrationStatus::NotAppliedHere),
            ("m4", MigrationStatus::NeverApplied),
        ])
        .validate_waiting()
        .err()
        .unwrap();
        assert_eq!(
            error.to_string(),
            tf(
                runique_i18n::keys::cli::makemigrations::error::MIGRATIONS_WAITING,
                &["m1\n  m3\n  m4"]
            )
        );
    }
}
