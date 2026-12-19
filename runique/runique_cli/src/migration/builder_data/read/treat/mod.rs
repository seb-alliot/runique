//! Read 2: what was read, in one form. The `model!{}` DSL and the
//! snapshots are turned into tables, columns, keys, indexes and enums, one
//! function per file; the models are put together (`models`), and the
//! `extend!{}` blocks of one table become one.

// The `model!{}` DSL into its table.
mod col_type;
mod decl_to_column;
mod declared_renames;
mod enum_values;
mod find_enum;
mod list_tables;
mod model_to_parsed_schema;
mod name_change;
mod parse_model_from_source;
mod parsed_model;

// A snapshot, which is SeaORM code, into its table.
mod column_of_def;
mod extract_column_type_enum_struct;
mod extract_decimal_len_arg;
mod extract_default_arg;
mod extract_enum_type_info;
mod extract_length_arg;
mod extract_seaorm_fk;
mod extract_seaorm_index;
mod is_column_def;
mod parse_seaorm_source;
mod sea_orm_visitor;

// The `syn` tree of that code.
mod collect_chain;
mod collect_method_names;
mod collect_str_args;
mod extract_alias_new_str;
mod extract_alias_new_str_inner;
mod extract_all_str_args;
mod extract_fk_action;
mod extract_fk_action_value;
mod extract_references_from_expr;
mod extract_str_from_call;
mod get_root_expr;
mod method_names_in_expr;

// The enums, as objects of their own.
mod enums_of_schemas;
mod parse_enum_snapshot;
mod previous_enums;

mod adopt_extension_lengths;
mod adopt_lengths;
mod db_columns;
mod fill;
mod merge_extend_schemas;
mod models;
mod pause;
mod without_lengths;

pub(crate) use adopt_extension_lengths::adopt_extension_lengths;
pub(crate) use adopt_lengths::adopt_lengths;
use anyhow::Result;
use col_type::col_type;
pub use collect_chain::collect_chain;
use collect_method_names::collect_method_names;
use collect_str_args::collect_str_args;
pub(crate) use column_of_def::column_of_def;
pub use db_columns::db_columns;
pub(crate) use decl_to_column::decl_to_column;
use declared_renames::declared_renames;
use enum_values::{enum_changes, enum_values};
pub use enums_of_schemas::enums_of_schemas;
pub use extract_alias_new_str::extract_alias_new_str;
pub use extract_alias_new_str_inner::extract_alias_new_str_inner;
pub use extract_all_str_args::extract_all_str_args;
use extract_column_type_enum_struct::extract_column_type_enum_struct;
use extract_decimal_len_arg::extract_decimal_len_arg;
use extract_default_arg::extract_default_arg;
use extract_enum_type_info::extract_enum_type_info;
pub use extract_fk_action::extract_fk_action;
pub use extract_fk_action_value::extract_fk_action_value;
use extract_length_arg::extract_length_arg;
pub use extract_references_from_expr::extract_references_from_expr;
use extract_seaorm_fk::extract_seaorm_fk;
use extract_seaorm_index::extract_seaorm_index;
pub use extract_str_from_call::extract_str_from_call;
use find_enum::find_enum;
pub use get_root_expr::get_root_expr;
use is_column_def::is_column_def;
use list_tables::list_tables;
pub use merge_extend_schemas::merge_extend_schemas;
pub use method_names_in_expr::method_names_in_expr;
use model_to_parsed_schema::model_to_parsed_schema;
#[cfg(test)]
pub(crate) use models::UnknownTarget;
pub(crate) use models::{ModelChecks, treat_models};
pub use name_change::NameChange;
pub use parse_enum_snapshot::parse_enum_snapshot;
pub use parse_model_from_source::parse_model_from_source;
pub use parse_seaorm_source::parse_seaorm_source;
pub use parsed_model::ParsedModel;
pub use previous_enums::{previous_enums, with_enum_values};
use quote::ToTokens;
use runique_dsl::{
    ast::{
        EnumBackingType, EnumDef, FieldOption, FieldType, FormFieldAttr, FormFieldDecl, ModelInput,
        RelationDef,
    },
    form_field_to_field_def, snake_case,
};
use sea_orm_visitor::SeaOrmVisitor;
use syn::{Expr, ExprCall, ExprLit, ExprMethodCall, Lit, visit::Visit};
use without_lengths::without_lengths;

use super::{ReadState, collect_data::CollectSnapshots};
use crate::migration::{
    builder_data::read::{collect_data::MacroCollector, validate::located},
    types::{
        ColumnType, EnumPlace, FkAction, ParsedColumn, ParsedEnum, ParsedFk, ParsedIndex,
        ParsedSchema,
    },
};

pub(in crate::migration::builder_data::read) struct TreatRead {
    pub(in crate::migration::builder_data::read) state: ReadState,
    /// What the validation looks at in the models.
    pub(in crate::migration::builder_data::read) checks: ModelChecks,
    /// Why what could not be read wasn't, for the validation to refuse.
    pub(in crate::migration::builder_data::read) unreadable: Vec<anyhow::Error>,
}

impl CollectSnapshots {
    /// Puts what was read together.
    pub(in crate::migration::builder_data::read) fn treat(self) -> TreatRead {
        let treated = treat_models(
            self.declared.files,
            &self.declared.extensions,
            &self.declared.folder,
        );
        let extensions = merge_extend_schemas(self.declared.extensions);
        let snapshots_without_lengths = without_lengths(&self.snapshots);
        let extension_snapshots = adopt_extension_lengths(self.extension_snapshots, &extensions);
        TreatRead {
            state: ReadState {
                models: treated.schemas,
                extensions,
                paused: treated.paused,
                renames: treated.renames,
                migrations: self.migrations,
                tables_to_come: self.tables_to_come,
                migrations_folder: self.folder,
                entities_folder: self.declared.folder,
                snapshots: self.snapshots.into_iter().map(|read| read.schema).collect(),
                snapshots_without_lengths,
                extension_snapshots,
                enums: self.enums,
            },
            checks: treated.checks,
            unreadable: self.unreadable,
        }
    }
}
