//! The indexes the framework's tables lacked, added after them: one per
//! foreign key column no index covers, and `eihwaz_reset_tokens(expires_at)`.
use sea_orm::DbErr;
use sea_query::{Alias, Index, IndexCreateStatement, TableCreateStatement};

use super::{
    eihwaz_groupes::create_eihwaz_groupes_table,
    eihwaz_groupes_droits::{
        create_droits_unique_par_compte, create_droits_unique_par_groupe,
        create_eihwaz_groupes_droits_table,
    },
    eihwaz_history::{
        create_eihwaz_history_table, create_history_index_object, create_history_index_user,
    },
    eihwaz_reset_tokens::create_eihwaz_reset_tokens_table,
    eihwaz_sessions::create_eihwaz_sessions_table,
    eihwaz_users::create_eihwaz_users_table,
    eihwaz_users_groupes::create_eihwaz_users_groupes_table,
    table_name::{GROUPES, GROUPES_DROITS, HISTORY, RESET_TOKENS, SESSIONS, USERS, USERS_GROUPES},
};

/// The foreign key columns of `table` that no index starts with yet, each
/// to get its own. A column is covered when it is unique or the primary key
/// on its own, or when an index of the table starts with it: declared in
/// `statement` (a composite primary key) or created apart, given in `indexes`.
pub fn uncovered_fk_columns(
    statement: &TableCreateStatement,
    indexes: &[IndexCreateStatement],
) -> Vec<String> {
    let covered: Vec<String> = statement
        .get_columns()
        .iter()
        .filter(|col| col.get_column_spec().unique || col.get_column_spec().primary_key)
        .map(|col| col.get_column_name())
        .chain(
            statement
                .get_indexes()
                .iter()
                .chain(indexes)
                .filter_map(|index| index.get_index_spec().get_column_names().into_iter().next()),
        )
        .collect();
    statement
        .get_foreign_key_create_stmts()
        .iter()
        .flat_map(|fk| fk.get_foreign_key().get_columns())
        .filter(|col| !covered.contains(col))
        .collect()
}

/// The name of the index of `column` in `table`: `idx_{table}_{column}`, the
/// one `makemigrations` gives a foreign key of a project's table.
fn fk_index_name(table: &str, column: &str) -> String {
    format!("idx_{table}_{column}")
}

/// The framework's tables and the indexes created apart from them, which
/// cover their columns too.
fn framework_tables() -> Vec<(
    &'static str,
    TableCreateStatement,
    Vec<IndexCreateStatement>,
)> {
    vec![
        (USERS, create_eihwaz_users_table(), Vec::new()),
        (GROUPES, create_eihwaz_groupes_table(), Vec::new()),
        (
            GROUPES_DROITS,
            create_eihwaz_groupes_droits_table(),
            vec![
                create_droits_unique_par_groupe(),
                create_droits_unique_par_compte(),
            ],
        ),
        (
            USERS_GROUPES,
            create_eihwaz_users_groupes_table(),
            Vec::new(),
        ),
        (SESSIONS, create_eihwaz_sessions_table(), Vec::new()),
        (
            HISTORY,
            create_eihwaz_history_table(),
            vec![create_history_index_object(), create_history_index_user()],
        ),
        (RESET_TOKENS, create_eihwaz_reset_tokens_table(), Vec::new()),
    ]
}

/// Each foreign key column of the framework's tables that no index covers, as
/// `(table, column)`.
fn framework_fk_columns() -> Vec<(&'static str, String)> {
    framework_tables()
        .iter()
        .flat_map(|(table, statement, indexes)| {
            uncovered_fk_columns(statement, indexes)
                .into_iter()
                .map(move |column| (*table, column))
        })
        .collect()
}

/// The index of each foreign key column of the framework's tables that no
/// index covers, named `idx_{table}_{column}`.
pub fn create_framework_fk_indexes() -> Vec<IndexCreateStatement> {
    framework_fk_columns()
        .into_iter()
        .map(|(table, column)| {
            Index::create()
                .name(fk_index_name(table, &column))
                .table(Alias::new(table))
                .col(Alias::new(column))
                .to_owned()
        })
        .collect()
}

/// The expired reset tokens, which the purge deletes:
/// `eihwaz_reset_tokens(expires_at)`. No foreign key: written by hand.
pub fn create_reset_tokens_index_expires() -> IndexCreateStatement {
    Index::create()
        .name(fk_index_name(RESET_TOKENS, "expires_at"))
        .table(Alias::new(RESET_TOKENS))
        .col(Alias::new("expires_at"))
        .to_owned()
}

/// "Turnkey" migration adding the indexes the framework's tables lacked: one
/// per foreign key column no index covers ([`create_framework_fk_indexes`]),
/// and the reset tokens' `expires_at`. Their tables come from migrations
/// already applied everywhere, so the indexes come in a migration of their
/// own. Number 6 is the command's own (`eihwaz_migration`), hence 7. The name
/// below is recorded in every database that applies it: never change it.
///
/// No foreign key index on MySQL: InnoDB already indexes each foreign key,
/// and drops its own index once another one covers the column, after which
/// that one can't be dropped (error 1553), and `down` would fail.
pub struct EihwazIndexesMigration;

impl sea_orm_migration::MigrationName for EihwazIndexesMigration {
    fn name(&self) -> &str {
        "m000000_000007_runique_eihwaz_indexes"
    }
}

#[async_trait::async_trait]
impl sea_orm_migration::MigrationTrait for EihwazIndexesMigration {
    async fn up(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        if manager.get_database_backend() != sea_orm::DbBackend::MySql {
            for index in create_framework_fk_indexes() {
                manager.create_index(index).await?;
            }
        }
        manager
            .create_index(create_reset_tokens_index_expires())
            .await
    }

    async fn down(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_index(
                Index::drop()
                    .name(fk_index_name(RESET_TOKENS, "expires_at"))
                    .table(Alias::new(RESET_TOKENS))
                    .to_owned(),
            )
            .await?;
        if manager.get_database_backend() != sea_orm::DbBackend::MySql {
            for (table, column) in framework_fk_columns().into_iter().rev() {
                manager
                    .drop_index(
                        Index::drop()
                            .name(fk_index_name(table, &column))
                            .table(Alias::new(table))
                            .to_owned(),
                    )
                    .await?;
            }
        }
        Ok(())
    }
}
