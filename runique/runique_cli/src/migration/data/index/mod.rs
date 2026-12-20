//! An index: created, dropped, renamed; and what tells two indexes apart.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod rename;

mod index_identity;
mod parsed_index;
mod redefined;

use index_identity::index_identity;
pub use parsed_index::ParsedIndex;
use redefined::redefined;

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
