//! The launch of `migration up` and `migration down`: every migration asked
//! for applied or rolled back, or none.
use sea_orm::DbErr;
use sea_orm_migration::{
    IntoSchemaManagerConnection, MigrationTrait, MigratorTrait, MigratorTraitSelf,
};
use sea_query::DynIden;

use crate::migration::utils::{Direction, run_migrator};

/// A project's migrator with Runique's own `up` and `down`; everything else
/// stays SeaORM's. The `main.rs` of the `migration` crate hands it to `run_cli`.
pub struct RuniqueMigrator<M>(pub M);

#[sea_orm_migration::async_trait::async_trait]
impl<M: MigratorTrait + Send + Sync> MigratorTraitSelf for RuniqueMigrator<M> {
    fn migrations(&self) -> Vec<Box<dyn MigrationTrait>> {
        M::migrations()
    }

    fn migration_table_name(&self) -> DynIden {
        M::migration_table_name()
    }

    async fn up<'c, C>(&self, db: C, steps: Option<u32>) -> Result<(), DbErr>
    where
        C: IntoSchemaManagerConnection<'c>,
    {
        run_migrator::<M, _>(db, Direction::Up, steps).await
    }

    async fn down<'c, C>(&self, db: C, steps: Option<u32>) -> Result<(), DbErr>
    where
        C: IntoSchemaManagerConnection<'c>,
    {
        run_migrator::<M, _>(db, Direction::Down, steps).await
    }
}

#[cfg(all(test, feature = "sqlite"))]
mod tests {
    use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
    use sea_orm_migration::{MigrationName, SchemaManager};
    use sea_query::{Alias, ColumnDef, IntoIden, Order, Query, Table};

    use super::*;
    use crate::table_runique::{
        eihwaz_migration::{EIHWAZ_MIGRATION_NAME, EihwazMigrationMigration},
        table_name::MIGRATION,
    };

    const RECORDS: &str = "rq_own_records";

    struct Create {
        table: &'static str,
        fails: bool,
    }

    impl MigrationName for Create {
        fn name(&self) -> &str {
            self.table
        }
    }

    #[sea_orm_migration::async_trait::async_trait]
    impl MigrationTrait for Create {
        async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
            manager
                .create_table(
                    Table::create()
                        .table(Alias::new(self.table))
                        .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                        .to_owned(),
                )
                .await?;
            if self.fails {
                return Err(DbErr::Custom("second migration fails".to_owned()));
            }
            Ok(())
        }

