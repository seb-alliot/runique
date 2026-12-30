//! `eihwaz_migration` as `RuniqueMigrator` keeps it, on every engine: the
//! run is written where SeaORM runs it, in one transaction on PostgreSQL
//! and SQLite, and as it goes on MySQL.
use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr};
use sea_orm_migration::{
    MigrationName, MigrationTrait, MigratorTrait, MigratorTraitSelf, SchemaManager,
};
use sea_query::{Alias, ColumnDef, DynIden, IntoIden, Order, Query, Table};

use super::*;
use crate::{
    migration::runtime::RuniqueMigrator,
    table_runique::{
        eihwaz_migration::{EIHWAZ_MIGRATION_NAME, EihwazMigrationMigration},
        table_name::MIGRATION,
    },
};

const RECORDS: &str = "rq_own_records";

struct Create(&'static str);

impl MigrationName for Create {
    fn name(&self) -> &str {
        self.0
    }
}

#[sea_orm_migration::async_trait::async_trait]
impl MigrationTrait for Create {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new(self.0))
                    .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Alias::new(self.0)).to_owned())
            .await
    }
}

struct Fails(&'static str);

impl MigrationName for Fails {
    fn name(&self) -> &str {
        self.0
    }
}

#[sea_orm_migration::async_trait::async_trait]
impl MigrationTrait for Fails {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        Create(self.0).up(manager).await?;
        Err(DbErr::Custom("the migration fails".to_owned()))
    }
}

struct Failing;

impl MigratorTrait for Failing {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(EihwazMigrationMigration),
            Box::new(Create("rq_first")),
            Box::new(Fails("rq_second")),
        ]
    }

    fn migration_table_name() -> DynIden {
        Alias::new(RECORDS).into_iden()
    }
}

/// The migrations of a project, the one of `eihwaz_migration` first or not
/// there at all.
struct Project<const WITH_TABLE: bool>;

impl<const WITH_TABLE: bool> MigratorTrait for Project<WITH_TABLE> {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        let mut migrations: Vec<Box<dyn MigrationTrait>> = Vec::new();
        if WITH_TABLE {
            migrations.push(Box::new(EihwazMigrationMigration));
        }
        migrations.extend([
            Box::new(Create("rq_first")) as Box<dyn MigrationTrait>,
            Box::new(Create("rq_second")),
            Box::new(Create("rq_third")),
        ]);
        migrations
    }

    fn migration_table_name() -> DynIden {
        Alias::new(RECORDS).into_iden()
    }
}

/// Only what is applied before the migration of the table is added to
/// `lib.rs`.
struct Before;

impl MigratorTrait for Before {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(Create("rq_first")), Box::new(Create("rq_second"))]
    }

    fn migration_table_name() -> DynIden {
        Alias::new(RECORDS).into_iden()
    }
}

async fn connect(engine: &TestEngine) -> DatabaseConnection {
    sea_orm::Database::connect(&engine.url).await.unwrap()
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

// Each `up` that applies something writes it under the version after the
// highest one, the others write nothing, and a `down` takes out what it
// rolled back: with several versions already written, so that the order the
// highest is looked for in counts.
fn each_up_writes_the_next_version_and_each_down_takes_out_its_own(engine: &TestEngine) {
    block_on(async {
        let db = connect(engine).await;
        let migrator = RuniqueMigrator(Project::<true>);

        migrator.up(&db, Some(1)).await.unwrap();
        migrator.up(&db, Some(1)).await.unwrap();
        migrator.up(&db, None).await.unwrap();
        migrator.up(&db, None).await.unwrap();
        assert_eq!(
            written(&db).await,
            [
                row(1, EIHWAZ_MIGRATION_NAME),
                row(2, "rq_first"),
                row(3, "rq_second"),
                row(3, "rq_third"),
            ]
        );

        migrator.down(&db, Some(1)).await.unwrap();
        assert_eq!(
            written(&db).await,
            [
                row(1, EIHWAZ_MIGRATION_NAME),
                row(2, "rq_first"),
                row(3, "rq_second"),
            ]
        );

        migrator.down(&db, Some(0)).await.unwrap();
        assert_eq!(written(&db).await.len(), 3);

        migrator.down(&db, None).await.unwrap();
        assert!(!SchemaManager::new(&db).has_table(MIGRATION).await.unwrap());
    });
}
on_every_engine!(each_up_writes_the_next_version_and_each_down_takes_out_its_own);

// A project that had applied migrations before the one of the table was
// added to `lib.rs`: they are the version 0, the run that creates the table
// the 1, and it is read before the run, not after.
fn what_was_applied_before_the_table_is_the_version_0(engine: &TestEngine) {
    block_on(async {
        let db = connect(engine).await;

        RuniqueMigrator(Before).up(&db, None).await.unwrap();
        assert!(!SchemaManager::new(&db).has_table(MIGRATION).await.unwrap());

        RuniqueMigrator(Project::<true>)
            .up(&db, None)
            .await
            .unwrap();

        assert_eq!(
            written(&db).await,
            [
                row(0, "rq_first"),
                row(0, "rq_second"),
                row(1, EIHWAZ_MIGRATION_NAME),
                row(1, "rq_third"),
            ]
        );
    });
}
on_every_engine!(what_was_applied_before_the_table_is_the_version_0);

// Without the migration of the table in `lib.rs`, nothing is written and
// nothing fails, an `up` as a `down`.
fn without_the_table_a_run_writes_nothing(engine: &TestEngine) {
    block_on(async {
        let db = connect(engine).await;
        let migrator = RuniqueMigrator(Project::<false>);

        migrator.up(&db, None).await.unwrap();
        assert!(!SchemaManager::new(&db).has_table(MIGRATION).await.unwrap());

        migrator.down(&db, Some(1)).await.unwrap();
        assert!(!SchemaManager::new(&db).has_table(MIGRATION).await.unwrap());
        assert!(SchemaManager::new(&db).has_table("rq_first").await.unwrap());
        assert!(!SchemaManager::new(&db).has_table("rq_third").await.unwrap());
    });
}
on_every_engine!(without_the_table_a_run_writes_nothing);

// A run that fails: PostgreSQL and SQLite take everything back, the record
// with it. MySQL keeps what was applied before the failure, and so must its
// record, written all the same, while the error given back is the run's,
// with what was undone of the migration that failed.
fn a_failed_run_is_recorded_only_where_the_engine_keeps_it(engine: &TestEngine) {
    block_on(async {
        let db = connect(engine).await;

        let failure = RuniqueMigrator(Failing).up(&db, None).await.unwrap_err();

        let failure = failure.to_string();
        let own = DbErr::Custom("the migration fails".to_owned()).to_string();
        match engine.engine {
            DatabaseEngine::MySQL => assert!(failure.starts_with(&format!("{own}\n")), "{failure}"),
            _ => assert_eq!(failure, own),
        }
        let manager = SchemaManager::new(&db);
        match engine.engine {
            DatabaseEngine::MySQL => {
                assert!(manager.has_table("rq_first").await.unwrap());
                assert_eq!(
                    written(&db).await,
                    [row(1, EIHWAZ_MIGRATION_NAME), row(1, "rq_first")]
                );
            }
            _ => {
                assert!(!manager.has_table("rq_first").await.unwrap());
                assert!(!manager.has_table(MIGRATION).await.unwrap());
            }
        }
    });
}
on_every_engine!(a_failed_run_is_recorded_only_where_the_engine_keeps_it);
