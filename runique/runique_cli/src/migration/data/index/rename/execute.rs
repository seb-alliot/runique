use sea_orm::{DbBackend, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, IndexCreateStatement, Table};

use crate::migration::{data::index::delete, runtime::engine::backend};

/// Gives the index `old_name` of `table` the name of `index`, which says the
/// same thing.
///
/// PostgreSQL renames it in place, with the statement that renames a table:
/// it refuses to drop an index a foreign key points to. SQLite can't rename
/// an index, and SeaQuery has no such statement for MySQL: there the new one
/// is created, then the old one dropped. In that order: MySQL refuses to drop
/// the last index a foreign key relies on.
pub async fn execute(
    manager: &SchemaManager<'_>,
    table: &str,
    old_name: &str,
    index: IndexCreateStatement,
) -> Result<(), DbErr> {
    if backend(manager) == DbBackend::Postgres
        && let Some(name) = index.get_index_spec().get_name()
    {
        return manager
            .rename_table(
                Table::rename()
                    .table(Alias::new(old_name), Alias::new(name))
                    .to_owned(),
            )
            .await;
    }
    manager.create_index(index).await?;
    delete::execute(manager, table, old_name).await
}
