use sea_orm::{ConnectionTrait, DbErr, EntityTrait, Schema};

use crate::utils::aliases::ADb;

/// A SQLite database in memory holding the table of `entity`, empty.
pub(crate) async fn sqlite_with<E: EntityTrait>(entity: E) -> Result<ADb, DbErr> {
    let db = sea_orm::Database::connect("sqlite::memory:").await?;
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    db.execute(&schema.create_table_from_entity(entity)).await?;
    Ok(ADb::from_connection(db))
}
