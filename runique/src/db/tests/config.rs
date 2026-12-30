use super::*;
use sea_orm::RuntimeErr;

#[cfg(feature = "sqlite")]
use crate::db::url::sqlite_file_address;

#[test]
fn test_redact_url_hides_the_password_in_a_connection_error() {
    let url = "postgresql://postgres:secret123@localhost:5432/db";
    let err = DbErr::Conn(RuntimeErr::Internal(format!(
        "The connection string '{url}' has no supporting driver."
    )));
    let shown = redact_url(err, url).to_string();
    assert!(!shown.contains("secret123"), "{shown}");
    assert!(
        shown.contains("postgresql://postgres:****@localhost:5432/db"),
        "{shown}"
    );
}

#[test]
fn test_redact_url_leaves_other_errors_alone() {
    let err = DbErr::Conn(RuntimeErr::Internal("timeout".to_string()));
    assert_eq!(
        redact_url(err, "postgres://u:p@h/db").to_string(),
        "Connection Error: timeout"
    );
}

#[test]
fn test_mask_password() {
    let url = "postgres://myuser:secret123@localhost:5432/mydb";
    let masked = mask_password(url);
    assert_eq!(masked, "postgres://myuser:****@localhost:5432/mydb");
}

#[test]
fn test_mask_password_no_password() {
    let url = "sqlite://local.db";
    let masked = mask_password(url);
    assert_eq!(masked, "sqlite://local.db");
}

#[test]
fn test_mask_password_with_at_in_password() {
    let url = "postgres://myuser:p@ss@localhost:5432/mydb";
    let masked = mask_password(url);
    assert_eq!(masked, "postgres://myuser:****@localhost:5432/mydb");
}

#[test]
fn test_mask_password_in_query_parameter() {
    let masked =
        mask_password("postgres://db.example.com/app?user=bob&password=hunter2&sslmode=require");
    assert!(!masked.contains("hunter2"), "{masked}");
    assert!(masked.contains("password=****"));
    assert!(masked.contains("sslmode=require"));
}

#[test]
fn test_mask_password_in_both_places() {
    let masked = mask_password("mysql://bob:secret1@db:3306/app?PWD=secret2");
    assert!(
        !masked.contains("secret1") && !masked.contains("secret2"),
        "{masked}"
    );
}

#[test]
fn test_debug_masks_password() {
    let config = DatabaseConfig::from_url("postgres://myuser:secret123@localhost:5432/mydb")
        .unwrap()
        .build();
    let debug = format!("{config:?}");
    assert!(!debug.contains("secret123"));
    assert!(debug.contains("myuser:****@localhost"));
}

fn name_of(url: &str) -> Option<String> {
    DatabaseConfig::from_url(url)
        .unwrap()
        .build()
        .database_name()
}

#[test]
fn test_database_name_of_a_server_url() {
    assert_eq!(
        name_of("postgres://bob:secret@localhost:5432/shop").as_deref(),
        Some("shop")
    );
    assert_eq!(
        name_of("mysql://bob:secret@db:3306/shop?ssl-mode=required").as_deref(),
        Some("shop")
    );
    assert_eq!(
        name_of("postgres://localhost/shop").as_deref(),
        Some("shop")
    );
}

#[test]
fn test_database_name_absent_from_a_server_url() {
    assert_eq!(name_of("postgres://bob:secret@localhost:5432"), None);
    assert_eq!(name_of("postgres://bob:secret@localhost:5432/"), None);
    assert_eq!(
        name_of("mysql://bob:secret@db:3306/?ssl-mode=required"),
        None
    );
}

#[test]
fn test_database_name_from_the_dbname_parameter_on_postgres_only() {
    assert_eq!(
        name_of("postgres://db.local?user=bob&dbname=shop").as_deref(),
        Some("shop")
    );
    assert_eq!(name_of("postgres://db.local?user=bob&dbname="), None);
    assert_eq!(name_of("mysql://db.local?dbname=shop"), None);
}

#[test]
fn test_database_name_of_sqlite_is_its_file() {
    assert_eq!(
        name_of("sqlite://data.db?mode=rwc").as_deref(),
        Some("data.db")
    );
    assert_eq!(name_of("sqlite://:memory:").as_deref(), Some(":memory:"));
    assert_eq!(name_of("sqlite://"), None);
}

