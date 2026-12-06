//! The five operations on an enum that a migration hands over to Runique
//! (`create_enum_type`, `drop_enum_type`, `rename_enum_type`,
//! `add_enum_value`, `rename_enum_value`), run on a real database: under
//! PostgreSQL the type is an object of the database, whose catalogue says
//! what the operation did; elsewhere nothing is written. Against the server
//! `.env.test` names; without its address the test is skipped, as the other
//! tests on a server are.
#[cfg(feature = "postgres")]
mod postgres_enums {
    use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
    use sea_orm_migration::SchemaManager;
    use sea_query::{Alias, ColumnDef, Expr, ExprTrait, Query, Table, extension::postgres::Type};

    use crate::migration::runtime::{
        add_enum_value, create_enum_type, drop_enum_type, rename_enum_type, rename_enum_value,
    };

    async fn postgres() -> Option<DatabaseConnection> {
        let _ = dotenvy::from_filename("../.env.test");
        let Ok(url) = std::env::var("DATABASE_URL_PG") else {
            eprintln!("skipped: DATABASE_URL_PG is not set");
            return None;
        };
        Some(
            Database::connect(&url)
                .await
                .unwrap_or_else(|e| panic!("DATABASE_URL_PG is set but unreachable: {e}")),
        )
    }

    /// The catalogue selection of the type `name`.
    fn type_oid(name: &str) -> sea_query::SelectStatement {
        Query::select()
            .column(Alias::new("oid"))
            .from((Alias::new("pg_catalog"), Alias::new("pg_type")))
            .and_where(Expr::col(Alias::new("typname")).eq(name))
            .to_owned()
    }

    async fn type_exists(db: &DatabaseConnection, name: &str) -> bool {
        db.query_one(&type_oid(name)).await.unwrap().is_some()
    }

    /// The values of the type `name`, in the order the type keeps them.
    async fn values_of(db: &DatabaseConnection, name: &str) -> Vec<String> {
        let rows = db
            .query_all(
                &Query::select()
                    .expr_as(
                        Expr::col(Alias::new("enumlabel")).cast_as(Alias::new("text")),
                        Alias::new("label"),
                    )
                    .from((Alias::new("pg_catalog"), Alias::new("pg_enum")))
                    .and_where(Expr::col(Alias::new("enumtypid")).in_subquery(type_oid(name)))
                    .order_by(Alias::new("enumsortorder"), sea_query::Order::Asc)
                    .to_owned(),
            )
            .await
            .unwrap();
        rows.iter()
            .map(|row| row.try_get::<String>("", "label").unwrap())
            .collect()
    }

    /// A table of its own with one column of the type `name`.
    async fn use_type(db: &DatabaseConnection, table: &str, name: &str) {
        db.execute(
            &Table::create()
                .table(Alias::new(table))
                .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                .col(ColumnDef::new(Alias::new("kind")).custom(Alias::new(name)))
                .to_owned(),
        )
        .await
        .unwrap();
    }

    async fn clean(db: &DatabaseConnection, tables: &[&str], types: &[&str]) {
        for table in tables {
            db.execute(
                &Table::drop()
                    .table(Alias::new(*table))
                    .if_exists()
                    .to_owned(),
            )
            .await
            .unwrap();
        }
        for name in types {
            SchemaManager::new(db)
                .drop_type(Type::drop().if_exists().name(Alias::new(*name)).to_owned())
                .await
                .unwrap();
        }
    }

    #[tokio::test]
    async fn a_created_enum_is_a_type_with_its_values_and_is_not_created_twice() {
        let Some(db) = postgres().await else { return };
        let name = "rq_enum_create";
        clean(&db, &[], &[name]).await;
        let manager = SchemaManager::new(&db);

        assert!(!type_exists(&db, name).await);
        create_enum_type(&manager, "Rq_Enum_Create", &["a", "b"])
            .await
            .unwrap();
        assert_eq!(values_of(&db, name).await, ["a", "b"]);

        // PostgreSQL has no CREATE TYPE IF NOT EXISTS: a second call that
        // asked it anyway would fail, and one that replaced it would change the values.
        create_enum_type(&manager, name, &["a", "b"]).await.unwrap();
        create_enum_type(&manager, name, &["c"]).await.unwrap();
        assert_eq!(values_of(&db, name).await, ["a", "b"]);
        clean(&db, &[], &[name]).await;
    }

