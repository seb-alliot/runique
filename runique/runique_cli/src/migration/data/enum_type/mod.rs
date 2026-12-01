//! The type of an enum: an object of its own under PostgreSQL, created,
//! renamed and dropped; nothing in the database where an enum is kept as
//! text.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod rename;
mod type_name;

pub(crate) use type_name::type_name;