#[test]
fn test_database_name_never_shows_a_secret() {
    // `@` in the password: still read after the last one.
    assert_eq!(
        name_of("postgres://bob:p@ss/word@localhost/shop").as_deref(),
        Some("shop")
    );
    // Raw `?` and `/` in the password: `?` first would show `word`.
    assert_eq!(name_of("postgres://bob:pass/word?x@localhost/shop"), None);
    // `@` and `/` in a query password: `@` first would show `er2`.
    assert_eq!(name_of("postgres://db.local/shop?password=hu@nt/er2"), None);
    for url in [
        "postgres://bob:secret123@localhost/shop",
        "postgres://db.local/shop?user=bob&password=secret123",
        "postgres://bob:secret123@localhost",
    ] {
        let shown = name_of(url).unwrap_or_default();
        assert!(
            !shown.contains("secret123") && !shown.contains("bob"),
            "{shown}"
        );
    }
}

#[test]
fn test_database_name_follows_the_url_built_from_components() {
    let vars: std::collections::HashMap<&str, &str> = [
        ("DB_ENGINE", "postgres"),
        ("DB_USER", "bob"),
        ("DB_PASSWORD", "secret"),
        ("DB_NAME", "app"),
    ]
    .into();
    let config = DatabaseConfig::from_lookup(|key| vars.get(key).map(|v| v.to_string()))
        .unwrap()
        .build();
    assert_eq!(config.database_name().as_deref(), Some("app"));

    // Nothing set: SQLite's default file, the one actually opened.
    let config = DatabaseConfig::from_lookup(|_| None).unwrap().build();
    assert_eq!(config.database_name().as_deref(), Some("local_base.sqlite"));
}

#[test]
fn test_from_lookup_builds_url_from_components() {
    let vars: std::collections::HashMap<&str, &str> = [
        ("DB_ENGINE", "postgres"),
        ("DB_USER", "bob"),
        ("DB_PASSWORD", "secret"),
        ("DB_NAME", "app"),
    ]
    .into();
    let config = DatabaseConfig::from_lookup(|key| vars.get(key).map(|v| v.to_string()))
        .unwrap()
        .build();
    assert_eq!(config.url, "postgres://bob:secret@localhost:5432/app");
}

#[test]
fn test_from_lookup_database_url_wins() {
    let vars: std::collections::HashMap<&str, &str> = [
        ("DATABASE_URL", "sqlite://direct.db"),
        ("DB_ENGINE", "postgres"),
    ]
    .into();
    let config = DatabaseConfig::from_lookup(|key| vars.get(key).map(|v| v.to_string()))
        .unwrap()
        .build();
    assert_eq!(config.url, "sqlite://direct.db");
}

// ── The connection rule: `DATABASE_URL` first, the `DB_*` keys otherwise ──

const SERVER_KEYS: [(&str, &str); 4] = [
    ("DB_ENGINE", "postgres"),
    ("DB_USER", "bob"),
    ("DB_PASSWORD", "secret"),
    ("DB_NAME", "app"),
];
const KEYS_URL: &str = "postgres://bob:secret@localhost:5432/app";
const DEFAULT_URL: &str = "sqlite://local_base.sqlite?mode=rwc";

fn builder(vars: &[(&str, &str)]) -> Result<DatabaseConfigBuilder, String> {
    DatabaseConfig::from_lookup(|key| {
        vars.iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.to_string())
    })
}

fn rule(vars: &[(&str, &str)]) -> Result<DatabaseConfig, String> {
    builder(vars).map(|builder| builder.build())
}

fn with_url<'a>(url: &'a str, keys: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut vars = vec![("DATABASE_URL", url)];
    vars.extend_from_slice(keys);
    vars
}

