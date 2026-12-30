//! Read 2: what was read, in one form. The `model!{}` DSL and the
//! snapshots are turned into tables, columns, keys, indexes and enums, one
//! function per file; the models are put together (`models`), and the
//! `extend!{}` blocks of one table become one.
// The `model!{}` DSL into its table.

// A snapshot, which is SeaORM code, into its table.

// The `syn` tree of that code.

// The enums, as objects of their own.

mod column_lengths;
mod enums;
mod fill;
mod merge_extend_schemas;
mod model_tables;
mod pause;
mod snapshot_tables;
mod syntax_tree;
mod treat_read;

use crate::migration::{
    builder_data::read::{collect_data::MacroCollector, validate::located},
    types::{
        ColumnType, EnumPlace, FkAction, ParsedColumn, ParsedEnum, ParsedFk, ParsedIndex,
        ParsedSchema,
    },
};
use anyhow::Result;
pub(crate) use column_lengths::adopt_extension_lengths::adopt_extension_lengths;
pub(crate) use column_lengths::adopt_lengths::adopt_lengths;
use enums::enum_values::{enum_changes, enum_values};
pub use enums::enums_of_schemas::enums_of_schemas;
use enums::find_enum::find_enum;
pub use enums::parse_enum_snapshot::parse_enum_snapshot;
pub use enums::previous_enums::{previous_enums, with_enum_values};
pub use merge_extend_schemas::merge_extend_schemas;
use model_tables::col_type::col_type;
pub(crate) use model_tables::decl_to_column::decl_to_column;
use model_tables::declared_renames::declared_renames;
use model_tables::list_tables::list_tables;
use model_tables::model_to_parsed_schema::model_to_parsed_schema;
pub use model_tables::name_change::NameChange;
pub use model_tables::parse_model_from_source::parse_model_from_source;
pub use model_tables::parsed_model::ParsedModel;
#[cfg(test)]
pub(crate) use model_tables::treated_models::RefusedTarget;
pub(crate) use model_tables::treated_models::{ModelChecks, treat_models};
use quote::ToTokens;
use runique_dsl::{
    ast::{
        EnumBackingType, EnumDef, FieldOption, FieldType, FormFieldAttr, FormFieldDecl, ModelInput,
        RelationDef,
    },
    form_field_to_field_def, snake_case,
};
pub(crate) use snapshot_tables::column_of_def::column_of_def;
pub use snapshot_tables::db_columns::db_columns;
use snapshot_tables::extract_column_type_enum_struct::extract_column_type_enum_struct;
use snapshot_tables::extract_decimal_len_arg::extract_decimal_len_arg;
use snapshot_tables::extract_default_arg::extract_default_arg;
use snapshot_tables::extract_enum_type_info::extract_enum_type_info;
use snapshot_tables::extract_length_arg::extract_length_arg;
pub(crate) use snapshot_tables::extract_seaorm_fk::extract_seaorm_fk;
pub(crate) use snapshot_tables::extract_seaorm_index::extract_seaorm_index;
use snapshot_tables::is_column_def::is_column_def;
pub use snapshot_tables::parse_seaorm_source::parse_seaorm_source;
use snapshot_tables::sea_orm_visitor::SeaOrmVisitor;
use syn::{Expr, ExprCall, ExprLit, ExprMethodCall, Lit, visit::Visit};
pub use syntax_tree::collect_chain::collect_chain;
use syntax_tree::collect_method_names::collect_method_names;
use syntax_tree::collect_str_args::collect_str_args;
pub use syntax_tree::extract_alias_new_str::extract_alias_new_str;
pub use syntax_tree::extract_alias_new_str_inner::extract_alias_new_str_inner;
pub use syntax_tree::extract_all_str_args::extract_all_str_args;
pub use syntax_tree::extract_fk_action::extract_fk_action;
pub use syntax_tree::extract_fk_action_value::extract_fk_action_value;
pub use syntax_tree::extract_references_from_expr::extract_references_from_expr;
pub use syntax_tree::extract_str_from_call::extract_str_from_call;
pub use syntax_tree::get_root_expr::get_root_expr;
pub use syntax_tree::method_names_in_expr::method_names_in_expr;
pub(in crate::migration::builder_data::read) use treat_read::TreatRead;
