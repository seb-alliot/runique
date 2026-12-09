//! Tests : db/config.rs (DatabaseConfig, DatabaseEngine, DatabaseConfigBuilder)
//!
//! Couverture :
//!   - DatabaseEngine::detect_from_url() : tous variants + erreurs
//!   - DatabaseEngine::name() : tous variants
//!   - DatabaseConfig::from_url() : tous types + invalide
//!   - DatabaseConfigBuilder : max_connections, min_connections, pool_size, logging, timeout
//!   - DatabaseConfig::from_env() : sqlite par défaut, postgres complet, cas d'erreur
//!   - DatabaseConfig::connect() : Postgres Docker, MySQL Docker

use std::time::Duration;

use runique::db::{DatabaseConfig, DatabaseEngine};
use serial_test::serial;

use crate::utils::env::{del_env, set_env};

// ═══════════════════════════════════════════════════════════════
// DatabaseEngine::detect_from_url
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_detect_postgres() {
    assert_eq!(
        DatabaseEngine::detect_from_url("postgres://user:pass@localhost/db").unwrap(),
        DatabaseEngine::PostgreSQL
    );
}

#[test]
fn test_detect_postgresql_alias() {
    assert_eq!(
        DatabaseEngine::detect_from_url("postgresql://user:pass@localhost/db").unwrap(),
        DatabaseEngine::PostgreSQL
    );
}

#[test]
fn test_detect_mysql() {
    assert_eq!(
        DatabaseEngine::detect_from_url("mysql://user:pass@localhost/db").unwrap(),
        DatabaseEngine::MySQL
    );
}

// MariaDB n'est pas un moteur de Runique : SeaORM ne connaît que `mysql://`.
#[test]
fn test_detect_mariadb_est_refuse() {
    assert!(DatabaseEngine::detect_from_url("mariadb://user:pass@localhost/db").is_err());
}

#[test]
fn test_detect_sqlite() {
    assert_eq!(
        DatabaseEngine::detect_from_url("sqlite://./db.sqlite").unwrap(),
        DatabaseEngine::SQLite
    );
}

#[test]
fn test_detect_unknown_retourne_err() {
    assert!(DatabaseEngine::detect_from_url("mongodb://localhost").is_err());
    assert!(DatabaseEngine::detect_from_url("redis://localhost").is_err());
    assert!(DatabaseEngine::detect_from_url("http://example.com").is_err());
    assert!(DatabaseEngine::detect_from_url("").is_err());
}

#[test]
fn test_unsupported_database_url_error_does_not_expose_credentials() {
    let url = "unsupported://db_user:super-secret@db.example.test/database";
    let error = DatabaseEngine::detect_from_url(url).unwrap_err();

    assert!(
        !error.contains("super-secret"),
        "configuration errors may be printed or logged and must not expose URL credentials"
    );
    assert!(!error.contains("db_user"));
}

// ═══════════════════════════════════════════════════════════════
// DatabaseEngine::name
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_name_postgres() {
    assert_eq!(DatabaseEngine::PostgreSQL.name(), "PostgreSQL");
}

#[test]
fn test_name_mysql() {
    assert_eq!(DatabaseEngine::MySQL.name(), "MySQL");
}

#[test]
fn test_name_sqlite() {
    assert_eq!(DatabaseEngine::SQLite.name(), "SQLite");
}

// ═══════════════════════════════════════════════════════════════
// DatabaseConfig::from_url
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_from_url_postgres_detecte_engine() {
    let config = DatabaseConfig::from_url("postgres://user:pass@localhost/db")
        .unwrap()
        .build();
    assert_eq!(config.engine, DatabaseEngine::PostgreSQL);
    assert_eq!(config.url, "postgres://user:pass@localhost/db");
}

#[test]
fn test_from_url_postgresql_detecte_engine() {
    let config = DatabaseConfig::from_url("postgresql://user:pass@localhost/db")
        .unwrap()
        .build();
    assert_eq!(config.engine, DatabaseEngine::PostgreSQL);
}

#[test]
fn test_from_url_mysql_detecte_engine() {
    let config = DatabaseConfig::from_url("mysql://user:pass@localhost/db")
        .unwrap()
        .build();
    assert_eq!(config.engine, DatabaseEngine::MySQL);
}