    #[tokio::test]
    async fn a_dropped_enum_stays_while_a_column_uses_it_and_goes_with_the_last_one() {
        let Some(db) = postgres().await else { return };
        let (name, table) = ("rq_enum_drop", "rq_enum_drop_t");
        clean(&db, &[table], &[name]).await;
        let manager = SchemaManager::new(&db);
        create_enum_type(&manager, name, &["a"]).await.unwrap();
        use_type(&db, table, name).await;

        drop_enum_type(&manager, "Rq_Enum_Drop").await.unwrap();
        assert!(type_exists(&db, name).await, "a column still uses it");

        clean(&db, &[table], &[]).await;
        drop_enum_type(&manager, "Rq_Enum_Drop").await.unwrap();
        assert!(!type_exists(&db, name).await, "nothing uses it any more");

        drop_enum_type(&manager, name)
            .await
            .expect("a type already gone is not an error");
    }

    #[tokio::test]
    async fn a_renamed_enum_keeps_its_values_and_its_columns() {
        let Some(db) = postgres().await else { return };
        let (from, to, table) = ("rq_enum_from", "rq_enum_to", "rq_enum_rename_t");
        clean(&db, &[table], &[from, to]).await;
        let manager = SchemaManager::new(&db);
        create_enum_type(&manager, from, &["a", "b"]).await.unwrap();
        use_type(&db, table, from).await;

        rename_enum_type(&manager, "Rq_Enum_From", "Rq_Enum_To")
            .await
            .unwrap();
        assert!(!type_exists(&db, from).await);
        assert_eq!(values_of(&db, to).await, ["a", "b"]);
        // The column follows the type: dropping the type now is refused.
        drop_enum_type(&manager, to).await.unwrap();
        assert!(type_exists(&db, to).await);
        clean(&db, &[table], &[to]).await;
    }

    #[tokio::test]
    async fn an_added_value_joins_the_type_once() {
        let Some(db) = postgres().await else { return };
        let name = "rq_enum_add";
        clean(&db, &[], &[name]).await;
        let manager = SchemaManager::new(&db);
        create_enum_type(&manager, name, &["a"]).await.unwrap();

        add_enum_value(&manager, "Rq_Enum_Add", "b").await.unwrap();
        assert_eq!(values_of(&db, name).await, ["a", "b"]);
        add_enum_value(&manager, name, "b").await.unwrap();
        assert_eq!(values_of(&db, name).await, ["a", "b"]);
        clean(&db, &[], &[name]).await;
    }

    #[tokio::test]
    async fn a_renamed_value_is_renamed_in_the_type_and_no_table_is_read() {
        let Some(db) = postgres().await else { return };
        let name = "rq_enum_value";
        clean(&db, &[], &[name]).await;
        let manager = SchemaManager::new(&db);
        create_enum_type(&manager, name, &["a", "b"]).await.unwrap();

        // The place does not exist: under PostgreSQL it is not touched.
        rename_enum_value(
            &manager,
            "Rq_Enum_Value",
            "a",
            "z",
            &[("rq_no_table", "kind")],
        )
        .await
        .unwrap();
        assert_eq!(values_of(&db, name).await, ["z", "b"]);
        clean(&db, &[], &[name]).await;
    }
}

#[cfg(feature = "sqlite")]
mod sqlite_enums {
    use sea_orm::Database;
    use sea_orm_migration::SchemaManager;

    use crate::migration::runtime::{
        add_enum_value, create_enum_type, drop_enum_type, rename_enum_type, rename_enum_value,
    };

    // Where an enum is plain text no type exists, so none of the five
    // writes anything: a missing type is no error for any of them.
    #[tokio::test]
    async fn no_operation_writes_anything_where_an_enum_is_text() {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        let manager = SchemaManager::new(&db);
        create_enum_type(&manager, "kind", &["a"]).await.unwrap();
        add_enum_value(&manager, "kind", "b").await.unwrap();
        rename_enum_type(&manager, "kind", "genre").await.unwrap();
        drop_enum_type(&manager, "genre").await.unwrap();
        rename_enum_value(&manager, "genre", "a", "z", &[])
            .await
            .unwrap();
    }
}
