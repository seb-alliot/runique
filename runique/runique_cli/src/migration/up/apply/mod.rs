//! `migration up` 4: what follows a run that succeeded.
mod applied_renames;
mod finish_migrations;
mod journal;
mod migration_subject;
pub(crate) mod prepare;
mod record_applied;
pub(crate) mod report;
mod scan_entities;
mod without_marker;
mod write_files;

#[cfg(test)]
pub(crate) use applied_renames::cleared_files;
pub(crate) use applied_renames::{directive_at, with_its_blanks};
pub(in crate::migration::up) use finish_migrations::apply;
pub use migration_subject::dropped_table::dropped_table;
pub use migration_subject::enum_target::enum_target;
pub use migration_subject::migration_target::migration_target;
pub use migration_subject::renamed_table::renamed_table;
pub use record_applied::{Recorded, record_applied};
pub use scan_entities::scan_entities;
pub use without_marker::without_marker;
