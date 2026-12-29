//! The status of each migration of a project: one reading, shared by the
//! commands. Three facts make a status: the migration is a module of
//! `lib.rs` or not, `seaql_migrations` records it or not, its file carries
//! the waiting mark or not. They are read here and nowhere else: a command
//! only sees the status, and does its `match` on it.
mod apply;
pub(crate) mod collect_data;
mod file_status;
mod read_by_url;
mod read_known;
mod refuse_unknown;
mod treat;
mod validate;

#[cfg(test)]
pub(crate) use file_status::migration_files;
pub(crate) use file_status::{MigrationFile, MigrationStatus, read};
#[cfg(all(test, feature = "sqlite"))]
pub(crate) use file_status::{database_recording, lib_declaring};
pub(crate) use read_by_url::read_by_url;
pub(crate) use read_known::read_known;
pub(crate) use refuse_unknown::refuse_unknown;