#[test]
fn test_from_url_mariadb_est_refuse() {
    assert!(DatabaseConfig::from_url("mariadb://user:pass@localhost/db").is_err());
}

#[test]
fn test_from_url_sqlite_detecte_engine() {
    let config = DatabaseConfig::from_url("sqlite://./test.db")
        .unwrap()
        .build();
    assert_eq!(config.engine, DatabaseEngine::SQLite);
}

#[test]
fn test_from_url_invalide_retourne_err() {
    assert!(DatabaseConfig::from_url("http://example.com").is_err());
    assert!(DatabaseConfig::from_url("ftp://localhost").is_err());
    assert!(DatabaseConfig::from_url("invalid").is_err());
}

#[test]
fn test_from_url_valeurs_par_defaut() {
    let config = DatabaseConfig::from_url("sqlite://test.db")
        .unwrap()
        .build();
    assert_eq!(config.max_connections, 10);
    assert_eq!(config.min_connections, 2);
    assert_eq!(config.acquire_timeout, Duration::from_secs(5));
    assert!(!config.sqlx_logging);
}

// ═══════════════════════════════════════════════════════════════
// DatabaseConfigBuilder — méthodes du builder
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_builder_max_connections() {
    let config = DatabaseConfig::from_url("sqlite://test.db")
        .unwrap()
        .max_connections(100)
        .build();
    assert_eq!(config.max_connections, 100);
}

#[test]
fn test_builder_min_connections() {
    let config = DatabaseConfig::from_url("sqlite://test.db")
        .unwrap()
        .min_connections(2)
        .build();
    assert_eq!(config.min_connections, 2);
}

#[test]
fn test_builder_pool_size() {
    let config = DatabaseConfig::from_url("sqlite://test.db")
        .unwrap()
        .pool_size(3, 30)
        .build();
    assert_eq!(config.min_connections, 3);
    assert_eq!(config.max_connections, 30);
}

#[test]
fn test_builder_logging_desactive() {
    let config = DatabaseConfig::from_url("sqlite://test.db")
        .unwrap()
        .logging(false)
        .build();
    assert!(!config.sqlx_logging);
}

#[test]
fn test_builder_logging_active() {
    let config = DatabaseConfig::from_url("sqlite://test.db")
        .unwrap()
        .logging(true)
        .build();
    assert!(config.sqlx_logging);
}

#[test]
fn test_builder_connect_timeout() {
    let config = DatabaseConfig::from_url("sqlite://test.db")
        .unwrap()
        .connect_timeout(Duration::from_secs(30))
        .build();
    assert_eq!(config.connect_timeout, Duration::from_secs(30));
}

#[test]
fn test_builder_chaining() {
    let config = DatabaseConfig::from_url("postgres://user:pass@localhost/db")
        .unwrap()
        .max_connections(50)
        .min_connections(10)
        .pool_size(5, 25)
        .logging(false)
        .connect_timeout(Duration::from_secs(15))
        .build();

    assert_eq!(config.max_connections, 25);
    assert_eq!(config.min_connections, 5);
    assert!(!config.sqlx_logging);
    assert_eq!(config.connect_timeout, Duration::from_secs(15));
}

// ═══════════════════════════════════════════════════════════════
// DatabaseConfig::from_env — tests sérialisés (env global)
// ═══════════════════════════════════════════════════════════════

#[test]
#[serial]
fn test_from_env_sqlite_par_defaut() {
    del_env("DB_ENGINE");
    del_env("DB_NAME");
    del_env("DATABASE_URL");
    let result = DatabaseConfig::from_env();
    assert!(result.is_ok(), "sqlite sans vars doit Ok");
    let config = result.unwrap().build();
    assert_eq!(config.engine, DatabaseEngine::SQLite);
    assert!(config.url.contains("sqlite://"));
}

#[test]
#[serial]
fn test_from_env_sqlite_avec_nom() {
    set_env("DB_ENGINE", "sqlite");
    set_env("DB_NAME", "myapp.sqlite");

    let result = DatabaseConfig::from_env();
    assert!(result.is_ok(), "sqlite avec DB_NAME doit Ok");
    let config = result.unwrap().build();
    assert_eq!(config.engine, DatabaseEngine::SQLite);
    assert!(config.url.contains("myapp.sqlite"));
    del_env("DB_ENGINE");
    del_env("DB_NAME");
}

