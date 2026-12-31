//! The migration commands of `runique`, run for real: every change a project
//! can make to its models, destructive or not, there and back.
//!
//! The installed command works in throwaway projects under
//! `target/migration_cli/`, each on a database of its own (`migration_cli_*`)
//! in the containers of `docker-compose.yml`. demo-app's models, migrations and
//! database are never touched. What the tables hold and refuse is read through
//! `runique_test`.
//!
//! These tests compile a migration crate at each step, so they are ignored by
//! default. From the root of the repository:
//!
//! ```text
//! cargo install --path runique/runique_cli --locked
//! cargo test -p demo-app migration_cli -- --ignored --nocapture --test-threads=1
//! ```
//!
//! For another engine, add `--no-default-features --features mysql` (or
//! `sqlite`) before `--`. The output of every command is kept in
//! `target/migration_cli/logs/`. A project that fails keeps its database.
//!
//! The terminal the questions are asked in comes from `script` (util-linux):
//! Linux only.

#[macro_use]
mod case;
mod answers;
mod console;
mod database;
mod project;

mod columns;
mod conversions;
mod defaults;
mod enums;
mod extended_tables;
mod indexes;
mod keys;
mod list_fields;
mod questions;
mod refusals;
mod rollback;
mod tables;
mod unchanged;
