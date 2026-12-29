use anyhow::Result;
use runique_i18n::keys::cli::makemigrations::error;

use crate::{db::DatabaseEngine, migration::types::ParsedSchema, utils::Refusal};

/// Refuses what `engine` can't create beside the columns of `tables`: an
/// index with a condition under MySQL, an index made to search or an
/// extension anywhere but under PostgreSQL. sea-query writes them all the
/// same, or leaves the search out without a word.
pub(super) fn index_support<'a>(
    tables: impl Iterator<Item = &'a ParsedSchema>,
    engine: &DatabaseEngine,
) -> Result<()> {
    if let DatabaseEngine::PostgreSQL = engine {
        return Ok(());
    }
    for table in tables {
        let name = table.table_name.as_str();
        for index in &table.indexes {
            let refusal = if let Some(method) = &index.method {
                Refusal::new(
                    error::INDEX_POSTGRES_ONLY,
                    [index.name.as_str(), name, method.word(), engine.name()],
                )
            } else if !index.condition.is_empty() && matches!(engine, DatabaseEngine::MySQL) {
                Refusal::new(
                    error::INDEX_PARTIAL_UNSUPPORTED,
                    [index.name.as_str(), name, engine.name()],
                )
            } else {
                continue;
            };
            return Err(refusal.about_table(name).into());
        }
        if let Some(extension) = table.extensions.first() {
            return Err(Refusal::new(
                error::EXTENSION_POSTGRES_ONLY,
                [name, extension.as_str(), engine.name()],
            )
            .about_table(name)
            .into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use runique_dsl::ast::{IndexMethod, IndexTest};

    use super::*;
    use crate::migration::{
        data::index::sample_index,
        types::{ParsedCondition, ParsedIndex},
    };

    #[test]
    fn each_engine_refuses_what_it_does_not_have() {
        let partial = ParsedSchema {
            indexes: vec![ParsedIndex {
                condition: vec![ParsedCondition {
                    column: "a".into(),
                    test: IndexTest::IsNull,
                }],
                ..sample_index("i", "a")
            }],
            ..ParsedSchema::default()
        };
        let search = ParsedSchema {
            indexes: vec![ParsedIndex {
                method: Some(IndexMethod::Contains),
                ..sample_index("i", "a")
            }],
            ..ParsedSchema::default()
        };
        let extension = ParsedSchema {
            extensions: vec!["unaccent".into()],
            ..ParsedSchema::default()
        };
        let plain = ParsedSchema {
            indexes: vec![sample_index("i", "a")],
            ..ParsedSchema::default()
        };
        // The table, then whether PostgreSQL, SQLite and MySQL take it.
        for (table, taken) in [
            (&partial, [true, true, false]),
            (&search, [true, false, false]),
            (&extension, [true, false, false]),
            (&plain, [true, true, true]),
        ] {
            let engines = [
                DatabaseEngine::PostgreSQL,
                DatabaseEngine::SQLite,
                DatabaseEngine::MySQL,
            ];
            for (engine, taken) in engines.iter().zip(taken) {
                let answer = index_support(std::iter::once(table), engine);
                assert_eq!(answer.is_ok(), taken, "{table:?} {}", engine.name());
            }
        }
    }
}