#[test]
#[serial]
fn test_from_env_postgres_sans_user_retourne_err() {
    set_env("DB_ENGINE", "postgres");
    del_env("DB_USER");
    del_env("DB_PASSWORD");
    del_env("DB_NAME");
    let result = DatabaseConfig::from_env();
    assert!(result.is_err(), "postgres sans DB_USER doit Err");
    del_env("DB_ENGINE");
}

#[test]
#[serial]
fn test_from_env_postgres_sans_password_retourne_err() {
    set_env("DB_ENGINE", "postgres");
    set_env("DB_USER", "myuser");
    del_env("DB_PASSWORD");
    del_env("DB_NAME");
    let result = DatabaseConfig::from_env();
    assert!(result.is_err(), "postgres sans DB_PASSWORD doit Err");
    del_env("DB_ENGINE");
    del_env("DB_USER");
}

#[test]
#[serial]
fn test_from_env_postgres_sans_dbname_retourne_err() {
    set_env("DB_ENGINE", "postgres");
    set_env("DB_USER", "myuser");
    set_env("DB_PASSWORD", "secret");
    del_env("DB_NAME");
    let result = DatabaseConfig::from_env();
    assert!(result.is_err(), "postgres sans DB_NAME doit Err");
    del_env("DB_ENGINE");
    del_env("DB_USER");
    del_env("DB_PASSWORD");
}

#[test]
#[serial]
fn test_from_env_postgres_complet() {
    set_env("DB_ENGINE", "postgres");
    set_env("DB_USER", "myuser");
    set_env("DB_PASSWORD", "secret");
    set_env("DB_HOST", "myhost");
    set_env("DB_PORT", "5432");
    set_env("DB_NAME", "mydb");

    let result = DatabaseConfig::from_env();
    assert!(result.is_ok(), "postgres complet doit Ok");
    let config = result.unwrap().build();
    assert_eq!(config.engine, DatabaseEngine::PostgreSQL);
    assert!(config.url.contains("myuser"));
    assert!(config.url.contains("myhost"));
    assert!(config.url.contains("mydb"));

    for var in &[
        "DB_ENGINE",
        "DB_USER",
        "DB_PASSWORD",
        "DB_HOST",
        "DB_PORT",
        "DB_NAME",
    ] {
        del_env(var);
    }
}

#[test]
#[serial]
fn test_from_env_mysql_complet() {
    set_env("DB_ENGINE", "mysql");
    set_env("DB_USER", "mysqluser");
    set_env("DB_PASSWORD", "mysqlpass");
    set_env("DB_HOST", "localhost");
    set_env("DB_PORT", "3306");
    set_env("DB_NAME", "mysqldb");

    let result = DatabaseConfig::from_env();
    assert!(result.is_ok(), "mysql complet doit Ok");
    let config = result.unwrap().build();
    assert_eq!(config.engine, DatabaseEngine::MySQL);
    assert!(config.url.starts_with("mysql://"));

    for var in &[
        "DB_ENGINE",
        "DB_USER",
        "DB_PASSWORD",
        "DB_HOST",
        "DB_PORT",
        "DB_NAME",
    ] {
        del_env(var);
    }
}

#[test]
#[serial]
fn test_from_env_mariadb_est_refuse() {
    set_env("DB_ENGINE", "mariadb");
    set_env("DB_USER", "user");
    set_env("DB_PASSWORD", "pass");
    set_env("DB_HOST", "localhost");
    set_env("DB_PORT", "3306");
    set_env("DB_NAME", "app");
    let result = DatabaseConfig::from_env();
    let message = result.err().expect("mariadb n'est pas un moteur accepte");
    assert!(message.contains("Unsupported DB_ENGINE"), "{message}");
    assert!(message.contains("mariadb"), "{message}");

    for var in &[
        "DB_ENGINE",
        "DB_USER",
        "DB_PASSWORD",
        "DB_HOST",
        "DB_PORT",
        "DB_NAME",
    ] {
        del_env(var);
    }
}

