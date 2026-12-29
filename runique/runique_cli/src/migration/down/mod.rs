//! `migration down`: rolls back the last migrations of `lib.rs`. The
//! database is rolled back, with the values its rows need; the snapshots and
//! the files of the migrations are not written yet.
mod apply;
mod collect_data;
mod migrate_down;
mod treat;
mod validate;

pub(crate) use migrate_down::down;
