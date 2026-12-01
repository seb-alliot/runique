//! `migration down` 2: only the database is written.
mod database;
mod snapshot;

pub(super) use database::database;
