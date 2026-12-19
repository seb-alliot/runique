use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use super::{definition::Definition, stored::create_table_of};

/// Under SQLite, whether `column` of `table` holds what can't be dropped in
/// place: its uniqueness, the key of the table or a foreign key.
pub(crate) async fn holds_in_place(
    manager: &SchemaManager<'_>,
    table: &str,
    column: &str,
) -> Result<bool, DbErr> {
    let kept = create_table_of(manager.get_connection(), table).await?;
    Ok(kept
        .and_then(|kept| Definition::read(&kept))
        .is_some_and(|definition| definition.holds_in_place(column)))
}
