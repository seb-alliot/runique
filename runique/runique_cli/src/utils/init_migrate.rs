//! The project's `migration` crate, written by `runique new`: no command
//! writes it any more, the master refuses a project without it. Runique writes it itself rather
//! than `sea-orm-cli migrate init`, whose template pins neither the SeaORM
//! version runique is built with nor any database driver, and lacks runique.
use std::path::{Path, PathBuf};

use crate::db::engine::DatabaseEngine;

/// The exact SeaORM requirement runique is built with, read from its manifest
/// by `build.rs`.
pub(crate) const SEA_ORM_REQ: &str = crate::versions::SEA_ORM_REQ;
pub(crate) const SEA_ORM_MIGRATION_REQ: &str = crate::versions::SEA_ORM_MIGRATION_REQ;

/// A database engine as a runique feature and the sqlx driver of
/// `sea-orm-migration` that goes with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Engine {
    Sqlite,
    Postgres,
    Mysql,
}

impl From<DatabaseEngine> for Engine {
    fn from(engine: DatabaseEngine) -> Self {
        match engine {
            DatabaseEngine::SQLite => Self::Sqlite,
            DatabaseEngine::PostgreSQL => Self::Postgres,
            DatabaseEngine::MySQL => Self::Mysql,
        }
    }
}

impl Engine {
    const ALL: [Self; 3] = [Self::Sqlite, Self::Postgres, Self::Mysql];

    /// The engines among `features`, by their whole name, in their order.
    pub(crate) fn engines_of(features: &[String]) -> Vec<String> {
        features
            .iter()
            .filter(|feature| Self::ALL.iter().any(|engine| engine.feature() == *feature))
            .cloned()
            .collect()
    }

    /// True when `features` turn this engine on.
    pub(crate) fn is_in(self, features: &[String]) -> bool {
        features.iter().any(|feature| feature == self.feature())
    }

    /// The Cargo feature that turns this engine on (`sqlite`, `postgres` or
    /// `mysql`).
    pub(crate) fn feature(self) -> &'static str {
        match self {
            Self::Sqlite => "sqlite",
            Self::Postgres => "postgres",
            Self::Mysql => "mysql",
        }
    }

    fn sqlx_feature(self) -> &'static str {
        match self {
            Self::Sqlite => "sqlx-sqlite",
            Self::Postgres => "sqlx-postgres",
            Self::Mysql => "sqlx-mysql",
        }
    }
}

