//! A foreign key: added to, removed from or renamed on an existing table
//! through Runique, which does it as the engine needs; a plain statement of
//! SeaORM in an FK cycle and in a snapshot.
mod add_in_place;
mod added_again;
pub(crate) mod create;
pub(crate) mod delete;
mod drop_in_place;
mod drop_statement;
mod fk_constraint_name;
mod key_identity;
mod key_now;
mod parsed_fk;
pub(crate) mod rename;
mod renamed_key;
mod render_fk_create;
mod sample_key;
mod statement;
mod supported;
#[cfg(test)]
mod tests;

use add_in_place::add_in_place;
pub(crate) use added_again::added_again;
use drop_in_place::drop_in_place;
use drop_statement::drop_statement;
use fk_constraint_name::fk_constraint_name;
use key_identity::key_identity;
use key_now::{key_followed, key_now};
pub use parsed_fk::ParsedFk;
pub use renamed_key::RenamedKey;
pub(crate) use render_fk_create::render_fk_create;
#[cfg(test)]
pub(crate) use sample_key::sample_key;
pub(crate) use statement::statement;
pub use supported::key_changes_supported;
