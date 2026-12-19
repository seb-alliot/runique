//! An index: created, dropped, renamed; and what tells two indexes apart.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod rename;

mod index_identity;
mod left_behind;
mod parsed_index;

use index_identity::index_identity;
use left_behind::left_behind;
pub use parsed_index::ParsedIndex;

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
