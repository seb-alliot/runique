//! `migration up` 4.1: the files of the batch, prepared in memory: the
//! snapshots as they are written.
mod extend_snapshot_content;
mod generate_enum_snapshot_file;
mod generate_snapshot_file;
mod snapshot_lengths_marker;
mod snapshot_upgrades;

pub(crate) use extend_snapshot_content::extend_snapshot_content;
pub use generate_enum_snapshot_file::generate_enum_snapshot_file;
pub use generate_snapshot_file::generate_snapshot_file;
pub use snapshot_lengths_marker::SNAPSHOT_LENGTHS_MARKER;
pub(crate) use snapshot_upgrades::snapshot_upgrades;
