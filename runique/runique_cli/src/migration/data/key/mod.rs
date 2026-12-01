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
mod guard;
mod key_identity;
mod not_in;
mod parsed_fk;
mod refused;
mod renamed_key;
mod render_fk_create;
mod statement;
mod supported;

pub(crate) use fk_constraint_name::fk_constraint_name;
pub(crate) use guard::key_changes_guard;
pub(crate) use render_fk_create::render_fk_create;
pub(crate) use statement::statement;
pub use supported::key_changes_supported;

use add_in_place::add_in_place;
use drop_in_place::drop_in_place;
use drop_statement::drop_statement;
use key_identity::key_identity;
use not_in::not_in;
pub use parsed_fk::ParsedFk;
use refused::refused;
pub use renamed_key::RenamedKey;

#[cfg(test)]
pub(crate) fn sample_key() -> crate::migration::types::ParsedFk {
    use crate::migration::types::{FkAction, ParsedFk};
    ParsedFk {
        from_column: "author_id".into(),
        to_table: "authors".into(),
        to_column: "id".into(),
        on_delete: FkAction::Cascade,
        on_update: FkAction::NoAction,
    }
}