// SeaORM parses an address as a URL before anything else, and panics on
// one it can't read: a SQLite address is rewritten so that it can, and
// still names the same file once sqlx has decoded it.
#[test]
fn a_sqlite_address_is_rewritten_into_one_that_can_be_read() {
    for (given, written) in [
        ("sqlite::memory:", "sqlite::memory:"),
        ("sqlite://:memory:", "sqlite::memory:"),
        ("sqlite://?mode=memory", "sqlite://?mode=memory"),
        ("sqlite:app.db", "sqlite://app.db"),
        ("sqlite://app.db?mode=rwc", "sqlite://app.db?mode=rwc"),
        ("sqlite://data/app.db", "sqlite://data/app.db"),
        ("sqlite:///abs/app.db", "sqlite:///abs/app.db"),
        (
            "sqlite://my db.sqlite?mode=rwc",
            "sqlite://my%20db.sqlite?mode=rwc",
        ),
        ("sqlite://my%20db.sqlite", "sqlite://my%20db.sqlite"),
        ("sqlite://C:\\data\\app.db", "sqlite://C%3A%5Cdata%5Capp.db"),
        ("sqlite://app[1].db", "sqlite://app%5B1%5D.db"),
        ("sqlite://é.db", "sqlite://%C3%A9.db"),
        ("sqlite://100%25.db", "sqlite://100%25.db"),
    ] {
        let url = DatabaseConfig::from_url(given).unwrap().build().url;
        assert_eq!(url, written, "{given}");
        assert!(url::Url::parse(&url).is_ok(), "{given}: {url}");
        // Written again, it stays as it is.
        let again = DatabaseConfig::from_url(url.clone()).unwrap().build().url;
        assert_eq!(again, url, "{given}");
    }
}

// `DB_NAME` is a file name, not a piece of address: what would be read as
// a parameter stays in the name.
#[test]
fn the_name_of_a_sqlite_file_is_never_read_as_a_parameter() {
    for (name, written) in [
        ("app.db", "sqlite://app.db?mode=rwc"),
        ("my db.sqlite", "sqlite://my%20db.sqlite?mode=rwc"),
        ("app.db?mode=ro", "sqlite://app.db%3Fmode%3Dro?mode=rwc"),
        ("100%25.db", "sqlite://100%2525.db?mode=rwc"),
        (":memory:", "sqlite::memory:?mode=rwc"),
    ] {
        let config = rule(&[("DB_ENGINE", "sqlite"), ("DB_NAME", name)]).unwrap();
        assert_eq!(config.url, written, "{name}");
        assert!(url::Url::parse(&config.url).is_ok(), "{name}");
    }
}

/// The addresses that are complete: tried as they are.
const COMPLETE: [&str; 10] = [
    "postgres://app:secret@db.local:5432/shop",
    "postgres://app:secret@db.local/shop",
    "postgres://app@db.local/shop",
    "postgres://db.local/shop",
    "postgres://db.local?dbname=shop&user=app",
    "mysql://app:secret@db.local/shop",
    "sqlite://data.db",
    "sqlite://data.db?mode=rwc",
    "sqlite::memory:",
    "sqlite://?mode=memory",
];

/// The addresses that are incomplete, and why.
const INCOMPLETE: [(&str, &str); 11] = [
    (
        "mariadb://app:secret@db.local/shop",
        runique_i18n::keys::framework::database::error::REASON_UNKNOWN_START,
    ),
    (
        "app:secret@db.local/shop",
        runique_i18n::keys::framework::database::error::REASON_UNKNOWN_START,
    ),
    (
        "\"postgres://app:secret@db.local/shop\"",
        runique_i18n::keys::framework::database::error::REASON_UNKNOWN_START,
    ),
    (
        "postgres://app:secret@db.local:543a/shop",
        runique_i18n::keys::framework::database::error::REASON_UNREADABLE,
    ),
    // A raw `/` in the password: the host becomes `app`, the port `pa`.
    (
        "postgres://app:pa/ss@db.local/shop",
        runique_i18n::keys::framework::database::error::REASON_UNREADABLE,
    ),
    (
        "postgres://app:secret@db.local",
        runique_i18n::keys::framework::database::error::REASON_NO_DATABASE,
    ),
    (
        "postgres://app:secret@db.local/",
        runique_i18n::keys::framework::database::error::REASON_NO_DATABASE,
    ),
    (
        "postgres://db.local?dbname=",
        runique_i18n::keys::framework::database::error::REASON_NO_DATABASE,
    ),
    // A parameter other than `dbname` names no database.
    (
        "postgres://db.local?user=app",
        runique_i18n::keys::framework::database::error::REASON_NO_DATABASE,
    ),
    // `dbname` is a PostgreSQL parameter only.
    (
        "mysql://db.local?dbname=shop",
        runique_i18n::keys::framework::database::error::REASON_NO_DATABASE,
    ),
    (
        "sqlite://",
        runique_i18n::keys::framework::database::error::REASON_SQLITE_NO_FILE,
    ),
];

