//! What a generated migration hands over to Runique while it runs: the
//! operations the engines don't do the same way. The file only names the
//! operation; the engine is read on the open connection, so a migration
//! written once behaves as each engine needs, and gains what Runique learns
//! later without being generated again.
//!
//! Each operation is the `execute` of its type in `data`: this module only
//! gives it the public name the generated files call it by, which never
//! changes, and keeps what reads the engine and what launches a migration.
pub(crate) mod engine;
mod launch;
#[cfg(all(test, feature = "sqlite"))]
mod tests;

pub use crate::migration::data::{
    column::{
        delete::execute as drop_column, drop_unique::execute as drop_unique,
        fill_empty_rows::execute as fill_empty_rows, text_default,
    },
    enum_type::{
        create::execute as create_enum_type, delete::execute as drop_enum_type,
        rename::execute as rename_enum_type,
    },
    enum_value::{
        create::execute as add_enum_value, delete::execute as merge_enum_value,
        remove::execute as remove_enum_value, rename::execute as rename_enum_value,
    },
    extension::create::execute as create_extension,
    index::{delete::execute as drop_index, rename::execute as rename_index},
    key::{
        create::execute as add_foreign_key,
        delete::{by_name as drop_foreign_key, execute as remove_foreign_key},
        key_changes_supported,
        rename::execute as rename_foreign_key,
    },
    table::rebuild::execute as rebuild_table,
};
pub use launch::RuniqueMigrator;
