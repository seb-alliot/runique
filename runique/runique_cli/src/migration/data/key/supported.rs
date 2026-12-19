use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

/// Called first by the migrations generated while SQLite could not change
/// the keys of an existing table. Every engine can now: nothing stops them.
pub fn key_changes_supported(_: &SchemaManager<'_>, _: &str) -> Result<(), DbErr> {
    Ok(())
}
