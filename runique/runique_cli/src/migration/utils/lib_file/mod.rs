//! The `lib.rs` of a migration crate, read into a small model and written
//! back from it: what reads it and what writes it share this reader.
//!
//! `sea-orm-cli migrate init` is the documented first step to bootstrap the
//! `migration` crate (Cargo.toml + main.rs) before ever running `makemigrations`
//! — its own generated `lib.rs` uses a different shape than Runique's (single-line
//! `vec![Box::new(X::Migration)]`, `pub use sea_orm_migration::prelude::*;`) that
//! broke the old line-based `.replacen(...)` patching: the `vec![` search matched
//! but inserted new entries *after* the whole (already-closed) vec statement
//! instead of inside it, and framework migrations landed outside `Migrator::migrations()`
//! entirely — syntactically invalid output. Parsing into a small in-memory model
//! and always re-rendering canonically sidesteps every formatting assumption.
mod extract_box_entries;
mod find_vec_span;
mod initial_lib;
mod lib_path;
mod lib_state;
mod parse_lib_state;
mod position_framework_migrations;
mod render_lib;

pub(crate) use extract_box_entries::extract_box_entries;
pub(crate) use find_vec_span::find_vec_span;
pub(crate) use initial_lib::initial_lib;
pub use lib_path::lib_path;
pub(crate) use lib_state::LibState;
pub(crate) use parse_lib_state::parse_lib_state;
pub(crate) use position_framework_migrations::position_framework_migrations;
pub(crate) use render_lib::render_lib;

/// Literal placeholder module name `sea-orm-cli migrate init` always generates
/// (a fixed string, not templated with a timestamp — confirmed by direct testing).
pub(crate) const SEA_ORM_CLI_PLACEHOLDER_MODULE: &str = "m20220101_000001_create_table";