// Line 1: a complete address is used as it is. The keys stand by: their
// address when they are enough, the reason when they are not, nothing
// when none is set.
#[test]
fn a_complete_address_is_used_and_the_keys_stand_by() {
    for url in COMPLETE {
        let alone = rule(&with_url(url, &[])).unwrap();
        assert_eq!(alone.url, url);
        assert!(alone.fallback.is_none() && alone.notice.is_none(), "{url}");

        let backed = rule(&with_url(url, &SERVER_KEYS)).unwrap();
        assert_eq!(backed.url, url);
        assert_eq!(backed.fallback.unwrap().unwrap().url, KEYS_URL, "{url}");
        assert!(backed.notice.is_none(), "{url}");

        let partial = rule(&with_url(url, &SERVER_KEYS[..2])).unwrap();
        assert_eq!(partial.url, url);
        let why = partial.fallback.unwrap().unwrap_err();
        assert!(why.contains("DB_PASSWORD"), "{url}: {why}");
    }
}

// Line 2: an incomplete address with keys that are enough: the keys are
// used, and the reason kept for the console. The fallback is the address
// itself, so there is none.
#[test]
fn an_incomplete_address_gives_way_to_keys_that_are_enough() {
    for (url, reason) in INCOMPLETE {
        let config = rule(&with_url(url, &SERVER_KEYS)).unwrap();
        assert_eq!(config.url, KEYS_URL, "{url}");
        assert_eq!(config.notice, Some(Notice::UrlIncomplete(reason)), "{url}");
        assert!(config.fallback.is_none(), "{url}");
    }
    // The developer wrote SQLite in the keys: that is what is used.
    let sqlite = rule(&with_url("postgres://db.local", &[("DB_ENGINE", "sqlite")])).unwrap();
    assert_eq!(sqlite.url, DEFAULT_URL);
}

// Line 3: incomplete, and the keys are not enough: blocked, with the
// reason and what is missing.
#[test]
fn an_incomplete_address_with_partial_keys_is_refused() {
    for (url, reason) in INCOMPLETE {
        let error = rule(&with_url(url, &SERVER_KEYS[..2])).unwrap_err();
        assert!(error.contains(t(reason).as_ref()), "{url}: {error}");
        assert!(error.contains("DB_PASSWORD"), "{url}: {error}");
    }
}

// Lines 4a and 4b: incomplete and no key at all. An address that aimed at
// a server, or named no engine, never ends on SQLite; one that asked for
// SQLite without a file gets the default file, and says so.
#[test]
fn an_incomplete_address_alone_is_refused_unless_it_asked_for_sqlite() {
    for (url, reason) in INCOMPLETE {
        if reason == runique_i18n::keys::framework::database::error::REASON_SQLITE_NO_FILE {
            continue;
        }
        assert_eq!(
            rule(&with_url(url, &[])).unwrap_err(),
            tf(
                runique_i18n::keys::framework::database::error::URL_INCOMPLETE_NO_KEYS,
                &[t(reason)]
            ),
            "{url}"
        );
    }
    for url in ["sqlite://", "sqlite:", "sqlite://?mode=rwc"] {
        let config = rule(&with_url(url, &[])).unwrap();
        assert_eq!(config.url, DEFAULT_URL, "{url}");
        assert_eq!(config.notice, Some(Notice::SqliteDefaultFile), "{url}");
    }
}

// Lines 5 to 7: no address. Keys that are enough build theirs, partial
// ones are refused, and nothing at all is SQLite's default file.
#[test]
fn without_an_address_the_keys_decide() {
    let filled = rule(&SERVER_KEYS).unwrap();
    assert_eq!(filled.url, KEYS_URL);
    assert!(filled.fallback.is_none() && filled.notice.is_none());

    assert!(rule(&SERVER_KEYS[..3]).unwrap_err().contains("DB_NAME"));
    assert!(rule(&SERVER_KEYS[..1]).unwrap_err().contains("DB_USER"));
    assert!(
        rule(&[("DB_ENGINE", "oracle")])
            .unwrap_err()
            .contains("Unsupported DB_ENGINE: oracle")
    );

    let nothing = rule(&[]).unwrap();
    assert_eq!(nothing.url, DEFAULT_URL);
    assert!(nothing.fallback.is_none() && nothing.notice.is_none());
    assert_eq!(
        rule(&[("DB_ENGINE", "sqlite"), ("DB_NAME", "data.db")])
            .unwrap()
            .url,
        "sqlite://data.db?mode=rwc"
    );
}

