//! The type of an enum: an object of its own under PostgreSQL, created,
//! renamed and dropped; nothing in the database where an enum is kept as
//! text.
pub(crate) mod create;
pub(crate) mod delete;
mod parsed_enum;
pub(crate) mod rename;
mod type_name;

#[cfg(test)]
mod tests;

pub use parsed_enum::ParsedEnum;
pub(crate) use type_name::{file_name, quoted_name, type_name, written_name};
