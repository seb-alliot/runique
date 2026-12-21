//! Tests : Système de migration (parsing, diff, génération, paths).
//!
//! | Fichier                 | Ce qui est testé                             |
//! | ----------------------- | -------------------------------------------- |
//! | `test_parser`           | Parser DSL (model!), tous types et options   |
//! | `test_parser_builder`   | parse_model_from_source                     |
//! | `test_parser_seaorm`    | Parsing depuis source SeaORM                 |
//! | `test_diff`             | la comparaison par les variantes, db_columns |
//! | `test_eihwaz_tables_pk` | Colonnes PK/FK des tables eihwaz_* vs big-pk/pk-uuid |
//! | `test_framework_tables_copy` | Tables du framework : runique = copie de runique-cli |
//! | `test_helpers`          | ColumnType et utilitaires internes           |
//! | `test_paths`            | snapshot_dir, migration_dir, chemins         |
//! | `test_types`            | ParsedSchema et types de colonnes            |
//! | `test_hooks_def`        | HooksDef, Hook, HookType                     |
//! | `test_index_def`        | IndexDef                                     |
//! | `test_model_schema`     | ModelSchema, SchemaDiff                      |
//! | `test_makemigrations`   | scan_entities, paths                         |
//! | `test_migration_flow`   | Flux complet end-to-end (scan→gen→fichiers)  |

pub mod test_belongs_to;
pub mod test_column_def;
pub mod test_column_def_extra;
pub mod test_diff;
// Needs every engine compiled in: under a single one, `model!{}` refuses the
// types that engine can't read back, which this test exercises on purpose.
#[cfg(feature = "all-databases")]
pub mod test_applied_multi_db;
#[cfg(feature = "all-databases")]
pub mod test_array_column_postgres;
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
pub mod test_framework_tables_copy;
pub mod test_generators;
pub mod test_helpers;
pub mod test_hooks_def;
pub mod test_index_def;
#[cfg(feature = "all-databases")]
pub mod test_launch_transaction_multi_db;
pub mod test_list_fields;
#[cfg(feature = "all-databases")]
pub mod test_made_required_multi_db;
pub mod test_makemigrations;
pub mod test_migrate;
pub mod test_migration_flow;
#[cfg(feature = "all-databases")]
pub mod test_mixed_case_table_multi_db;
pub mod test_model_schema;
#[cfg(feature = "all-databases")]
pub mod test_named_enum_postgres;
pub mod test_parser;
pub mod test_parser_builder;
pub mod test_parser_extend;
pub mod test_parser_seaorm;
pub mod test_parser_seaorm_extra;
pub mod test_paths;
pub mod test_primary_key;
#[cfg(feature = "all-databases")]
pub mod test_rename_table_multi_db;
#[cfg(feature = "all-databases")]
pub mod test_required_column_multi_db;
pub mod test_rights_tables;
#[cfg(feature = "all-databases")]
pub mod test_runtime_enum_multi_db;
pub mod test_runtime_keys_multi_db;
pub mod test_sea_migrate;
pub mod test_several_columns_foreign_key;
pub mod test_several_fields_key;
pub mod test_shared_enum_rename;
pub mod test_types;
pub mod test_users_activation;

// ── What the tests of the comparison and of the generators share ─────────────

use runique_cli::migration::{
    Create, CreateAnswer, CreateColumn, CreateFound, CreateIndex, CreateKey, Delete, DeleteAnswer,
    DeleteColumn, DeleteFound, DeleteIndex, DeleteKey, Diff, RenameAnswer, RenameFound, Update,
    UpdateAnswer, UpdateFound, generate_alter_file, of_table,
    types::{ParsedColumn, ParsedFk, ParsedIndex, ParsedSchema},
};

