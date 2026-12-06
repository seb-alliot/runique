//! `eihwaz_migration`, kept by `run_migrator`: each `up` writes the migrations
//! it applied under a new version, each `down` takes out those it rolled back.
//! The table comes from a framework migration of the project's `lib.rs`
//! (`EihwazMigrationMigration`): nothing is written while it doesn't exist.
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::{IntoSchemaManagerConnection, MigratorTrait, SchemaManager};
use sea_query::{Alias, Expr, ExprTrait, Order, Query};

use crate::{migration::utils::Direction, table_runique::table_name::MIGRATION};

/// What a run starts from: the migrations applied before it, and whether
/// `eihwaz_migration` existed then.
pub(crate) struct MigrationRecord {
    before: Vec<String>,
    existed: bool,
}

impl MigrationRecord {
    /// Reads what is applied before the run, and whether `eihwaz_migration`
    /// exists.
    pub(crate) async fn open<'c, M, C>(db: C) -> Result<Self, DbErr>
    where
        M: MigratorTrait,
        C: IntoSchemaManagerConnection<'c> + Copy,
    {
        Ok(Self {
            before: applied::<M, _>(db).await?,
            existed: SchemaManager::new(db).has_table(MIGRATION).await?,
        })
    }

    /// Writes what the run did, when `eihwaz_migration` exists after it: after
    /// an `up`, the migrations it applied, under the version after the highest;
    /// after a `down`, the migrations it rolled back are taken out.
    pub(crate) async fn close<'c, M, C>(self, db: C, direction: Direction) -> Result<(), DbErr>
    where
        M: MigratorTrait,
        C: IntoSchemaManagerConnection<'c> + Copy,
    {
        if !SchemaManager::new(db).has_table(MIGRATION).await? {
            return Ok(());
        }
        if !self.existed {
            // The table came with this run: what was applied before it is the
            // version 0.
            write(db, 0, &self.before).await?;
        }
        let after = applied::<M, _>(db).await?;
        match direction {
            Direction::Up => {
                let applied: Vec<String> = after
                    .into_iter()
                    .filter(|name| !self.before.contains(name))
                    .collect();
                if !applied.is_empty() {
                    let version = highest_version(db).await?.map_or(1, |version| version + 1);
                    write(db, version, &applied).await?;
                }
            }
            Direction::Down => {
                let rolled_back: Vec<String> = self
                    .before
                    .into_iter()
                    .filter(|name| !after.contains(name))
                    .collect();
                if !rolled_back.is_empty() {
                    let delete = Query::delete()
                        .from_table(Alias::new(MIGRATION))
                        .and_where(Expr::col(Alias::new("migration")).is_in(rolled_back))
                        .to_owned();
                    db.into_database_executor().execute(&delete).await?;
                }
            }
        }
        Ok(())
    }
}

/// The migrations of `M` its records table marks applied: read through
/// SeaORM, which knows where the project records them.
async fn applied<'c, M, C>(db: C) -> Result<Vec<String>, DbErr>
where
    M: MigratorTrait,
    C: IntoSchemaManagerConnection<'c>,
{
    let applied = M::get_applied_migrations(&db.into_database_executor()).await?;
    Ok(applied
        .iter()
        .map(|migration| migration.name().to_owned())
        .collect())
}

/// One row per migration of `names`, under `version`.
async fn write<'c, C>(db: C, version: i32, names: &[String]) -> Result<(), DbErr>
where
    C: IntoSchemaManagerConnection<'c>,
{
    if names.is_empty() {
        return Ok(());
    }
    let mut insert = Query::insert()
        .into_table(Alias::new(MIGRATION))
        .columns([Alias::new("version"), Alias::new("migration")])
        .to_owned();
    for name in names {
        // Two values for the two columns: the count always matches.
        insert.values_panic([version.into(), name.as_str().into()]);
    }
    db.into_database_executor().execute(&insert).await?;
    Ok(())
}

/// The highest version written, `None` when the table holds none.
async fn highest_version<'c, C>(db: C) -> Result<Option<i32>, DbErr>
where
    C: IntoSchemaManagerConnection<'c>,
{
    let select = Query::select()
        .column(Alias::new("version"))
        .from(Alias::new(MIGRATION))
        .order_by(Alias::new("version"), Order::Desc)
        .limit(1)
        .to_owned();
    match db.into_database_executor().query_one(&select).await? {
        Some(row) => Ok(Some(row.try_get::<i32>("", "version")?)),
        None => Ok(None),
    }
}
