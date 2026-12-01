//! A table created, with its columns, its primary key and its inline keys.
mod columns;
mod find;
mod write;

pub use find::find;
pub(crate) use write::write;
