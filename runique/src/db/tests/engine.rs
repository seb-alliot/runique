// Each test is compiled only for some features: the import lives in them.

#[cfg(not(feature = "postgres"))]
#[test]
fn a_missing_driver_names_the_real_version_and_both_fixes() {
    use super::*;
    let msg = verify_database_driver(&DatabaseEngine::PostgreSQL).unwrap_err();
    assert!(msg.contains(env!("CARGO_PKG_VERSION")), "{msg}");
    assert!(msg.contains(r#"features = ["postgres"]"#), "{msg}");
    assert!(
        msg.contains("cargo install runique-cli --features postgres --locked --force"),
        "{msg}"
    );
    // The other way out: `.env` pointing at the engine this build has.
    assert!(msg.contains(&format!("'{}'", compiled_engines())), "{msg}");
    assert!(
        msg.contains("DB_ENGINE") && msg.contains("DATABASE_URL"),
        "{msg}"
    );
}

#[cfg(not(feature = "mysql"))]
#[test]
fn a_missing_mysql_driver_names_its_feature_and_both_fixes() {
    use super::*;
    let msg = verify_database_driver(&DatabaseEngine::MySQL).unwrap_err();
    assert!(msg.contains("MySQL"), "{msg}");
    assert!(msg.contains(env!("CARGO_PKG_VERSION")), "{msg}");
    assert!(msg.contains(r#"features = ["mysql"]"#), "{msg}");
    assert!(
        msg.contains("cargo install runique-cli --features mysql --locked --force"),
        "{msg}"
    );
    assert!(msg.contains(&format!("'{}'", compiled_engines())), "{msg}");
}

#[cfg(not(feature = "sqlite"))]
#[test]
fn a_missing_sqlite_driver_names_its_feature_and_both_fixes() {
    use super::*;
    let msg = verify_database_driver(&DatabaseEngine::SQLite).unwrap_err();
    assert!(msg.contains("SQLite"), "{msg}");
    assert!(msg.contains(env!("CARGO_PKG_VERSION")), "{msg}");
    assert!(msg.contains(r#"features = ["sqlite"]"#), "{msg}");
    assert!(
        msg.contains("cargo install runique-cli --features sqlite --locked --force"),
        "{msg}"
    );
    assert!(msg.contains(&format!("'{}'", compiled_engines())), "{msg}");
}

// The engine the message talks about is the one asked for, not the one
// the build lacks first.
#[cfg(not(all(feature = "postgres", feature = "mysql", feature = "sqlite")))]
#[test]
fn the_refusal_names_the_engine_it_was_asked_for() {
    use super::*;
    let msg = driver_not_enabled(&DatabaseEngine::MySQL, "mysql");
    assert!(msg.contains("MySQL"), "{msg}");
    assert!(msg.contains("mysql"), "{msg}");
    assert!(!msg.contains("PostgreSQL"), "{msg}");
    assert!(msg.contains(env!("CARGO_PKG_VERSION")), "{msg}");
}

// Exactly the engines this build has, and "none" for a build with no engine.
#[cfg(not(all(feature = "postgres", feature = "mysql", feature = "sqlite")))]
#[test]
fn the_compiled_engines_are_exactly_those_of_the_build() {
    use super::*;
    let listed = compiled_engines();
    let expected = [
        (cfg!(feature = "postgres"), "postgres"),
        (cfg!(feature = "mysql"), "mysql"),
        (cfg!(feature = "sqlite"), "sqlite"),
    ];
    if expected.iter().all(|(on, _)| !on) {
        assert_eq!(listed, "none");
        return;
    }
    let names: Vec<&str> = listed.split(", ").collect();
    for (on, name) in expected {
        assert_eq!(names.contains(&name), on, "{name} in {listed:?}");
    }
    assert_eq!(
        names.len(),
        expected.iter().filter(|(on, _)| *on).count(),
        "{listed:?}"
    );
}

#[cfg(feature = "sqlite")]
#[test]
fn a_compiled_driver_passes() {
    use super::*;
    assert!(verify_database_driver(&DatabaseEngine::SQLite).is_ok());
}

#[cfg(feature = "postgres")]
#[test]
fn a_compiled_postgres_driver_passes() {
    use super::*;
    assert!(verify_database_driver(&DatabaseEngine::PostgreSQL).is_ok());
}

#[cfg(feature = "mysql")]
#[test]
fn a_compiled_mysql_driver_passes() {
    use super::*;
    assert!(verify_database_driver(&DatabaseEngine::MySQL).is_ok());
}

#[test]
fn a_keyword_names_its_engine_whatever_its_case() {
    use super::DatabaseEngine;
    for (keyword, engine) in [
        ("sqlite", DatabaseEngine::SQLite),
        ("postgres", DatabaseEngine::PostgreSQL),
        ("postgresql", DatabaseEngine::PostgreSQL),
        ("mysql", DatabaseEngine::MySQL),
        ("  PostgreSQL\t", DatabaseEngine::PostgreSQL),
        ("SQLite", DatabaseEngine::SQLite),
    ] {
        assert_eq!(
            DatabaseEngine::from_keyword(keyword),
            Some(engine),
            "{keyword:?}"
        );
    }
    for unknown in [
        "",
        "oracle",
        "mariadb",
        "postgres://localhost/app",
        "my sql",
    ] {
        assert_eq!(DatabaseEngine::from_keyword(unknown), None, "{unknown:?}");
    }
}

#[test]
fn the_database_url_decides_before_the_keyword() {
    use super::DatabaseEngine;
    let engine_of = |vars: &[(&str, &str)]| {
        DatabaseEngine::from_lookup(|key| {
            vars.iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| value.to_string())
        })
    };

    assert_eq!(engine_of(&[]), None);
    assert_eq!(
        engine_of(&[("DB_ENGINE", "mysql")]),
        Some(DatabaseEngine::MySQL)
    );
    assert_eq!(
        engine_of(&[("DATABASE_URL", "sqlite://data.db")]),
        Some(DatabaseEngine::SQLite)
    );
    assert_eq!(
        engine_of(&[
            ("DB_ENGINE", "sqlite"),
            ("DATABASE_URL", "postgres://localhost/app"),
        ]),
        Some(DatabaseEngine::PostgreSQL)
    );
    // An address whose start names no engine leaves the choice to the key.
    assert_eq!(
        engine_of(&[
            ("DB_ENGINE", "postgres"),
            ("DATABASE_URL", "oracle://localhost/app"),
        ]),
        Some(DatabaseEngine::PostgreSQL)
    );
    assert_eq!(
        engine_of(&[("DB_ENGINE", "mysql"), ("DATABASE_URL", "")]),
        Some(DatabaseEngine::MySQL)
    );
    assert_eq!(
        engine_of(&[("DATABASE_URL", "oracle://localhost/app")]),
        None
    );
}

// A URL made of an engine's scheme is read back as that engine: the two
// can't drift apart.
#[test]
fn each_engine_reads_back_from_its_own_scheme() {
    use super::DatabaseEngine;
    for (engine, scheme, port) in [
        (DatabaseEngine::PostgreSQL, "postgres", Some("5432")),
        (DatabaseEngine::MySQL, "mysql", Some("3306")),
        (DatabaseEngine::SQLite, "sqlite", None),
    ] {
        assert_eq!(engine.scheme(), scheme);
        assert_eq!(engine.default_port(), port);
        assert_eq!(
            DatabaseEngine::detect_from_url(&format!("{scheme}://app")),
            Ok(engine)
        );
    }
}

#[test]
fn sqlite_is_read_with_or_without_slashes() {
    use super::DatabaseEngine;
    for url in ["sqlite::memory:", "sqlite:app.db", "sqlite://app.db"] {
        assert_eq!(
            DatabaseEngine::detect_from_url(url),
            Ok(DatabaseEngine::SQLite),
            "{url}"
        );
    }
    for url in ["sqlite", "sqlitex://app.db", "file:app.db"] {
        assert!(DatabaseEngine::detect_from_url(url).is_err(), "{url}");
    }
}
