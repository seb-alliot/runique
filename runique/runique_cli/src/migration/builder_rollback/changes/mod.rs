//! A migration file read back into the changes it makes to the tables and
//! to the enums.
pub(crate) mod arguments;
mod read_changes;
mod schema_change;

pub(crate) use read_changes::read_changes;
pub(crate) use schema_change::SchemaChange;
