//! PostgreSQL: what several of its cases ask the database.
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::SelectStatement;

/// Whether `query` finds a row.
pub(crate) async fn finds(
    manager: &SchemaManager<'_>,
    query: &SelectStatement,
) -> Result<bool, DbErr> {
    Ok(manager.get_connection().query_one(query).await?.is_some())
}

#[cfg(all(test, feature = "postgres"))]
mod tests {
    use sea_orm::Database;
    use sea_query::{Alias, Expr, ExprTrait, Query};

    use super::*;

    // A row found is true, and none found is false: against the server
    // `.env.test` names, skipped without its address.
    #[tokio::test]
    async fn a_query_finds_a_row_or_none() {
        let _ = dotenvy::from_filename("../.env.test");
        let Ok(url) = std::env::var("DATABASE_URL_PG") else {
            eprintln!("skipped: DATABASE_URL_PG is not set");
            return;
        };
        let db = Database::connect(&url).await.unwrap();
        let manager = SchemaManager::new(&db);
        let of_type = |name: &str| {
            Query::select()
                .expr(Expr::val(1))
                .from((Alias::new("pg_catalog"), Alias::new("pg_type")))
                .and_where(Expr::col(Alias::new("typname")).eq(name))
                .to_owned()
        };

        assert!(finds(&manager, &of_type("int4")).await.unwrap());
        assert!(
            !finds(&manager, &of_type("rq_no_such_type"))
                .await
                .unwrap()
        );
    }
}