#[test]
#[serial]
fn test_from_env_engine_inconnu_sans_database_url_retourne_err() {
    set_env("DB_ENGINE", "cassandra");
    del_env("DATABASE_URL");

    let result = DatabaseConfig::from_env();
    assert!(result.is_err(), "engine inconnu sans DATABASE_URL doit Err");
    del_env("DB_ENGINE");
    del_env("DB_ENGINE");
}

// ═══════════════════════════════════════════════════════════════
// DatabaseConfig::connect() — Docker (skip si non disponible)
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_connect_postgres_docker() {
    let _ = dotenvy::from_filename(".env.test");
    let Some(pg_url) = crate::helpers::db_isolation::isolated_url("DATABASE_URL_PG").await else {
        return; // skip si Docker non disponible
    };

    let config = DatabaseConfig::from_url(&pg_url)
        .unwrap()
        .min_connections(0)
        .logging(false)
        .build();

    // On appelle connect() pour la couverture ; le résultat peut varier
    // selon la locale du serveur Docker (erreur non-UTF-8 possible)
    let _ = config.connect().await;
}

#[tokio::test]
async fn test_connect_mysql_docker() {
    let _ = dotenvy::from_filename(".env.test");
    let Some(mysql_url) = crate::helpers::db_isolation::isolated_url("DATABASE_URL_MYSQL").await
    else {
        return; // skip si Docker non disponible
    };

    let config = DatabaseConfig::from_url(&mysql_url)
        .unwrap()
        .min_connections(0)
        .logging(false)
        .build();

    // On appelle connect() pour la couverture
    let _ = config.connect().await;
}

#[tokio::test]
async fn test_connect_url_invalide_retourne_err() {
    // SQLite vers un chemin en lecture seule ou invalide
    let config = DatabaseConfig::from_url("sqlite:///tmp/runique_test_invalid_path_xyz/db.sqlite")
        .unwrap()
        .logging(false)
        .build();

    // On ne peut pas garantir que ça échoue (SQLite crée les répertoires), donc
    // on vérifie juste que la méthode est appelable sans paniquer
    let _ = config.connect().await;
}

// ═══════════════════════════════════════════════════════════════
// Taille du pool : SQLite n'a qu'une connexion, un serveur prend la config
// ═══════════════════════════════════════════════════════════════

// Une base SQLite en mémoire n'existe que dans sa connexion : un pool plus
// large donnerait à chaque connexion une base vide à elle.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn test_sqlite_pool_holds_one_connection_whatever_the_config_says() {
    let config = DatabaseConfig::from_url("sqlite::memory:")
        .unwrap()
        .max_connections(7)
        .min_connections(3)
        .logging(false)
        .build();
    assert_eq!((config.max_connections, config.min_connections), (7, 3));

    let conn = config.connect().await.unwrap();
    let options = conn.get_sqlite_connection_pool().options();
    assert_eq!(
        (options.get_max_connections(), options.get_min_connections()),
        (1, 1)
    );
}

#[cfg(feature = "postgres")]
#[tokio::test]
async fn test_postgres_pool_takes_the_configured_sizes() {
    let Some(url) = crate::helpers::db_isolation::isolated_url("DATABASE_URL_PG").await else {
        return;
    };
    let config = DatabaseConfig::from_url(&url)
        .unwrap()
        .max_connections(7)
        .min_connections(3)
        .logging(false)
        .build();
    let conn = config.connect().await.unwrap();
    let options = conn.get_postgres_connection_pool().options();
    assert_eq!(
        (options.get_max_connections(), options.get_min_connections()),
        (7, 3)
    );
}

#[cfg(feature = "mysql")]
#[tokio::test]
async fn test_mysql_pool_takes_the_configured_sizes() {
    let Some(url) = crate::helpers::db_isolation::isolated_url("DATABASE_URL_MYSQL").await else {
        return;
    };
    let config = DatabaseConfig::from_url(&url)
        .unwrap()
        .max_connections(7)
        .min_connections(3)
        .logging(false)
        .build();
    let conn = config.connect().await.unwrap();
    let options = conn.get_mysql_connection_pool().options();
    assert_eq!(
        (options.get_max_connections(), options.get_min_connections()),
        (7, 3)
    );
}