/// What the four variants answer about one table, `previous` being its
/// snapshot and `current` its model: `rename` first, the others receiving
/// what it found.
pub(crate) fn compare(previous: &ParsedSchema, current: &ParsedSchema) -> Diff {
    // A key that goes has the name it was given under the name the snapshot
    // has.
    let named_for = previous.table_name.as_str();
    let columns = RenameFound::collect_columns(previous, current);
    let mut renamed = RenameFound::collect_indexes(previous, current, &columns);
    renamed
        .0
        .extend(RenameFound::collect_keys(previous, current, &[], &columns).0);
    renamed.0.extend(columns.0);
    let mut created = CreateFound::collect_columns(previous, current, &renamed).0;
    created.extend(CreateFound::collect_keys(previous, current, &renamed).0);
    created.extend(CreateFound::collect_indexes(previous, current, &renamed).0);
    let updated = UpdateFound::collect_columns(previous, current, &renamed);
    let mut deleted = DeleteFound::collect_columns(previous, current, &renamed).0;
    deleted.extend(DeleteFound::collect_keys(previous, current, &renamed, named_for).0);
    deleted.extend(DeleteFound::collect_indexes(previous, current, &renamed).0);
    Diff {
        rename: RenameAnswer(renamed.treat().0),
        create: created_of(created),
        update: updated_of(updated.couples),
        delete: deleted_of(deleted),
        ..Diff::default()
    }
}

/// The answer of a variant that found `couples`.
pub(crate) fn created_of(couples: Vec<Create>) -> CreateAnswer {
    CreateAnswer(CreateFound(couples).treat().0)
}

pub(crate) fn updated_of(couples: Vec<Update>) -> UpdateAnswer {
    UpdateAnswer(
        UpdateFound {
            couples,
            primary_keys: Vec::new(),
        }
        .treat()
        .couples,
    )
}

pub(crate) fn deleted_of(couples: Vec<Delete>) -> DeleteAnswer {
    DeleteAnswer(DeleteFound(couples).treat().0)
}

/// The file that changes the table `table`, from what the variants answered.
pub(crate) fn alter_file(table: &str, diff: &Diff) -> String {
    generate_alter_file(
        table,
        &diff.rename.of_table(table),
        &CreateAnswer(of_table(&diff.create.0, table)),
        &UpdateAnswer(of_table(&diff.update.0, table)),
        &DeleteAnswer(of_table(&diff.delete.0, table)),
    )
}

pub(crate) fn added_column(table: &str, column: ParsedColumn) -> Create {
    Create::Column(CreateColumn {
        table: table.to_string(),
        column,
    })
}

pub(crate) fn added_key(table: &str, key: ParsedFk) -> Create {
    Create::Key(CreateKey {
        table: table.to_string(),
        key,
    })
}

pub(crate) fn added_index(table: &str, index: ParsedIndex) -> Create {
    Create::Index(CreateIndex {
        table: table.to_string(),
        index,
    })
}

pub(crate) fn dropped_column(table: &str, column: ParsedColumn) -> Delete {
    Delete::Column(DeleteColumn {
        table: table.to_string(),
        column,
    })
}

pub(crate) fn dropped_key(table: &str, key: ParsedFk) -> Delete {
    Delete::Key(DeleteKey {
        table: table.to_string(),
        target_at_run: key.to_table.clone(),
        key,
        named_for: table.to_string(),
    })
}

pub(crate) fn dropped_index(table: &str, index: ParsedIndex) -> Delete {
    Delete::Index(DeleteIndex {
        table: table.to_string(),
        index,
    })
}

/// The column `from` of the table `table` redefined as `to`, as the
/// variant `update` finds it: a column of its own kind when it enters an
/// enum or leaves it.
pub(crate) fn updated_column(table: &str, from: ParsedColumn, to: ParsedColumn) -> Update {
    let with = |column: ParsedColumn| ParsedSchema {
        table_name: table.to_string(),
        columns: vec![column],
        ..ParsedSchema::default()
    };
    UpdateFound::collect_columns(&with(from), &with(to), &RenameFound::default())
        .couples
        .remove(0)
}
