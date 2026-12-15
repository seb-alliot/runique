//! The framework's tables are the same in `runique` and in the copy of
//! `runique-cli` (`table_runique`): names, columns, keys, indexes, on the three
//! engines. The copy's key type follows `runique_dsl`, which this build gives
//! `runique`'s key features: run under `big-pk` and `pk-uuid` too, a key type
//! that differs makes this test fail.

use sea_orm::{EntityName, IdenStatic, Iterable};
use sea_query::{
    IndexCreateStatement, MysqlQueryBuilder, PostgresQueryBuilder, SqliteQueryBuilder,
    TableCreateStatement,
};

fn table_sql(table: &TableCreateStatement) -> [String; 3] {
    [
        table.to_string(SqliteQueryBuilder),
        table.to_string(PostgresQueryBuilder),
        table.to_string(MysqlQueryBuilder),
    ]
}

fn index_sql(index: &IndexCreateStatement) -> [String; 3] {
    [
        index.to_string(SqliteQueryBuilder),
        index.to_string(PostgresQueryBuilder),
        index.to_string(MysqlQueryBuilder),
    ]
}

#[test]
fn the_tables_of_the_command_are_those_of_runique() {
    let tables = [
        (
            runique_cli::table_runique::migrations_table::create_eihwaz_users_table(),
            runique::auth::migrations_table::create_eihwaz_users_table(),
        ),
        (
            runique_cli::table_runique::migrations_table::create_eihwaz_groupes_table(),
            runique::auth::migrations_table::create_eihwaz_groupes_table(),
        ),
        (
            runique_cli::table_runique::migrations_table::create_eihwaz_groupes_droits_table(),
            runique::auth::migrations_table::create_eihwaz_groupes_droits_table(),
        ),
        (
            runique_cli::table_runique::migrations_table::create_eihwaz_users_groupes_table(),
            runique::auth::migrations_table::create_eihwaz_users_groupes_table(),
        ),
        (
            runique_cli::table_runique::migrations_table::create_eihwaz_sessions_table(),
            runique::auth::migrations_table::create_eihwaz_sessions_table(),
        ),
        (
            runique_cli::table_runique::migrations_table::create_eihwaz_history_table(),
            runique::auth::migrations_table::create_eihwaz_history_table(),
        ),
        (
            runique_cli::table_runique::migrations_table::create_eihwaz_reset_tokens_table(),
            runique::auth::migrations_table::create_eihwaz_reset_tokens_table(),
        ),
    ];
    for (copied, original) in &tables {
        assert_eq!(table_sql(copied), table_sql(original));
    }
}

#[test]
fn the_indexes_of_the_command_are_those_of_runique() {
    let indexes = [
        (
            runique_cli::table_runique::migrations_table::create_droits_unique_par_groupe(),
            runique::auth::migrations_table::create_droits_unique_par_groupe(),
        ),
        (
            runique_cli::table_runique::migrations_table::create_droits_unique_par_compte(),
            runique::auth::migrations_table::create_droits_unique_par_compte(),
        ),
        (
            runique_cli::table_runique::migrations_table::create_history_index_object(),
            runique::auth::migrations_table::create_history_index_object(),
        ),
        (
            runique_cli::table_runique::migrations_table::create_history_index_user(),
            runique::auth::migrations_table::create_history_index_user(),
        ),
        (
            runique_cli::table_runique::migrations_table::create_reset_tokens_index_expires(),
            runique::auth::migrations_table::create_reset_tokens_index_expires(),
        ),
    ];
    for (copied, original) in &indexes {
        assert_eq!(index_sql(copied), index_sql(original));
    }

    // The indexes of the uncovered foreign keys: the same, in the same order.
    let copied = runique_cli::table_runique::migrations_table::create_framework_fk_indexes();
    let original = runique::auth::migrations_table::create_framework_fk_indexes();
    assert_eq!(
        copied.iter().map(index_sql).collect::<Vec<_>>(),
        original.iter().map(index_sql).collect::<Vec<_>>()
    );
}

// Each entity of `runique` reads the table the command names.
#[test]
fn the_table_names_of_the_command_are_those_of_the_entities() {
    let names = [
        (
            runique_cli::table_runique::table_name::USERS,
            runique::auth::user::Entity.table_name(),
        ),
        (
            runique_cli::table_runique::table_name::GROUPES,
            runique::auth::permissions::group::Entity.table_name(),
        ),
        (
            runique_cli::table_runique::table_name::GROUPES_DROITS,
            runique::auth::permissions::group_rights::Entity.table_name(),
        ),
        (
            runique_cli::table_runique::table_name::USERS_GROUPES,
            runique::auth::permissions::user_groups::Entity.table_name(),
        ),
        (
            runique_cli::table_runique::table_name::SESSIONS,
            runique::middleware::session::session_db::Entity.table_name(),
        ),
        (
            runique_cli::table_runique::table_name::HISTORY,
            runique::auth::history::Entity.table_name(),
        ),
    ];
    for (copied, original) in names {
        assert_eq!(copied, original);
    }
}

// Same accounts model, same columns in the same order: a column added to
// `runique` and forgotten in the command makes this test fail.
#[test]
fn the_accounts_model_of_the_command_is_the_one_of_runique() {
    assert_eq!(
        runique_cli::table_runique::user::Entity.table_name(),
        runique::auth::user::Entity.table_name()
    );
    let copied: Vec<&str> = runique_cli::table_runique::user::Column::iter()
        .map(|c| c.as_str())
        .collect();
    let original: Vec<&str> = runique::auth::user::Column::iter()
        .map(|c| c.as_str())
        .collect();
    assert_eq!(copied, original);
}

// The command's names are those of `runique`, plus its own migration, which
// creates `eihwaz_migration`.
#[test]
fn the_migration_names_and_the_keys_of_the_command_are_those_of_runique() {
    let copied: Vec<&str> = runique_cli::table_runique::migrations_table::FRAMEWORK_MIGRATION_NAMES
        .into_iter()
        .filter(|name| *name != runique_cli::table_runique::eihwaz_migration::EIHWAZ_MIGRATION_NAME)
        .collect();
    assert_eq!(
        copied,
        runique::auth::migrations_table::FRAMEWORK_MIGRATION_NAMES
    );
    assert_eq!(
        runique_cli::table_runique::resource_key::FRAMEWORK_KEYS,
        runique::auth::constants::resource_key::FRAMEWORK_KEYS
    );
}
