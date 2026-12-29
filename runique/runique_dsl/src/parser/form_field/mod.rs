//! `{ name: type [attrs], ... }` field declaration: parsing, cross-attribute
//! validation, and conversion to the SQL-level `FieldDef`.
mod array_type;
pub(crate) mod attr_name;
pub(crate) mod field_decl;
mod list_and_nullable;
pub(crate) mod max_size;
pub(crate) mod suggest_type;
pub(crate) mod to_field_def;
pub(crate) mod validate_attrs;

pub use to_field_def::form_field_to_field_def;
