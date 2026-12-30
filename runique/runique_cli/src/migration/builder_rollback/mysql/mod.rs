//! A migration MySQL stopped halfway. MySQL keeps each change of a table as
//! soon as it is made, where PostgreSQL and SQLite take a whole run back:
//! what the migration changed before its error is undone here.
//!
//! - `definition`: the tables, as `SHOW CREATE TABLE` gives them;
//! - `statement`: a statement that ran, read;
//! - `names`: the name each table and each column had before the migration,
//!   followed through its statements;
//! - `steps`: the statements that give the tables their former definition;
//! - `undo`: the migration run, then undone when it fails;
//! - `told`: what is told of it.
//!
//! The statements are raw SQL, as a last resort: sea has no `SHOW CREATE
//! TABLE`, and can't write a definition MySQL gave as a text.
mod definition;
mod names;
mod statement;
mod steps;
mod told;
mod undo;

#[cfg(test)]
pub(crate) use definition::read_tables;
#[cfg(test)]
pub(crate) use told::Told;
pub(crate) use undo::one_migration;
#[cfg(test)]
pub(crate) use undo::undone;
