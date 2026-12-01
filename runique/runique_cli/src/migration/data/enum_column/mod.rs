//! A column that enters an enum or leaves it, and the type such a column
//! has in the database.
pub(crate) mod update;

mod enum_column_type;

pub(crate) use enum_column_type::enum_column_type;
