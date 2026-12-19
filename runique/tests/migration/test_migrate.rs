//! Tests : cli/migrate.rs. `up()` délègue à `sea-orm-cli migrate up`.

use runique_cli::{Command, Paths, execute};
use serial_test::serial;

use crate::helpers::{db_mysql, db_postgres as db_pg};

const ENTITIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../demo-app/src/entities");

/// `migration up` on the migration crate at `migrations`.
async fn up(entities: &str, migrations: &str) -> anyhow::Result<()> {
    execute(
        Command::Up,
        Some(Paths {
            entities: entities.to_string(),
            migrations: migrations.to_string(),
        }),
    )
    .await
}

// ═══════════════════════════════════════════════════════════════
// up() — teste les deux DB (Postgres + MySQL)
// ═══════════════════════════════════════════════════════════════

// Ignoré sur Windows avec code page non-UTF-8 (bug SQLx sur Windows français)
// Validé sur le fixe (Ryzen 7 5800X). Relancer manuellement avec : cargo test test_up -- --ignored
#[tokio::test]
#[ignore]
#[serial]
async fn test_up_retourne_ok() {
    dotenvy::from_filename(".env.test").ok();
    let Some(pg_url) = crate::helpers::db_isolation::isolated_url("DATABASE_URL_PG").await else {
        return; // skip si pas de Docker
    };
    unsafe { std::env::set_var("DATABASE_URL", &pg_url) };
    let migration_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../demo-app/migration");
    let result = up(ENTITIES, migration_dir).await;
    assert!(result.is_ok(), "up() Postgres doit Ok: {:?}", result);

    // `Ok` seul ne prouve pas que le schéma existe réellement — `count()` panique
    // si la table n'existe pas (requête SQL qui échoue), donc son succès prouve
    // que la table framework ET une table métier demo-app ont bien été créées.
    let Some(db) = db_pg::connect().await else {
        return;
    };
    db_pg::count(&db, "eihwaz_users").await;
    db_pg::count(&db, "blog").await;
}

// Ignoré sur Windows avec code page non-UTF-8 (bug SQLx sur Windows français)
// Validé sur le fixe (Ryzen 7 5800X). Relancer manuellement avec : cargo test test_up -- --ignored
#[tokio::test]
#[ignore]
#[serial]
async fn test_up_mysql_retourne_ok() {
    dotenvy::from_filename(".env.test").ok();
    let Some(mysql_url) = crate::helpers::db_isolation::isolated_url("DATABASE_URL_MYSQL").await
    else {
        return; // skip si pas de Docker
    };
    unsafe { std::env::set_var("DATABASE_URL", &mysql_url) };
    let migration_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../demo-app/migration");
    let result = up(ENTITIES, migration_dir).await;
    assert!(result.is_ok(), "up() MySQL doit Ok: {:?}", result);

    // Idem Postgres : `count()` panique si la table n'existe pas, donc son succès
    // prouve que le schéma a réellement été créé, pas juste que `up()` a retourné Ok.
    let Some(db) = db_mysql::connect().await else {
        return;
    };
    db_mysql::count(&db, "eihwaz_users").await;
    db_mysql::count(&db, "blog").await;
}

const MISSING: &str = "/chemin/inexistant/abc";
/// Set for the process `test_up_chemin_inexistant_retourne_err` starts.
const CHILD: &str = "RUNIQUE_TEST_UP_WITHOUT_CRATE";

/// Does nothing in a normal run: the test below starts it in a process of its
/// own.
#[tokio::test]
async fn child_up_chemin_inexistant() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    let err = up(ENTITIES, MISSING)
        .await
        .expect_err("up() chemin inexistant doit Err")
        .to_string();
    // Refused before sea-orm-cli runs: the message names the folder.
    assert!(err.contains(MISSING), "{err}");
}

/// The database is read before the folder, so the command needs one. It is
/// given to another process: set in this one, the tests that run at the same
/// time would read it too. Nothing connects to it.
#[test]
fn test_up_chemin_inexistant_retourne_err() {
    let (_, module) = module_path!().split_once("::").unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("{module}::child_up_chemin_inexistant")])
        .env(CHILD, "1")
        .env("DATABASE_URL", "sqlite://unused.sqlite")
        .output()
        .unwrap();
    let shown = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && shown.contains("1 passed"),
        "{shown}"
    );
}