// Keys without `DB_ENGINE`: no address can be built, and SQLite is not
// taken in its place. Each key counts, and the message names it.
#[test]
fn keys_without_an_engine_are_refused() {
    for key in ["DB_USER", "DB_PASSWORD", "DB_HOST", "DB_PORT", "DB_NAME"] {
        assert_eq!(
            rule(&[(key, "x")]).unwrap_err(),
            tf(
                runique_i18n::keys::framework::database::error::KEYS_WITHOUT_ENGINE,
                &[key]
            ),
            "{key}"
        );
    }
    assert_eq!(
        rule(&[("DB_USER", "bob"), ("DB_NAME", "app")]).unwrap_err(),
        tf(
            runique_i18n::keys::framework::database::error::KEYS_WITHOUT_ENGINE,
            &["DB_USER, DB_NAME"]
        )
    );
    // With a complete address they only make the fallback unusable.
    let config = rule(&with_url("sqlite://data.db", &[("DB_USER", "bob")])).unwrap();
    assert!(config.fallback.unwrap().is_err());
}

// A key set but blank is absent, the address included.
#[test]
fn a_blank_value_is_an_absent_one() {
    assert_eq!(rule(&[("DATABASE_URL", "  ")]).unwrap().url, DEFAULT_URL);
    assert_eq!(
        rule(&[("DATABASE_URL", ""), ("DB_ENGINE", " ")])
            .unwrap()
            .url,
        DEFAULT_URL
    );
    assert_eq!(
        rule(&with_url("", &SERVER_KEYS)).unwrap().url,
        KEYS_URL,
        "a blank address leaves the keys alone, without a notice"
    );
    let mut blank_password = SERVER_KEYS;
    blank_password[2] = ("DB_PASSWORD", "");
    assert!(rule(&blank_password).unwrap_err().contains("DB_PASSWORD"));
    // A blank engine with another key set is still a key without engine.
    assert!(rule(&[("DB_ENGINE", ""), ("DB_NAME", "app")]).is_err());
    // Optional keys left blank take their default.
    let mut blank_host = SERVER_KEYS.to_vec();
    blank_host.extend([("DB_HOST", " "), ("DB_PORT", "")]);
    assert_eq!(rule(&blank_host).unwrap().url, KEYS_URL);
}

// The account written as it is in the `.env` is encoded in the address
// built from the keys, and read back unchanged.
#[test]
fn the_account_of_the_keys_is_encoded() {
    let mut keys = SERVER_KEYS;
    keys[1] = ("DB_USER", "bo b@x");
    keys[2] = ("DB_PASSWORD", "p@ss/w:rd#1?");
    let config = rule(&keys).unwrap();

    assert_eq!(
        config.url,
        "postgres://bo%20b%40x:p%40ss%2Fw%3Ard%231%3F@localhost:5432/app"
    );
    let parsed = url::Url::parse(&config.url).unwrap();
    assert_eq!(parsed.host_str(), Some("localhost"));
    assert_eq!(parsed.path(), "/app");
    assert_eq!(urlencoding::decode(parsed.username()).unwrap(), "bo b@x");
    assert_eq!(
        urlencoding::decode(parsed.password().unwrap()).unwrap(),
        "p@ss/w:rd#1?"
    );
}

// The settings a project sets in its code come after the `.env` was read: the
// fallback connects with them too.
#[test]
fn the_fallback_connects_with_the_settings_of_the_builder() {
    let mut vars = with_url("postgres://app:secret@db.local/shop", &SERVER_KEYS);
    vars.extend([("DB_MAX_CONNECTIONS", "7"), ("DB_IDLE_TIMEOUT", "9")]);
    let mut config = builder(&vars)
        .unwrap()
        .pool_size(3, 50)
        .connect_timeout(Duration::from_secs(4))
        .logging(true)
        .build();
    let keys = config.fallback.clone().unwrap().unwrap();
    let backup = config.at(&keys);
    assert_eq!(backup.url, KEYS_URL);
    assert_eq!((backup.min_connections, backup.max_connections), (3, 50));
    assert_eq!(backup.connect_timeout, Duration::from_secs(4));
    assert_eq!(backup.idle_timeout, Duration::from_secs(9));
    assert!(backup.sqlx_logging);
    assert!(backup.fallback.is_none(), "one fallback, never a second");

    config.pool(1, 1);
    let backup = config.at(&keys);
    assert_eq!((backup.min_connections, backup.max_connections), (1, 1));
}

