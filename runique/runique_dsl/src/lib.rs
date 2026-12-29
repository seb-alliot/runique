//! Reads the Runique DSL (`model!{}` and `extend!{}`) into an AST, without
//! generating any code. The `derive_form` macros and the `makemigrations` CLI
//! both read the DSL through this crate, so they can't disagree on it.
pub mod array_literal;
pub mod ast;
pub mod column_type;
pub mod extend;
pub mod field_type_rules;
pub mod message;
mod parser;
pub mod transform_name;
mod utils;

pub use column_type::ColumnType;
pub use parser::{
    form_field::form_field_to_field_def,
    keys::project_pk::{pk_alias, with_project_pk},
};
pub use transform_name::{camel_case, pascal_case, snake_case};
