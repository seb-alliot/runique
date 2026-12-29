//! The database address: read from `DATABASE_URL` or the `DB_*` keys, and masked
//! before it is shown.
use sea_orm::{DbErr, RuntimeErr};

use super::engine::DatabaseEngine;
use crate::translation::tf;

/// SQLite's file when nothing names one.
pub(super) const DEFAULT_SQLITE_FILE: &str = "local_base.sqlite";

/// What `DATABASE_URL` gives.
pub(super) enum UrlState {
    Absent,
    Complete(String),
    /// The reason, as a translation key.
    Incomplete(&'static str),
    /// `sqlite://` without a file: the engine is known, only the name misses.
    SqliteWithoutFile,
}

/// What the `DB_*` keys give.
pub(super) enum KeysState {
    /// None of them is set.
    Empty,
    /// Enough to connect: the address they build.
    Filled(String),
    /// Some are set and they are not enough: the message that says why.
    Unusable(String),
}

/// A variable that is set but blank counts as absent: `DB_USER=` would
/// otherwise build `postgres://:@localhost…`.
fn present(get: &impl Fn(&str) -> Option<String>, key: &str) -> Option<String> {
    get(key).filter(|value| !value.trim().is_empty())
}

/// The address of a SQLite base, written so that SeaORM and sqlx both read
/// it. SeaORM parses any address as a URL before anything else and panics on
/// one it can't read (a space, a Windows path, `sqlite://:memory:`), so the
/// file name is written encoded: sqlx decodes it back to the same file.
pub(super) fn sqlite_address(url: &str) -> String {
    let rest = url
        .strip_prefix("sqlite://")
        .or_else(|| url.strip_prefix("sqlite:"))
        .unwrap_or_default();
    let (file, query) = rest.split_once('?').unwrap_or((rest, ""));
    // Decoded first: a name already encoded is not encoded twice.
    let name = urlencoding::decode(file).unwrap_or(file.into());
    let address = sqlite_file_address(&name);
    if query.is_empty() {
        address
    } else {
        format!("{address}?{query}")
    }
}

/// `sqlite://` and the file `name`, encoded. In memory, the one form SeaORM
/// reads.
pub(super) fn sqlite_file_address(name: &str) -> String {
    if name == ":memory:" {
        return "sqlite::memory:".to_string();
    }
    let parts: Vec<_> = name.split('/').map(urlencoding::encode).collect();
    format!("sqlite://{}", parts.join("/"))
}

/// Reads `DATABASE_URL`. An address is incomplete in four cases only: a start
/// that names no engine, one that can't be read, a server without a database
/// name, SQLite without a file. Anything else is tried as it is, and the
/// server decides.
pub(super) fn url_state(get: &impl Fn(&str) -> Option<String>) -> UrlState {
    let Some(url) = present(get, "DATABASE_URL") else {
        return UrlState::Absent;
    };
    let Ok(engine) = DatabaseEngine::detect_from_url(&url) else {
        return UrlState::Incomplete(
            runique_i18n::keys::framework::database::error::REASON_UNKNOWN_START,
        );
    };
    if engine == DatabaseEngine::SQLite {
        let rest = url
            .strip_prefix("sqlite://")
            .or_else(|| url.strip_prefix("sqlite:"))
            .unwrap_or_default();
        let (file, query) = rest.split_once('?').unwrap_or((rest, ""));
        // No file, unless the base is asked for in memory: SQLite would open
        // a temporary one, gone when it closes.
        if file.is_empty() && !query.split('&').any(|param| param == "mode=memory") {
            return UrlState::SqliteWithoutFile;
        }
        return UrlState::Complete(url);
    }
    let Ok(parsed) = url::Url::parse(&url) else {
        return UrlState::Incomplete(
            runique_i18n::keys::framework::database::error::REASON_UNREADABLE,
        );
    };
    let named_in_path = !parsed.path().trim_matches('/').is_empty();
    // PostgreSQL also takes the database as a parameter.
    let named_in_query = engine == DatabaseEngine::PostgreSQL
        && parsed
            .query_pairs()
            .any(|(key, value)| key == "dbname" && !value.is_empty());
    if !named_in_path && !named_in_query {
        return UrlState::Incomplete(
            runique_i18n::keys::framework::database::error::REASON_NO_DATABASE,
        );
    }
    UrlState::Complete(url)
}

/// Reads the `DB_*` keys and builds their address.
pub(super) fn keys_state(get: &impl Fn(&str) -> Option<String>) -> KeysState {
    let Some(keyword) = present(get, "DB_ENGINE") else {
        let set: Vec<&str> = ["DB_USER", "DB_PASSWORD", "DB_HOST", "DB_PORT", "DB_NAME"]
            .into_iter()
            .filter(|key| present(get, key).is_some())
            .collect();
        if set.is_empty() {
            return KeysState::Empty;
        }
        // Without the engine no address can be built, and SQLite must not be
        // taken in its place.
        return KeysState::Unusable(tf(
            runique_i18n::keys::framework::database::error::KEYS_WITHOUT_ENGINE,
            &[set.join(", ")],
        ));
    };
    let Some(engine) = DatabaseEngine::from_keyword(&keyword) else {
        return KeysState::Unusable(tf(
            runique_i18n::keys::framework::database::error::UNSUPPORTED_ENGINE,
            &[keyword.trim().to_ascii_lowercase()],
        ));
    };
    let Some(default_port) = engine.default_port() else {
        // SQLite: a file.
        let name = present(get, "DB_NAME").unwrap_or_else(|| DEFAULT_SQLITE_FILE.to_string());
        // A literal name: a `?` in it is part of the file, not a parameter.
        return KeysState::Filled(format!("{}?mode=rwc", sqlite_file_address(&name)));
    };
    // A server: an account, a host and a port.
    let Some(user) = present(get, "DB_USER") else {
        return KeysState::Unusable(tf(
            runique_i18n::keys::framework::database::error::DB_USER_MISSING,
            &[engine.name().to_string(), default_port.to_string()],
        ));
    };
    let Some(password) = present(get, "DB_PASSWORD") else {
        return KeysState::Unusable(tf(
            runique_i18n::keys::framework::database::error::DB_PASSWORD_MISSING,
            &[engine.name()],
        ));
    };
    let Some(name) = present(get, "DB_NAME") else {
        return KeysState::Unusable(tf(
            runique_i18n::keys::framework::database::error::DB_NAME_MISSING,
            &[engine.name()],
        ));
    };
    let host = present(get, "DB_HOST").unwrap_or_else(|| "localhost".to_string());
    let port = present(get, "DB_PORT").unwrap_or_else(|| default_port.to_string());
    // Written as they are in the `.env`, encoded here: a `/`, `@` or `:` left
    // raw would cut the address elsewhere, or name another host.
    KeysState::Filled(format!(
        "{}://{}:{}@{}:{}/{}",
        engine.scheme(),
        urlencoding::encode(&user),
        urlencoding::encode(&password),
        host,
        port,
        name
    ))
}

/// The database a connection URL names, for display only.
///
/// The user and the password sit before the last `@` and the query may hold
/// a `password=`: neither must come out. A raw `?` or `@` inside a secret
/// makes the URL readable two ways, so the name is read both ways (`@` first,
/// then `?` first) and shown only when they agree.
pub(super) fn database_name(url: &str, engine: &DatabaseEngine) -> Option<String> {
    let (_, rest) = url.split_once(':')?;
    let after_at =
        |s: &'_ str| -> String { s.rsplit_once('@').map_or(s, |(_, after)| after).to_string() };
    let before_query = |s: &'_ str| -> String {
        s.split_once('?')
            .map_or(s, |(before, _)| before)
            .to_string()
    };
    let name_of = |location: String| -> String {
        let location = location.trim_start_matches("//");
        match engine {
            DatabaseEngine::SQLite => location.to_string(),
            _ => location
                .split_once('/')
                .map_or("", |(_, name)| name)
                .to_string(),
        }
    };

