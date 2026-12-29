//! What a `DbErr` carries: the driver's own error, and the foreign key it reports.
use sea_orm::DbErr;
#[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
use sea_orm::sqlx::error::DatabaseError;

/// The driver's error, when `err` holds one.
#[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
pub(crate) fn driver_error(err: &DbErr) -> Option<&dyn DatabaseError> {
    let runtime = match err {
        DbErr::Exec(err) | DbErr::Query(err) | DbErr::Conn(err) => err,
        _ => return None,
    };
    let sea_orm::RuntimeErr::SqlxError(err) = runtime else {
        return None;
    };
    err.as_database_error()
}

/// A blocked foreign key, from the driver's error kind when the engine is
/// compiled in, otherwise from the English wording the three engines share.
/// The wording stays in the log; the caller shows the `forms.delete_linked`
/// sentence and never a table name.
pub(crate) fn is_foreign_key_violation(err: &DbErr) -> bool {
    if driver_reports_foreign_key(err) {
        return true;
    }
    err.to_string()
        .to_ascii_lowercase()
        .contains("foreign key constraint")
}

#[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
pub(crate) fn driver_reports_foreign_key(err: &DbErr) -> bool {
    driver_error(err).is_some_and(DatabaseError::is_foreign_key_violation)
}

#[cfg(not(any(feature = "sqlite", feature = "postgres", feature = "mysql")))]
pub(crate) fn driver_reports_foreign_key(_: &DbErr) -> bool {
    false
}
