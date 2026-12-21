use anyhow::Result;

use crate::{
    db::DatabaseEngine,
    migration::types::{ColumnType, ParsedColumn, ParsedSchema},
    utils::Refusal,
};

/// Refuses a table of `tables` that asks `engine` for what it can't do: a
/// unique column, an index or a key on a column it has no index for. The
/// migration would stop halfway.
pub(crate) fn not_indexed<'a>(
    tables: impl Iterator<Item = &'a ParsedSchema>,
    engine: &DatabaseEngine,
) -> Result<()> {
    for table in tables {
        let asked = |column: &ParsedColumn| {
            column.unique
                || table.key_columns.contains(&column.name)
                || table
                    .indexes
                    .iter()
                    .any(|index| index.columns.contains(&column.name))
                || table
                    .foreign_keys
                    .iter()
                    .any(|key| key.columns().any(|(from, _)| from == column.name))
        };
        if let Some(column) = table
            .columns
            .iter()
            .find(|column| !has_an_index_for(engine, column.col_type) && asked(column))
        {
            return Err(Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::COLUMN_NOT_INDEXED,
                [
                    column.name.as_str(),
                    table.table_name.as_str(),
                    column.col_type.as_str(),
                    engine.name(),
                ],
            )
            .about_table(&table.table_name)
            .into());
        }
    }
    Ok(())
}

/// Whether `engine` has an index for a whole column of this type. MySQL
/// asks for a length on a text or a blob, and has none for a JSON;
/// PostgreSQL doesn't compare a `json`.
fn has_an_index_for(engine: &DatabaseEngine, col_type: ColumnType) -> bool {
    match engine {
        DatabaseEngine::MySQL => !matches!(
            col_type,
            ColumnType::Text | ColumnType::Blob | ColumnType::Json | ColumnType::JsonBinary
        ),
        DatabaseEngine::PostgreSQL => col_type != ColumnType::Json,
        DatabaseEngine::SQLite => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{data::index::sample_index, types::ParsedIndex};

    fn table(col_type: ColumnType, unique: bool, indexes: Vec<ParsedIndex>) -> ParsedSchema {
        ParsedSchema {
            table_name: "books".into(),
            columns: vec![ParsedColumn {
                name: "body".into(),
                col_type,
                unique,
                ..ParsedColumn::default()
            }],
            indexes,
            ..ParsedSchema::default()
        }
    }

    #[test]
    fn a_column_is_refused_where_the_engine_has_no_index_for_it() {
        use DatabaseEngine::{MySQL, PostgreSQL, SQLite};
        for (col_type, refused) in [
            (ColumnType::Text, &[MySQL][..]),
            (ColumnType::Blob, &[MySQL]),
            (ColumnType::Json, &[MySQL, PostgreSQL]),
            (ColumnType::String, &[]),
        ] {
            for engine in [PostgreSQL, MySQL, SQLite] {
                for asked in [
                    table(col_type, true, Vec::new()),
                    table(
                        col_type,
                        false,
                        vec![sample_index("idx_books_body", "body")],
                    ),
                ] {
                    assert_eq!(
                        not_indexed([&asked].into_iter(), &engine).is_err(),
                        refused.contains(&engine),
                        "{col_type} on {engine:?}"
                    );
                }
                let plain = table(col_type, false, Vec::new());
                assert!(not_indexed([&plain].into_iter(), &engine).is_ok());
            }
        }
    }
}
