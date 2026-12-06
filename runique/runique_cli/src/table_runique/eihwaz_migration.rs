//! The table of the `migration up` runs, `eihwaz_migration`: one row per
//! migration a run applied, under the run's version. Created by a framework
//! migration that `makemigrations` puts in the project's `lib.rs` with the
//! others; only the command writes it (`migration up`, `migration down`),
//! never the dev nor the admin.
use sea_orm::DbErr;
use sea_query::{Alias, ColumnDef, Index, Table, TableCreateStatement};

use super::table_name::MIGRATION;

/// Generates the `TableCreateStatement` for the `eihwaz_migration` table.
pub fn create_eihwaz_migration_table() -> TableCreateStatement {
    Table::create()
        .table(Alias::new(MIGRATION))
        .if_not_exists()
        .col(ColumnDef::new(Alias::new("version")).integer().not_null())
        .col(ColumnDef::new(Alias::new("migration")).string().not_null())
        .primary_key(
            Index::create()
                .name("pk_eihwaz_migration")
                .col(Alias::new("version"))
                .col(Alias::new("migration")),
        )
        .to_owned()
}

/// The name `EihwazMigrationMigration` is recorded under.
pub const EIHWAZ_MIGRATION_NAME: &str = "m000000_000006_runique_eihwaz_migration";

/// Creates `eihwaz_migration`, after the framework's other tables.
pub struct EihwazMigrationMigration;

impl sea_orm_migration::MigrationName for EihwazMigrationMigration {
    fn name(&self) -> &str {
        EIHWAZ_MIGRATION_NAME
    }
}

#[async_trait::async_trait]
impl sea_orm_migration::MigrationTrait for EihwazMigrationMigration {
    async fn up(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager.create_table(create_eihwaz_migration_table()).await
    }

    async fn down(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(Alias::new(MIGRATION))
                    .if_exists()
                    .to_owned(),
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use sea_query::{MysqlQueryBuilder, PostgresQueryBuilder, SqliteQueryBuilder};

    use super::*;

    #[test]
    fn the_table_holds_a_version_and_a_migration_as_its_key() {
        let table = create_eihwaz_migration_table();
        let columns: Vec<String> = table
            .get_columns()
            .iter()
            .map(|c| c.get_column_name())
            .collect();
        assert_eq!(columns, ["version", "migration"]);
        for sql in [
            table.to_string(SqliteQueryBuilder),
            table.to_string(PostgresQueryBuilder),
            table.to_string(MysqlQueryBuilder),
        ] {
            assert!(sql.contains("eihwaz_migration"), "{sql}");
            assert!(sql.contains("PRIMARY KEY"), "{sql}");
        }
    }
}
