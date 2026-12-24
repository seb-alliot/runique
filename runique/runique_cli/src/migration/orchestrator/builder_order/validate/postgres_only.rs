use anyhow::Result;

use crate::{
    db::DatabaseEngine,
    migration::types::{ColumnType, ParsedSchema},
    utils::Refusal,
};

/// Refuses an array in `tables` when `engine` isn't PostgreSQL, the only one
/// to have them: the migration would stop halfway.
pub(super) fn postgres_only<'a>(
    mut tables: impl Iterator<Item = &'a ParsedSchema>,
    engine: &DatabaseEngine,
) -> Result<()> {
    if let DatabaseEngine::PostgreSQL = engine {
        return Ok(());
    }
    let array = tables.find_map(|table| {
        let column = table.columns.iter().find(|column| {
            matches!(
                column.col_type,
                ColumnType::TextArray
                    | ColumnType::IntegerArray
                    | ColumnType::DateTimeArray
                    | ColumnType::EnumArray
            )
        })?;
        Some((table, column))
    });
    let Some((table, column)) = array else {
        return Ok(());
    };
    Err(Refusal::new(
        runique_i18n::keys::cli::makemigrations::error::COLUMN_POSTGRES_ONLY,
        [
            column.name.as_str(),
            table.table_name.as_str(),
            column.col_type.as_str(),
            engine.name(),
        ],
    )
    .about_table(&table.table_name)
    .into())
}
