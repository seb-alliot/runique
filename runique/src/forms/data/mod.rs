//! From a form's values to its model's: the value a column stores, the
//! entity's Rust types, the row a write points at.
pub(crate) mod column_family;
pub mod column_value;
pub mod form_data;
pub(crate) mod read_key;
pub(crate) mod save;