    let name = name_of(before_query(&after_at(rest)));
    if name != name_of(after_at(&before_query(rest))) {
        return None;
    }
    if !name.is_empty() {
        return Some(name);
    }
    if !matches!(engine, DatabaseEngine::PostgreSQL) {
        return None;
    }
    let (_, query) = rest.split_once('?')?;
    query
        .split('&')
        .find_map(|param| param.strip_prefix("dbname="))
        .filter(|name| !name.is_empty())
        .map(String::from)
}

/// Hides the password in a connection URL so it's safe to log: the one in
/// `user:password@`, and any passed as a query parameter (`?password=…`).
pub(crate) fn mask_password(url: &str) -> String {
    mask_query_secrets(&mask_userinfo(url))
}

fn mask_userinfo(url: &str) -> String {
    let Some(idx) = url.find("://") else {
        return url.to_string();
    };
    let protocol_end = idx.checked_add(3).filter(|&x| x <= url.len());
    let Some(after_protocol) = protocol_end else {
        return url.to_string();
    };
    // Split on the last `@`, not the first: hosts never contain one, but a raw password might.
    let Some(at_idx) = url[after_protocol..].rfind('@') else {
        return url.to_string();
    };
    let at_pos = after_protocol.saturating_add(at_idx);
    let before = &url[..after_protocol];
    let after = &url[at_pos..];
    let creds = &url[after_protocol..at_pos];
    let Some(colon) = creds.find(':') else {
        return url.to_string();
    };
    let user = &creds[..colon];
    format!("{}{}:****{}", before, user, after)
}

/// SeaORM quotes the full connection string in some errors (e.g. "has no
/// supporting driver"), which then reach the terminal through `?`.
pub(crate) fn redact_url(err: DbErr, url: &str) -> DbErr {
    match err {
        DbErr::Conn(RuntimeErr::Internal(msg)) if msg.contains(url) => {
            DbErr::Conn(RuntimeErr::Internal(msg.replace(url, &mask_password(url))))
        }
        other => other,
    }
}

/// libpq, MySQL and sqlx all accept the password as a query parameter too.
fn mask_query_secrets(url: &str) -> String {
    const SECRET_KEYS: [&str; 5] = ["password", "pass", "pwd", "passwd", "sslpassword"];
    let Some((base, query)) = url.split_once('?') else {
        return url.to_string();
    };
    let params: Vec<String> = query
        .split('&')
        .map(|param| match param.split_once('=') {
            Some((key, _)) if SECRET_KEYS.contains(&key.to_ascii_lowercase().as_str()) => {
                format!("{key}=****")
            }
            _ => param.to_string(),
        })
        .collect();
    format!("{base}?{}", params.join("&"))
}