/// The keys of a SQLite file under `dir`, and the address they build:
/// the path encoded, which changes it on Windows only (`C:\…`).
#[cfg(feature = "sqlite")]
fn sqlite_keys(dir: &crate::atomic::tests::TempDir) -> (String, String) {
    let file = dir.join("base.sqlite").to_str().unwrap().to_string();
    let url = format!("{}?mode=rwc", sqlite_file_address(&file));
    (file, url)
}

/// Nothing listens on port 1.
#[cfg(feature = "sqlite")]
const UNREACHABLE: &str = "postgres://app:s3cr3t-Pw@127.0.0.1:1/shop";

// Case A: the address doesn't answer, the keys do. The configuration that
// answered is the keys' one.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn an_address_that_fails_falls_back_on_the_keys() {
    let dir = crate::atomic::tests::TempDir::new();
    let (file, keys_url) = sqlite_keys(&dir);
    let config = rule(&with_url(
        UNREACHABLE,
        &[("DB_ENGINE", "sqlite"), ("DB_NAME", &file)],
    ))
    .unwrap();

    let (_conn, answered) = config.connect_resolved().await.unwrap();
    assert_eq!(answered.url, keys_url);
    assert!(config.connect().await.is_ok());
}

// Case A, keys that are not enough: blocked, with the first failure and
// what is missing, and never the password.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn an_address_that_fails_with_partial_keys_says_both() {
    let config = rule(&with_url(UNREACHABLE, &SERVER_KEYS[..2])).unwrap();

    let error = config.connect().await.unwrap_err().to_string();
    assert!(error.contains("DB_PASSWORD"), "{error}");
    assert!(!error.contains("s3cr3t-Pw"), "{error}");
}

// Case A, no key: the failure of the address, as before.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn an_address_that_fails_alone_is_the_error() {
    let config = rule(&with_url(UNREACHABLE, &[])).unwrap();
    let error = config.connect().await.unwrap_err().to_string();
    assert!(!error.contains("s3cr3t-Pw"), "{error}");
}

// An address that answers is the one that answered, keys or not.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn an_address_that_answers_is_kept() {
    let dir = crate::atomic::tests::TempDir::new();
    let (_, url) = sqlite_keys(&dir);
    let config = rule(&with_url(&url, &SERVER_KEYS)).unwrap();

    let (_conn, answered) = config.connect_resolved().await.unwrap();
    assert_eq!(answered.url, url);
}

// Line 2, connected: the keys answer in place of an incomplete address.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn keys_answer_for_an_incomplete_address() {
    let dir = crate::atomic::tests::TempDir::new();
    let (file, keys_url) = sqlite_keys(&dir);
    let config = rule(&with_url(
        "mariadb://db.local/shop",
        &[("DB_ENGINE", "sqlite"), ("DB_NAME", &file)],
    ))
    .unwrap();

    let (_conn, answered) = config.connect_resolved().await.unwrap();
    assert_eq!(answered.url, keys_url);
}

#[test]
fn test_serialize_skips_url() {
    let config = DatabaseConfig::from_url("postgres://myuser:secret123@localhost:5432/mydb")
        .unwrap()
        .build();
    let json = serde_json::to_value(&config).unwrap();
    assert!(json.get("url").is_none());
    assert!(!json.to_string().contains("secret123"));
}

#[test]
fn test_detect_engine() {
    assert_eq!(
        DatabaseEngine::detect_from_url("postgres://localhost/db").unwrap(),
        DatabaseEngine::PostgreSQL
    );
    assert_eq!(
        DatabaseEngine::detect_from_url("mysql://localhost/db").unwrap(),
        DatabaseEngine::MySQL
    );
    assert_eq!(
        DatabaseEngine::detect_from_url("sqlite://db.sqlite").unwrap(),
        DatabaseEngine::SQLite
    );
}

