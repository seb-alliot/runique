//! A column that enters an enum or leaves it, the type such a column has in
//! the database, and where an enum is used.
pub(crate) mod update;

mod enum_column_type;
mod enum_place;

pub(crate) use enum_column_type::enum_column_type;
pub use enum_place::EnumPlace;
