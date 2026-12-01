//! An index: created, dropped, renamed; and what creating and dropping
//! share, the indexes one side has alone and the check a foreign key's own
//! index is written under.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod rename;

mod fk_index_column;
mod guarded;
mod not_in;
mod parsed_index;
mod unless_mysql_fk;

use fk_index_column::fk_index_column;
use guarded::guarded;
use not_in::not_in;
pub use parsed_index::ParsedIndex;
use unless_mysql_fk::unless_mysql_fk;

#[cfg(test)]
pub(crate) fn sample_index(name: &str, column: &str) -> crate::migration::types::ParsedIndex {
    crate::migration::types::ParsedIndex {
        name: name.into(),
        columns: vec![column.into()],
        unique: false,
    }
}