/// Every variable the environment configuration reads, set from `vars`
/// (the others blank, which reads as absent and keeps a `.env` from filling
/// them), then `displayed_name` read, then everything removed again.
fn displayed_name_with(vars: &[(&str, &str)]) -> Option<String> {
    const KEYS: [&str; 7] = [
        "DATABASE_URL",
        "DB_ENGINE",
        "DB_USER",
        "DB_PASSWORD",
        "DB_HOST",
        "DB_PORT",
        "DB_NAME",
    ];
    for key in KEYS {
        let value = vars
            .iter()
            .find(|(name, _)| *name == key)
            .map_or("", |(_, value)| *value);
        unsafe { env::set_var(key, value) };
    }
    let shown = DatabaseConfig::displayed_name();
    for key in KEYS {
        unsafe { env::remove_var(key) };
    }
    shown
}

#[test]
#[serial_test::serial]
fn the_displayed_name_is_the_one_of_the_environments_configuration() {
    assert_eq!(
        displayed_name_with(&[("DATABASE_URL", "postgres://bob:secret@db:5432/shop")]).as_deref(),
        Some("shop")
    );
    assert_eq!(
        displayed_name_with(&[("DATABASE_URL", "mysql://bob:secret@db:3306/other")]).as_deref(),
        Some("other")
    );
    // No address: the `DB_*` keys are read the way `from_env` connects.
    assert_eq!(
        displayed_name_with(&[
            ("DB_ENGINE", "postgres"),
            ("DB_USER", "bob"),
            ("DB_PASSWORD", "secret"),
            ("DB_NAME", "from_keys"),
        ])
        .as_deref(),
        Some("from_keys")
    );
    // The address wins over the keys.
    assert_eq!(
        displayed_name_with(&[
            ("DATABASE_URL", "postgres://bob:secret@db:5432/from_url"),
            ("DB_ENGINE", "postgres"),
            ("DB_USER", "bob"),
            ("DB_PASSWORD", "secret"),
            ("DB_NAME", "from_keys"),
        ])
        .as_deref(),
        Some("from_url")
    );
}

// The other side: no usable configuration gives nothing rather than a
// made-up name.
#[test]
#[serial_test::serial]
fn the_displayed_name_is_absent_without_a_usable_configuration() {
    assert_eq!(displayed_name_with(&[("DB_ENGINE", "cassandra")]), None);
    assert_eq!(displayed_name_with(&[("DB_USER", "bob")]), None);
    assert_eq!(
        displayed_name_with(&[("DATABASE_URL", "postgres://bob:secret@db:5432")]),
        None
    );
}

/// The queries slower than the limit, with their SQL and not their values.
#[cfg(feature = "sqlite")]
#[tracing_test::traced_test]
#[tokio::test]
#[serial_test::serial]
async fn a_slow_query_is_said_without_its_values() {
    use sea_orm::{ConnectionTrait, Statement};

    use crate::log::{RuniqueLog, log_init, reset_log_for_test};
    let slow = t(runique_i18n::keys::framework::database::log::SLOW_QUERY);
    let dir = crate::atomic::tests::TempDir::new();
    let (_, url) = sqlite_keys(&dir);
    let config = rule(&with_url(&url, &[])).unwrap();
    // Connected before the logs are set, as most `main.rs` do.
    reset_log_for_test();
    let conn = config.connect().await.unwrap();
    let query = async || {
        conn.query_one_raw(Statement::from_sql_and_values(
            conn.get_database_backend(),
            "SELECT ? AS answered",
            ["private-value".into()],
        ))
        .await
        .unwrap();
    };
    let slow_after = |limit| {
        reset_log_for_test();
        log_init(RuniqueLog::new().db(|d| d.slow(tracing::Level::WARN).slow_after(limit)));
    };
    query().await;
    assert!(!logs_contain(&slow), "off until asked");
    slow_after(Duration::from_secs(3600));
    query().await;
    assert!(!logs_contain(&slow), "faster than the limit");
    slow_after(Duration::ZERO);
    query().await;
    reset_log_for_test();
    assert!(logs_contain(&slow));
    assert!(logs_contain("SELECT ? AS answered"));
    assert!(!logs_contain("private-value"));
}
