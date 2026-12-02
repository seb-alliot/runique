//! Tests — Système de migration (parsing, diff, génération, paths).
//!
//! | Fichier                 | Ce qui est testé                             |
//! | ----------------------- | -------------------------------------------- |
//! | `test_parser`           | Parser DSL (model!) — tous types et options  |
//! | `test_parser_builder`   | parse_schema_from_source                     |
//! | `test_parser_seaorm`    | Parsing depuis source SeaORM                 |
//! | `test_diff`             | diff_schemas, db_columns, Changes            |
//! | `test_eihwaz_tables_pk` | Colonnes PK/FK des tables eihwaz_* vs big-pk/pk-uuid |
//! | `test_helpers`          | ColumnType et utilitaires internes           |
//! | `test_paths`            | snapshot_dir, migration_dir, chemins         |
//! | `test_types`            | ParsedSchema et types de colonnes            |
//! | `test_hooks_def`        | HooksDef, Hook, HookType                     |
//! | `test_index_def`        | IndexDef                                     |
//! | `test_model_schema`     | ModelSchema, SchemaDiff                      |
//! | `test_makemigrations`   | scan_entities, update_migration_lib, paths   |
//! | `test_migration_flow`   | Flux complet end-to-end (scan→gen→fichiers)  |

pub mod test_belongs_to;
pub mod test_column_def;
pub mod test_column_def_extra;
pub mod test_diff;
// Needs every engine compiled in: under a single one, `model!{}` refuses the
// types that engine can't read back, which this test exercises on purpose.
#[cfg(feature = "all-databases")]
pub mod test_applied_multi_db;
pub mod test_ast_helpers;
#[cfg(feature = "all-databases")]
pub mod test_column_type_alignment;
#[cfg(feature = "all-databases")]
pub mod test_decimal_scale_multi_db;
#[cfg(feature = "all-databases")]
pub mod test_drop_table_multi_db;
#[cfg(feature = "all-databases")]
pub mod test_dsl_types_roundtrip;
pub mod test_eihwaz_tables_pk;
#[cfg(feature = "all-databases")]
pub mod test_enum_column_multi_db;
pub mod test_enum_migrations_multi_db;
pub mod test_foreign_key;
pub mod test_framework_migrations;
pub mod test_generators;
pub mod test_helpers;
pub mod test_hooks_def;
pub mod test_index_def;
#[cfg(feature = "all-databases")]
pub mod test_launch_transaction_multi_db;
pub mod test_list_fields;
pub mod test_makemigrations;
pub mod test_migrate;
pub mod test_migration_flow;
#[cfg(feature = "all-databases")]
pub mod test_mixed_case_table_multi_db;
pub mod test_model_schema;
pub mod test_parser;
pub mod test_parser_builder;
pub mod test_parser_extend;
pub mod test_parser_seaorm;
pub mod test_parser_seaorm_extra;
pub mod test_paths;
pub mod test_primary_key;
#[cfg(feature = "all-databases")]
pub mod test_rename_table_multi_db;
pub mod test_rights_tables;
#[cfg(feature = "all-databases")]
pub mod test_runtime_enum_multi_db;
pub mod test_runtime_keys_multi_db;
pub mod test_sea_migrate;
pub mod test_shared_enum_rename;
pub mod test_types;
pub mod test_users_activation;
