//! `ModelSchema`: single source of truth for a model (columns, primary keys, FKs, indexes, hooks).
mod model_schema;
mod schema_diff;
pub use model_schema::{ModelSchema, OrderDir};
pub use schema_diff::SchemaDiff;

pub mod column;
pub mod foreign_key;
pub mod hooks;
pub mod index;
pub mod pk_type;
pub mod primary_key_def;

pub use column::*;
pub use foreign_key::*;
pub use hooks::*;
pub use index::*;
pub use pk_type::Pk;
pub use primary_key_def::*;
