//! A `model!{}` turned into its table, and the tables of its lists.
pub(super) mod col_type;
pub(super) mod decl_to_column;
pub(super) mod declared_renames;
pub(super) mod list_tables;
pub(super) mod model_to_parsed_schema;
pub(super) mod name_change;
pub(super) mod parse_model_from_source;
pub(super) mod parsed_model;
pub(super) mod treated_models;
