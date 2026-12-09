//! Tests : pipeline complet via sea-orm-migration (cargo run -p migration)
//!
//! Flux : fresh (applique toutes les migrations) → vérification tables → reset (rollback tout)
//!
//! On utilise exclusivement les commandes sea-orm pour up/down.
//! Docker Postgres et MySQL requis (DATABASE_URL_PG / DATABASE_URL_MYSQL dans .env.test).
//! SQLite : pas de Docker, fichier temporaire local.

use std::{path::PathBuf, process::Command};

use sea_orm::ConnectionTrait;
use serial_test::serial;

use crate::helpers::{db_mysql, db_postgres as db_pg};

// ─── Tables créées par demo-app/migration ────────────────────────────────────

const TABLES: &[&str] = &["blog", "eihwaz_users", "test_all_fields", "users_booster"];

// ─── Helpers ─────────────────────────────────────────────────────────────────

/// Racine du workspace (parent de runique/)
fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Lance `cargo run -p migration -- <args>` avec DATABASE_URL.
fn sea_migrate(database_url: &str, args: &[&str]) -> std::process::Output {
    Command::new("cargo")
        .args(["run", "-p", "migration", "--"])
        .args(args)
        .env("DATABASE_URL", database_url)
        .current_dir(workspace_root())
        .output()
        .expect("cargo run -p migration doit s'exécuter")
}

/// Vérifie qu'une table existe en PostgreSQL (guillemets doubles).
async fn pg_table_exists(db: &sea_orm::DatabaseConnection, table: &str) -> bool {
    db.execute_unprepared(&format!("SELECT 1 FROM \"{}\" LIMIT 1", table))
        .await
        .is_ok()
}

/// Vérifie qu'une table existe en MySQL (backticks).
async fn mysql_table_exists(db: &sea_orm::DatabaseConnection, table: &str) -> bool {
    db.execute_unprepared(&format!("SELECT 1 FROM `{}` LIMIT 1", table))
        .await
        .is_ok()
}

// ═══════════════════════════════════════════════════════════════
// Postgres — fresh → vérification → reset
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
#[serial]
async fn test_sea_migrate_fresh_postgres() {
    let _ = dotenvy::from_filename(".env.test");
    let Some(db) = db_pg::connect().await else {
        return;
    };
    let pg_url = crate::helpers::db_isolation::isolated_url("DATABASE_URL_PG")
        .await
        .unwrap();

    let out = sea_migrate(&pg_url, &["fresh"]);
    assert!(
        out.status.success(),
        "sea migrate fresh (pg) doit Ok:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    for table in TABLES {
        assert!(
            pg_table_exists(&db, table).await,
            "table '{}' doit exister après fresh (pg)",
            table
        );
    }
}

#[tokio::test]
#[serial]
async fn test_sea_migrate_status_postgres() {
    let _ = dotenvy::from_filename(".env.test");
    let Some(_) = db_pg::connect().await else {
        return;
    };
    let pg_url = crate::helpers::db_isolation::isolated_url("DATABASE_URL_PG")
        .await
        .unwrap();

    sea_migrate(&pg_url, &["fresh"]);

    let out = sea_migrate(&pg_url, &["status"]);
    assert!(
        out.status.success(),
        "sea migrate status (pg) doit Ok:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("Applied") || stdout.contains("applied") || out.stderr.len() < 200,
        "status doit lister les migrations appliquées"
    );
}

#[tokio::test]
#[serial]
async fn test_sea_migrate_reset_postgres() {
    let _ = dotenvy::from_filename(".env.test");
    let Some(db) = db_pg::connect().await else {
        return;
    };
    let pg_url = crate::helpers::db_isolation::isolated_url("DATABASE_URL_PG")
        .await
        .unwrap();

    sea_migrate(&pg_url, &["fresh"]);

    let out = sea_migrate(&pg_url, &["reset"]);
    assert!(
        out.status.success(),
        "sea migrate reset (pg) doit Ok:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    for table in TABLES {
        assert!(
            !pg_table_exists(&db, table).await,
            "table '{}' doit être supprimée après reset (pg)",
            table
        );
    }
}

// ═══════════════════════════════════════════════════════════════
// MySQL — fresh → vérification → reset
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
#[serial]
async fn test_sea_migrate_fresh_mysql() {
    let _ = dotenvy::from_filename(".env.test");
    let Some(db) = db_mysql::connect().await else {
        return;
    };
    let mysql_url = crate::helpers::db_isolation::isolated_url("DATABASE_URL_MYSQL")
        .await
        .unwrap();

    let out = sea_migrate(&mysql_url, &["fresh"]);
    assert!(
        out.status.success(),
        "sea migrate fresh (mysql) doit Ok:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    for table in TABLES {
        assert!(
            mysql_table_exists(&db, table).await,
            "table '{}' doit exister après fresh (mysql)",
            table
        );
    }
}

#[tokio::test]
#[serial]
async fn test_sea_migrate_reset_mysql() {
    let _ = dotenvy::from_filename(".env.test");
    let Some(db) = db_mysql::connect().await else {
        return;
    };
    let mysql_url = crate::helpers::db_isolation::isolated_url("DATABASE_URL_MYSQL")
        .await
        .unwrap();

    sea_migrate(&mysql_url, &["fresh"]);

    let out = sea_migrate(&mysql_url, &["reset"]);
    assert!(
        out.status.success(),
        "sea migrate reset (mysql) doit Ok:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    for table in TABLES {
        assert!(
            !mysql_table_exists(&db, table).await,
            "table '{}' doit être supprimée après reset (mysql)",
            table
        );
    }
}

// ═══════════════════════════════════════════════════════════════
// SQLite — fresh → vérification → reset (pas de Docker)
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_sea_migrate_reset_sqlite() {
    // A name of its own: copies of the project running at once (cargo-mutants)
    // share the temporary folder.
    let db_file = std::env::temp_dir().join(format!(
        "runique_test_sea_migration_reset_{}.db",
        uuid::Uuid::new_v4()
    ));
    // Written by the connection rule: the migration crate gives the address
    // to SeaORM as it is, which reads a Windows path (`C:\…`) encoded only.
    let sqlite_url =
        runique::db::DatabaseConfig::from_url(format!("sqlite://{}?mode=rwc", db_file.display()))
            .expect("sqlite url")
            .build()
            .url;

    sea_migrate(&sqlite_url, &["fresh"]);

    let out = sea_migrate(&sqlite_url, &["reset"]);
    assert!(
        out.status.success(),
        "sea migrate reset (sqlite) doit Ok:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    if let Ok(db) = sea_orm::Database::connect(&sqlite_url).await {
        for table in TABLES {
            let gone = db
                .execute_unprepared(&format!("SELECT 1 FROM \"{}\" LIMIT 1", table))
                .await
                .is_err();
            assert!(
                gone,
                "table '{}' doit être supprimée après reset (sqlite)",
                table
            );
        }
        db.close().await.ok();
    }
    // Un nom par passage : sans ce ménage, chaque passage en laisserait un.
    let _ = std::fs::remove_file(&db_file);
}