        async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
            manager
                .drop_table(Table::drop().table(Alias::new(self.table)).to_owned())
                .await
        }
    }

    /// Two migrations, recorded in a table of the project's own.
    struct Passing;

    impl MigratorTrait for Passing {
        fn migrations() -> Vec<Box<dyn MigrationTrait>> {
            vec![
                Box::new(Create {
                    table: "first",
                    fails: false,
                }),
                Box::new(Create {
                    table: "second",
                    fails: false,
                }),
            ]
        }

        fn migration_table_name() -> DynIden {
            Alias::new(RECORDS).into_iden()
        }
    }

    /// The same, the second failing once its table is created.
    struct Failing;

    impl MigratorTrait for Failing {
        fn migrations() -> Vec<Box<dyn MigrationTrait>> {
            vec![
                Box::new(Create {
                    table: "first",
                    fails: false,
                }),
                Box::new(Create {
                    table: "second",
                    fails: true,
                }),
            ]
        }

        fn migration_table_name() -> DynIden {
            Alias::new(RECORDS).into_iden()
        }
    }

    async fn sqlite() -> DatabaseConnection {
        Database::connect("sqlite::memory:").await.unwrap()
    }

    /// The tables that exist, SeaORM's default records table included, and
    /// what `RECORDS` holds.
    async fn left(db: &DatabaseConnection) -> (Vec<&'static str>, Vec<String>) {
        let manager = SchemaManager::new(db);
        let mut tables = Vec::new();
        for table in ["first", "second", "seaql_migrations"] {
            if manager.has_table(table).await.unwrap() {
                tables.push(table);
            }
        }
        let mut recorded = Vec::new();
        if manager.has_table(RECORDS).await.unwrap() {
            let select = Query::select()
                .column(Alias::new("version"))
                .from(Alias::new(RECORDS))
                .order_by(Alias::new("version"), Order::Asc)
                .to_owned();
            for row in db.query_all(&select).await.unwrap() {
                recorded.push(row.try_get::<String>("", "version").unwrap());
            }
        }
        (tables, recorded)
    }

    // Every migration of the project is applied, and recorded where the
    // project records them, not in SeaORM's default table.
    #[tokio::test]
    async fn a_launch_that_passes_applies_and_records_every_migration() {
        let db = sqlite().await;

        RuniqueMigrator(Passing).up(&db, None).await.unwrap();

        assert_eq!(
            left(&db).await,
            (
                vec!["first", "second"],
                vec!["first".to_owned(), "second".to_owned()]
            )
        );
    }

    // The second migration fails after creating its table: neither table
    // stays, nor the record of the first, nor the records table itself.
    #[tokio::test]
    async fn a_launch_that_fails_leaves_nothing() {
        let db = sqlite().await;

        let failure = RuniqueMigrator(Failing).up(&db, None).await;

        assert_eq!(
            failure.unwrap_err().to_string(),
            DbErr::Custom("second migration fails".to_owned()).to_string()
        );
        assert_eq!(left(&db).await, (Vec::new(), Vec::new()));
    }

    // What stays SeaORM's (`status`) reads the project's migrations
    // through the wrapper: both are listed, and the one applied is told apart.
    #[tokio::test]
    async fn the_project_s_migrations_are_listed_with_their_state() {
        let db = sqlite().await;
        let migrator = RuniqueMigrator(Passing);
        migrator.up(&db, Some(1)).await.unwrap();

        let names = |list: Vec<sea_orm_migration::Migration>| -> Vec<String> {
            list.iter().map(|m| m.name().to_owned()).collect()
        };
        assert_eq!(
            names(migrator.get_applied_migrations(&db).await.unwrap()),
            ["first"]
        );
        assert_eq!(
            names(migrator.get_pending_migrations(&db).await.unwrap()),
            ["second"]
        );
    }

    // The number of migrations asked for is the one applied.
    #[tokio::test]
    async fn only_the_steps_asked_for_are_applied() {
        let db = sqlite().await;

        RuniqueMigrator(Passing).up(&db, Some(1)).await.unwrap();

        assert_eq!(left(&db).await, (vec!["first"], vec!["first".to_owned()]));
    }

    /// The two migrations after the framework's own that creates
    /// `eihwaz_migration`, as `makemigrations` writes them in `lib.rs`.
    fn recorded(second_fails: bool) -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(EihwazMigrationMigration),
            Box::new(Create {
                table: "first",
                fails: false,
            }),
            Box::new(Create {
                table: "second",
                fails: second_fails,
            }),
        ]
    }

    struct Recorded;

    impl MigratorTrait for Recorded {
        fn migrations() -> Vec<Box<dyn MigrationTrait>> {
            recorded(false)
        }

        fn migration_table_name() -> DynIden {
            Alias::new(RECORDS).into_iden()
        }
    }

    struct RecordedFailing;

    impl MigratorTrait for RecordedFailing {
        fn migrations() -> Vec<Box<dyn MigrationTrait>> {
            recorded(true)
        }

        fn migration_table_name() -> DynIden {
            Alias::new(RECORDS).into_iden()
        }
    }

    /// What `eihwaz_migration` holds: each migration with its version.
    async fn written(db: &DatabaseConnection) -> Vec<(i32, String)> {
        let select = Query::select()
            .columns([Alias::new("version"), Alias::new("migration")])
            .from(Alias::new(MIGRATION))
            .order_by(Alias::new("version"), Order::Asc)
            .order_by(Alias::new("migration"), Order::Asc)
            .to_owned();
        db.query_all(&select)
            .await
            .unwrap()
            .iter()
            .map(|row| {
                (
                    row.try_get::<i32>("", "version").unwrap(),
                    row.try_get::<String>("", "migration").unwrap(),
                )
            })
            .collect()
    }

    fn row(version: i32, migration: &str) -> (i32, String) {
        (version, migration.to_owned())
    }

    // Each `up` writes the migrations it applied under the next version, the
    // one creating the table included; an `up` with nothing left to apply
    // writes nothing.
    #[tokio::test]
    async fn each_up_writes_what_it_applied_under_the_next_version() {
        let db = sqlite().await;
        let migrator = RuniqueMigrator(Recorded);

        migrator.up(&db, Some(2)).await.unwrap();
        assert_eq!(
            written(&db).await,
            [row(1, "first"), row(1, EIHWAZ_MIGRATION_NAME)]
        );

        migrator.up(&db, None).await.unwrap();
        migrator.up(&db, None).await.unwrap();
        assert_eq!(
            written(&db).await,
            [
                row(1, "first"),
                row(1, EIHWAZ_MIGRATION_NAME),
                row(2, "second")
            ]
        );
    }

    struct RecordedThree;

    impl MigratorTrait for RecordedThree {
        fn migrations() -> Vec<Box<dyn MigrationTrait>> {
            let mut migrations = recorded(false);
            migrations.push(Box::new(Create {
                table: "third",
                fails: false,
            }));
            migrations
        }

        fn migration_table_name() -> DynIden {
            Alias::new(RECORDS).into_iden()
        }
    }

    // The version taken is the highest one written plus one: with the
    // versions 1 and 2 already there, the next is the 3, whichever way the
    // rows are read.
    #[tokio::test]
    async fn the_next_version_follows_the_highest_of_several() {
        let db = sqlite().await;
        let migrator = RuniqueMigrator(RecordedThree);

        migrator.up(&db, Some(1)).await.unwrap();
        migrator.up(&db, Some(1)).await.unwrap();
        migrator.up(&db, None).await.unwrap();

        assert_eq!(
            written(&db).await,
            [
                row(1, EIHWAZ_MIGRATION_NAME),
                row(2, "first"),
                row(3, "second"),
                row(3, "third"),
            ]
        );
    }

    // A `down` that rolls nothing back takes nothing out, and the next `up`
    // goes on from the same version.
    #[tokio::test]
    async fn a_down_of_no_step_takes_nothing_out() {
        let db = sqlite().await;
        let migrator = RuniqueMigrator(Recorded);
        migrator.up(&db, Some(2)).await.unwrap();
        let before = written(&db).await;

        migrator.down(&db, Some(0)).await.unwrap();

        assert_eq!(written(&db).await, before);
        migrator.up(&db, None).await.unwrap();
        assert_eq!(written(&db).await.last(), Some(&row(2, "second")));
    }

    // Rolled back, a migration leaves no row behind: applied again, it is
    // written once, under the version after the highest left.
    #[tokio::test]
    async fn a_migration_applied_again_gets_a_new_version() {
        let db = sqlite().await;
        let migrator = RuniqueMigrator(RecordedThree);
        migrator.up(&db, Some(2)).await.unwrap();
        migrator.up(&db, None).await.unwrap();
        migrator.down(&db, Some(2)).await.unwrap();
        assert_eq!(
            written(&db).await,
            [row(1, "first"), row(1, EIHWAZ_MIGRATION_NAME)]
        );

        migrator.up(&db, Some(1)).await.unwrap();

        assert_eq!(
            written(&db).await,
            [
                row(1, "first"),
                row(1, EIHWAZ_MIGRATION_NAME),
                row(2, "second")
            ]
        );
    }

    // A `down` takes out the migrations it rolled back, the others stay.
    #[tokio::test]
    async fn a_down_takes_out_what_it_rolled_back() {
        let db = sqlite().await;
        let migrator = RuniqueMigrator(Recorded);
        migrator.up(&db, Some(2)).await.unwrap();
        migrator.up(&db, None).await.unwrap();

        migrator.down(&db, Some(1)).await.unwrap();

        assert_eq!(
            written(&db).await,
            [row(1, "first"), row(1, EIHWAZ_MIGRATION_NAME)]
        );
    }

    // A project whose `lib.rs` gets the migration of the table: what it had
    // applied before is the version 0, the run that creates the table the 1.
    #[tokio::test]
    async fn the_migrations_applied_before_the_table_are_the_version_0() {
        let db = sqlite().await;
        RuniqueMigrator(Passing).up(&db, None).await.unwrap();

        RuniqueMigrator(Recorded).up(&db, None).await.unwrap();

        assert_eq!(
            written(&db).await,
            [
                row(0, "first"),
                row(0, "second"),
                row(1, EIHWAZ_MIGRATION_NAME)
            ]
        );
    }

    // Without the migration of the table in `lib.rs`, a run writes nothing
    // and doesn't fail.
    #[tokio::test]
    async fn a_lib_without_the_table_writes_nothing() {
        let db = sqlite().await;

        RuniqueMigrator(Passing).up(&db, None).await.unwrap();

        assert!(!SchemaManager::new(&db).has_table(MIGRATION).await.unwrap());
    }

    // Rolling everything back takes the table away, and the run doesn't fail
    // for it.
    #[tokio::test]
    async fn rolling_everything_back_takes_the_table_away() {
        let db = sqlite().await;
        let migrator = RuniqueMigrator(Recorded);
        migrator.up(&db, None).await.unwrap();

        migrator.down(&db, None).await.unwrap();

        assert!(!SchemaManager::new(&db).has_table(MIGRATION).await.unwrap());
    }

    // A launch that fails leaves neither the table nor anything in it.
    #[tokio::test]
    async fn a_launch_that_fails_writes_no_run() {
        let db = sqlite().await;

        RuniqueMigrator(RecordedFailing)
            .up(&db, None)
            .await
            .unwrap_err();

        assert!(!SchemaManager::new(&db).has_table(MIGRATION).await.unwrap());
    }
}
