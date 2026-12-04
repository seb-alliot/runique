//! An index: created, dropped, renamed; and what creating and dropping
//! share, the indexes one side has alone and the check a foreign key's own
//! index is written under.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod rename;

mod fk_index_column;
mod guarded;
mod index_identity;
mod parsed_index;
mod unless_mysql_fk;

use fk_index_column::fk_index_column;
use guarded::guarded;
use index_identity::index_identity;
pub use parsed_index::ParsedIndex;
use unless_mysql_fk::unless_mysql_fk;

#[cfg(test)]
pub(crate) fn sample_index(name: &str, column: &str) -> crate::migration::types::ParsedIndex {
    sample_index_on(name, &[column], false)
}

#[cfg(test)]
pub(crate) fn sample_index_on(
    name: &str,
    columns: &[&str],
    unique: bool,
) -> crate::migration::types::ParsedIndex {
    crate::migration::types::ParsedIndex {
        name: name.into(),
        columns: columns.iter().map(|c| c.to_string()).collect(),
        unique,
    }
}
