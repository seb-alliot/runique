//! A table created, with its columns, its primary key and its inline keys.
mod columns;
mod write;

pub(crate) use write::write;
