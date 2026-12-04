use anyhow::Result;

use crate::db::DatabaseConfig;

/// The configuration of the project's database, by the app's own rule
/// ([`DatabaseConfig`]); an error when what the project sets is not enough.
pub(in crate::master) fn configuration(
    get: impl Fn(&str) -> Option<String>,
) -> Result<DatabaseConfig> {
    let mut config = DatabaseConfig::from_lookup(get)
        .map_err(anyhow::Error::msg)?
        .build();
    // A command only ever needs one connection.
    config.pool(1, 1);
    Ok(config)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    /// The address `configuration` retains for a project's environment.
    fn url_for(vars: &[(&str, &str)]) -> Result<Option<String>> {
        configuration(|key| {
            vars.iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| value.to_string())
        })
        .map(|config| Some(config.url))
    }

    // The project says where its database is: that address comes first, the
    // keys only stand by.
    #[test]
    fn a_database_url_the_project_sets_comes_first() {
        let set = url_for(&[
            ("DATABASE_URL", "postgres://app:secret@db.local/shop"),
            ("DB_ENGINE", "sqlite"),
        ]);
        assert_eq!(
            set.unwrap().as_deref(),
            Some("postgres://app:secret@db.local/shop")
        );
    }

    // Configured the other way the app accepts, by its parts: the crate gets
    // the URL the app itself would connect to.
    #[test]
    fn a_database_set_by_its_parts_gets_the_url_the_app_builds() {
        let parts = [
            ("DB_ENGINE", "Postgres"),
            ("DB_USER", "app"),
            ("DB_PASSWORD", "secret"),
            ("DB_NAME", "shop"),
        ];
        assert_eq!(
            url_for(&parts).unwrap().as_deref(),
            Some("postgres://app:secret@localhost:5432/shop")
        );
        assert_eq!(
            url_for(&[
                ("DB_ENGINE", "mysql"),
                ("DB_USER", "app"),
                ("DB_PASSWORD", "secret"),
                ("DB_HOST", "db.local"),
                ("DB_PORT", "3307"),
                ("DB_NAME", "shop"),
            ])
            .unwrap()
            .as_deref(),
            Some("mysql://app:secret@db.local:3307/shop")
        );
        assert_eq!(
            url_for(&parts).unwrap(),
            Some(
                DatabaseConfig::from_lookup(|key| {
                    parts
                        .iter()
                        .find(|(name, _)| *name == key)
                        .map(|(_, value)| value.to_string())
                })
                .unwrap()
                .build()
                .url
            ),
            "the very URL of the app"
        );
    }

    // Nothing set: SQLite and its default file, as for the app.
    #[test]
    fn a_project_that_sets_nothing_gets_the_default_sqlite_file() {
        assert_eq!(
            url_for(&[]).unwrap().as_deref(),
            Some("sqlite://local_base.sqlite?mode=rwc")
        );
        assert_eq!(
            url_for(&[("DB_ENGINE", "sqlite"), ("DB_NAME", "data.db")])
                .unwrap()
                .as_deref(),
            Some("sqlite://data.db?mode=rwc")
        );
    }

    // Parts that are not enough to connect: the command stops on the app's
    // own message, which names what is missing and never the password.
    #[test]
    fn parts_that_are_not_enough_stop_the_command() {
        let missing_user = url_for(&[("DB_ENGINE", "postgres"), ("DB_PASSWORD", "secret")])
            .unwrap_err()
            .to_string();
        assert!(missing_user.contains("DB_USER"), "{missing_user}");
        assert!(!missing_user.contains("secret"), "{missing_user}");

        let unknown = url_for(&[("DB_ENGINE", "oracle")]).unwrap_err().to_string();
        assert!(unknown.contains("oracle"), "{unknown}");
    }

    fn lookup(vars: &[(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        let vars: HashMap<&str, &str> = vars.iter().copied().collect();
        move |key| vars.get(key).map(|v| v.to_string())
    }

    #[test]
    fn the_url_is_rebuilt_from_the_separate_keys() {
        let config = configuration(lookup(&[
            ("DB_ENGINE", "postgres"),
            ("DB_USER", "bob"),
            ("DB_PASSWORD", "secret"),
            ("DB_HOST", "127.0.0.1"),
            ("DB_PORT", "5433"),
            ("DB_NAME", "app"),
        ]))
        .unwrap();
        assert_eq!(config.url, "postgres://bob:secret@127.0.0.1:5433/app");
        assert_eq!((config.min_connections, config.max_connections), (1, 1));
    }

    #[test]
    fn database_url_is_taken_as_is() {
        let config = configuration(lookup(&[
            ("DATABASE_URL", "sqlite://direct.db"),
            ("DB_ENGINE", "postgres"),
        ]))
        .unwrap();
        assert_eq!(config.url, "sqlite://direct.db");
    }

    #[test]
    fn a_missing_key_is_an_error_not_a_panic() {
        let err = configuration(lookup(&[
            ("DB_ENGINE", "postgres"),
            ("DB_USER", "bob"),
            ("DB_PASSWORD", "secret"),
        ]))
        .unwrap_err();
        assert!(err.to_string().contains("DB_NAME"), "{err}");
    }
}
