//! A table: created with its columns, its primary key and its inline keys;
//! renamed; dropped.
pub(crate) mod create;
pub(crate) mod delete;
mod parsed_schema;
pub(crate) mod rename;

pub use parsed_schema::ParsedSchema;
