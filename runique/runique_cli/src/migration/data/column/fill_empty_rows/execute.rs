use runique_i18n::tf;
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, ColumnDef, Expr, ExprTrait, Query};

use crate::migration::utils::{given_values::given_to, has_rows};

/// Gives the empty rows of `column` the value typed for it, under the name
/// of the migration. Nothing when no row is empty; an error when one is and
/// no value was given.
pub async fn execute(
    manager: &SchemaManager<'_>,
    migration: &str,
    table: &str,
    column: ColumnDef,
) -> Result<(), DbErr> {
    let name = column.get_column_name();
    let empty = || Expr::col(Alias::new(&name)).is_null();
    let db = manager.get_connection();
    if !has_rows(db, table, empty()).await? {
        return Ok(());
    }
    let value = given_to(migration, table, &name)?
        .and_then(|given| given.expression())
        .ok_or_else(|| {
            DbErr::Custom(tf(
                runique_i18n::keys::cli::migrate::error::COLUMN_WITHOUT_VALUE,
                &[table, &name],
            ))
        })?;
    db.execute(
        &Query::update()
            .table(Alias::new(table))
            .value(Alias::new(&name), value)
            .and_where(empty())
            .to_owned(),
    )
    .await?;
    Ok(())
}

#[cfg(all(test, feature = "sqlite"))]
mod tests {
    use sea_orm::{Database, DatabaseConnection};
    use sea_query::{Order, Table};

    use super::*;
    use crate::migration::{
        types::ColumnType,
        utils::given_values::{GivenValue, with_given_values},
    };

    async fn books() -> DatabaseConnection {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        db.execute(
            &Table::create()
                .table(Alias::new("books"))
                .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                .col(ColumnDef::new(Alias::new("pages")).integer().null())
                .to_owned(),
        )
        .await
        .unwrap();
        db
    }

    async fn add(db: &DatabaseConnection, id: i32, pages: Option<i32>) {
        db.execute(
            &Query::insert()
                .into_table(Alias::new("books"))
                .columns([Alias::new("id"), Alias::new("pages")])
                .values_panic([id.into(), pages.into()])
                .to_owned(),
        )
        .await
        .unwrap();
    }

    async fn pages(db: &DatabaseConnection) -> Vec<Option<i32>> {
        db.query_all(
            &Query::select()
                .column(Alias::new("pages"))
                .from(Alias::new("books"))
                .order_by(Alias::new("id"), Order::Asc)
                .to_owned(),
        )
        .await
        .unwrap()
        .iter()
        .map(|row| row.try_get_by_index(0).unwrap())
        .collect()
    }

    async fn fill(db: &DatabaseConnection) -> Result<(), DbErr> {
        let column = ColumnDef::new(Alias::new("pages")).integer().to_owned();
        execute(&SchemaManager::new(db), "m1", "books", column).await
    }

    fn five(migration: &str) -> Vec<GivenValue> {
        vec![GivenValue::to_column(
            migration,
            "books",
            "pages",
            (ColumnType::Integer, None),
            "5",
        )]
    }

    #[tokio::test]
    async fn the_empty_rows_take_the_value_and_the_others_keep_theirs() {
        let db = books().await;
        add(&db, 1, Some(7)).await;
        add(&db, 2, None).await;
        with_given_values(five("m1"), fill(&db)).await.unwrap();
        assert_eq!(pages(&db).await, [Some(7), Some(5)]);
    }

    // The value of another migration is not this one's.
    #[tokio::test]
    async fn an_empty_row_without_a_value_stops_the_migration() {
        let db = books().await;
        add(&db, 1, None).await;
        for given in [Vec::new(), five("m2")] {
            let refused = with_given_values(given, fill(&db)).await.unwrap_err();
            assert_eq!(
                refused.to_string(),
                DbErr::Custom(tf(
                    runique_i18n::keys::cli::migrate::error::COLUMN_WITHOUT_VALUE,
                    &["books", "pages"]
                ))
                .to_string()
            );
        }
        assert_eq!(pages(&db).await, [None]);
    }

    #[tokio::test]
    async fn no_value_is_needed_without_an_empty_row() {
        let db = books().await;
        fill(&db).await.unwrap();
        add(&db, 1, Some(7)).await;
        fill(&db).await.unwrap();
        assert_eq!(pages(&db).await, [Some(7)]);
    }
}
