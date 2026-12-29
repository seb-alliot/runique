//! AST Parser for the `model!{}` DSL: extracts a [`crate::ast::ModelInput`]
//! from the macro's token stream. Split by concern: one file per `impl Parse`
//! (`model/`, `enums/`, `keys/`, `relation`, `meta_block`), and the
//! `form_field/` submodule for the field-declaration grammar (parsing,
//! attribute validation, and conversion to the SQL-level `FieldDef`).
pub(crate) mod enums;
pub(crate) mod form_field;
pub(crate) mod keys;
mod meta_block;
mod model;
mod relation;
mod sql_identifier;
mod table_index;
