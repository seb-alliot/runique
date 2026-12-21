//! A foreign key: added to, removed from or renamed on an existing table
//! through Runique, which does it as the engine needs; a plain statement of
//! SeaORM in an FK cycle and in a snapshot.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod rename;

mod add_in_place;
mod drop_in_place;
mod drop_statement;
mod fk_constraint_name;
mod key_identity;
mod key_now;
mod parsed_fk;
mod renamed_key;
mod render_fk_create;
mod statement;
mod supported;

use add_in_place::add_in_place;
use drop_in_place::drop_in_place;
use drop_statement::drop_statement;
use fk_constraint_name::fk_constraint_name;
use key_identity::key_identity;
use key_now::key_now;
pub use parsed_fk::ParsedFk;
pub use renamed_key::RenamedKey;
pub(crate) use render_fk_create::render_fk_create;
pub(crate) use statement::statement;
pub use supported::key_changes_supported;

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) fn sample_key() -> crate::migration::types::ParsedFk {
    use crate::migration::types::{FkAction, ParsedFk};
    ParsedFk {
        from_column: "author_id".into(),
        to_table: "authors".into(),
        to_column: "id".into(),
        more_columns: Vec::new(),
        on_delete: FkAction::Cascade,
        on_update: FkAction::NoAction,
        name: None,
    }
}
