//! Helper PostgreSQL pour les tests d'intégration Docker.
//!
//! Nécessite que le container Docker soit actif et que `DATABASE_URL_PG`
//! soit défini dans `.env.test` ou dans l'environnement.
//!
//! Si la variable est absente, les tests appelant ce module retournent
//! immédiatement (`skip` implicite — personne n'a demandé ces tests).
//! Si elle est définie mais le container n'est pas joignable, `connect()`
//! **panique** — un test qui ne peut pas vérifier ce qu'il est censé vérifier
//! ne doit pas se rapporter comme "passed". Visible par défaut, sans flag.
//!
//! # Lancer les containers
//! ```bash
//! docker compose up -d
//! ```
//!
//! # Exemple
//! ```rust
//! #[tokio::test]
//! async fn mon_test_pg() {
//!     let Some(db) = db_postgres::connect().await else { return };
//!     db_postgres::exec(&db, "CREATE TABLE t (id SERIAL PRIMARY KEY, val TEXT)").await;
//!     db_postgres::exec(&db, "INSERT INTO t (val) VALUES ('hello')").await;
//!     db_postgres::assert_count(&db, "t", 1).await;
//! }
//! ```

use runique::sea_orm::{
    ConnectionTrait, Database, DatabaseConnection,
    sea_query::{Alias, Asterisk, Expr, Func, Query},
};

/// Charge `.env.test` si présent, puis retourne une connexion PostgreSQL.
/// Retourne `None` si `DATABASE_URL_PG` n'est pas défini (test ignoré).
pub async fn connect() -> Option<DatabaseConnection> {
    let Some(url) = super::db_isolation::isolated_url("DATABASE_URL_PG").await else {
        eprintln!(
            "SKIPPED: DATABASE_URL_PG is not set, the Postgres part of this test did not run"
        );
        return None;
    };
    match Database::connect(&url).await {
        Ok(db) => Some(db),
        Err(e) => panic!(
            "DATABASE_URL_PG is set ({url}) but the Postgres container is unreachable: {e}\n\
             Run `docker compose up -d`, or unset DATABASE_URL_PG in .env.test to skip Postgres tests."
        ),
    }
}

/// Exécute une instruction SQL brute et retourne le nombre de lignes affectées.
pub async fn exec(db: &DatabaseConnection, sql: &str) -> u64 {
    db.execute_unprepared(sql)
        .await
        .unwrap_or_else(|e| panic!("exec SQL (pg) échoué : {e}\n  SQL : {sql}"))
        .rows_affected()
}

/// Exécute une instruction SQL et vérifie que `n` lignes ont été affectées.
pub async fn exec_expect(db: &DatabaseConnection, sql: &str, n: u64) {
    let affected = exec(db, sql).await;
    assert_eq!(
        affected, n,
        "exec_expect (pg) : attendu {n} ligne(s), reçu {affected}\n  SQL : {sql}"
    );
}

/// Retourne le nombre de lignes dans `table`.
pub async fn count(db: &DatabaseConnection, table: &str) -> i64 {
    let stmt = Query::select()
        .expr_as(Func::count(Expr::col(Asterisk)), Alias::new("n"))
        .from(Alias::new(table))
        .to_owned();

    let row = db
        .query_one(&stmt)
        .await
        .unwrap_or_else(|e| panic!("count(pg:{table}) échoué : {e}"))
        .unwrap_or_else(|| panic!("count(pg:{table}) : aucune ligne retournée"));

    row.try_get::<i64>("", "n")
        .unwrap_or_else(|e| panic!("count(pg:{table}) : lecture échouée : {e}"))
}

/// Vérifie que la table `table` contient exactement `expected` lignes.
pub async fn assert_count(db: &DatabaseConnection, table: &str, expected: i64) {
    let n = count(db, table).await;
    assert_eq!(
        n, expected,
        "assert_count(pg:{table}) : attendu {expected} ligne(s), reçu {n}"
    );
}
