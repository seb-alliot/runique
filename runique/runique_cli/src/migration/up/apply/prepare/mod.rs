//! `migration up` 4.1: the files of the batch, prepared in memory: the
//! snapshots as they are written, the ones of a former format written
//! again, and the table snapshots of the former folder moved into
//! `snapshots/tables/`.
mod batch;
mod drop_unused_enum_snapshots;
mod enum_snapshot_upgrades;
mod extend_snapshot_content;
mod generate_enum_snapshot_file;
mod generate_snapshot_file;
mod moved_table_snapshots;
mod prepared_batch;
mod snapshot_lengths_marker;
mod snapshot_upgrades;
mod tables_following_their_enums;
mod without_lengths;

pub(crate) use batch::prepare;
pub(crate) use drop_unused_enum_snapshots::drop_unused_enum_snapshots;
pub use enum_snapshot_upgrades::enum_snapshot_upgrades;
pub(crate) use extend_snapshot_content::extend_snapshot_content;
pub use generate_enum_snapshot_file::generate_enum_snapshot_file;
pub use generate_snapshot_file::generate_snapshot_file;
pub(crate) use moved_table_snapshots::moved_table_snapshots;
pub(crate) use prepared_batch::Prepare;
pub use snapshot_lengths_marker::SNAPSHOT_LENGTHS_MARKER;
pub(crate) use snapshot_upgrades::snapshot_upgrades;
use tables_following_their_enums::tables_following_their_enums;
use without_lengths::without_lengths;