/// `Cargo.toml`, `src/main.rs` and `src/lib.rs` of the crate under
/// `migration_dir`, as (path, content). The `lib.rs` holds the framework's
/// migrations only, exactly what `makemigrations` would write for a project
/// without a model of its own.
pub(crate) fn files(
    migration_dir: &Path,
    engine: Engine,
    runique_version: &str,
) -> Vec<(PathBuf, Vec<u8>)> {
    let cargo = include_str!("starter/migration_cargo")
        .replace("{{RUNIQUE_VERSION}}", runique_version)
        .replace("{{CLI_VERSION}}", env!("CARGO_PKG_VERSION"))
        .replace("{{DB_FEATURE}}", engine.feature())
        .replace("{{SEA_ORM_MIGRATION_REQ}}", SEA_ORM_MIGRATION_REQ)
        .replace("{{SQLX_FEATURE}}", engine.sqlx_feature());
    vec![
        (migration_dir.join("Cargo.toml"), cargo.into_bytes()),
        (
            migration_dir.join("src/main.rs"),
            include_bytes!("starter/migration_main.rs").to_vec(),
        ),
        (
            migration_dir.join("src/lib.rs"),
            crate::migration::initial_lib().into_bytes(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn names(features: &[&str]) -> Vec<String> {
        features.iter().map(|feature| feature.to_string()).collect()
    }

    #[test]
    fn only_the_engines_are_kept_by_their_whole_name() {
        let of = |features: &[&str]| Engine::engines_of(&names(features));
        assert_eq!(of(&["orm", "postgres", "big-pk"]), ["postgres"]);
        assert_eq!(
            of(&["all-databases", "sqlite", "postgres", "mysql"]),
            ["sqlite", "postgres", "mysql"]
        );
        assert!(of(&["sqlite-extra", "postgresql", "admin"]).is_empty());
        assert!(of(&[]).is_empty());
    }

    #[test]
    fn an_engine_is_in_the_features_that_name_it_whole() {
        assert!(Engine::Postgres.is_in(&names(&["orm", "postgres"])));
        assert!(!Engine::Postgres.is_in(&names(&["postgresql", "mysql"])));
        assert!(!Engine::Sqlite.is_in(&[]));
    }

    #[test]
    fn the_requirements_come_from_the_manifest() {
        assert!(SEA_ORM_REQ.starts_with('='), "{SEA_ORM_REQ}");
        assert!(
            SEA_ORM_MIGRATION_REQ.starts_with('='),
            "{SEA_ORM_MIGRATION_REQ}"
        );
    }

    #[test]
    fn the_crate_pins_runique_s_versions_and_the_engine_s_driver() {
        let dir = Path::new("migration");
        let written = files(dir, Engine::Postgres, "9.8.7");
        let file = |name: &str| {
            let (_, content) = written
                .iter()
                .find(|(path, _)| *path == dir.join(name))
                .unwrap_or_else(|| panic!("no {name}"));
            String::from_utf8(content.clone()).unwrap()
        };
        let cargo = file("Cargo.toml");
        assert!(!cargo.contains("{{"), "{cargo}");
        assert!(cargo.contains(r#"runique = { version = "9.8.7", features = ["postgres"] }"#));
        assert!(cargo.contains(&format!(r#"version = "{SEA_ORM_MIGRATION_REQ}""#)));
        assert!(cargo.contains(r#""sqlx-postgres""#));
        let lib = file("src/lib.rs");
        assert!(
            lib.contains("migrations_table::EihwazUsersMigration"),
            "{lib}"
        );
    }

    // The crate's `main.rs` gives `run_cli` the project's migrator inside
    // Runique's: without it, a launch that fails stays half applied.
    #[test]
    fn the_crate_runs_its_migrator_through_runique_s() {
        let dir = Path::new("migration");
        let (_, main) = files(dir, Engine::Sqlite, "9.8.7")
            .into_iter()
            .find(|(path, _)| *path == dir.join("src/main.rs"))
            .expect("a main.rs");
        let main = String::from_utf8(main).unwrap();
        assert!(
            main.contains(
                "cli::run_cli(runique_cli::migration::runtime::RuniqueMigrator(migration::Migrator))"
            ),
            "{main}"
        );
    }

    /// The docs' table of versions, and their Cargo.toml examples, follow the
    /// manifest: a SeaORM bump without them would tell users a version Cargo
    /// then refuses.
    #[test]
    fn the_docs_give_the_sea_orm_version_runique_is_built_with() {
        // One column in the docs for both crates.
        assert_eq!(SEA_ORM_REQ, SEA_ORM_MIGRATION_REQ);
        let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
        let row = format!("| {} | `{SEA_ORM_REQ}` |", crate::versions::VERSION);
        let snippet = format!(r#"sea-orm = "{SEA_ORM_REQ}""#);
        for (page, expected) in [
            ("fr/installation/base-de-donnees/base-de-donnees.md", &row),
            ("en/installation/database/database.md", &row),
            (
                "fr/installation/troubleshooting/troubleshooting.md",
                &snippet,
            ),
            (
                "en/installation/troubleshooting/troubleshooting.md",
                &snippet,
            ),
        ] {
            let text = fs::read_to_string(docs.join(page)).unwrap();
            assert!(
                text.contains(expected.as_str()),
                "{page}: `{expected}` missing"
            );
        }
    }

    // Each engine gets the runique feature of its own name, and its driver.
    #[test]
    fn each_engine_of_the_app_has_its_feature_and_its_driver() {
        for (engine, feature, driver) in [
            (DatabaseEngine::SQLite, "sqlite", "sqlx-sqlite"),
            (DatabaseEngine::PostgreSQL, "postgres", "sqlx-postgres"),
            (DatabaseEngine::MySQL, "mysql", "sqlx-mysql"),
        ] {
            let engine = Engine::from(engine);
            assert_eq!((engine.feature(), engine.sqlx_feature()), (feature, driver));
        }
    }
}
