//! What a database error becomes on a form: a sentence of ours on the field
//! or on the form, the engine's text staying in the log.
#[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
use crate::{db::error::driver_error, translation::tf};
use crate::{forms::form::Forms, translation::t};

/// The name MySQL gives the constraint of a primary key.
#[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
const PRIMARY_KEY: &str = "PRIMARY";

/// What a driver error means for the form. The sentence is ours; the
/// engine's text stays in the log. Only built when an engine is compiled:
/// without one there is no SQLx error to class.
#[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
enum Violation {
    Unique,
    ForeignKey,
    NotNull,
    Check,
    Other,
}

/// The class SQLx reports, or [`Violation::Other`] when the error carries no
/// driver error.
#[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
fn classify_driver(err: &sea_orm::DbErr) -> Violation {
    use sea_orm::sqlx::error::ErrorKind;
    let Some(db) = driver_error(err) else {
        return Violation::Other;
    };
    match db.kind() {
        ErrorKind::UniqueViolation => Violation::Unique,
        ErrorKind::ForeignKeyViolation => Violation::ForeignKey,
        ErrorKind::NotNullViolation => Violation::NotNull,
        ErrorKind::CheckViolation | ErrorKind::ExclusionViolation => Violation::Check,
        _ => Violation::Other,
    }
}

/// The column a unique violation names, from the constraint SQLx reports or
/// from the driver's message. Never the whole message.
#[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
fn unique_field(err: &sea_orm::DbErr) -> Option<String> {
    let db = driver_error(err)?;
    if let Some(constraint) = db.constraint()
        && let Some(field) = Forms::parse_constraint_name(constraint)
    {
        return Some(field);
    }
    Forms::extract_field_name(db.message()).or_else(|| Forms::extract_field_name(&err.to_string()))
}

/// The code SQLite gives a duplicate primary key, whose columns its message
/// names as it does those of any unique constraint.
#[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
const SQLITE_PRIMARY_KEY: &str = "1555";

/// Whether the unique violation is the primary key's: `books_pkey` on
/// Postgres, `books.PRIMARY` on MySQL, a code of its own on SQLite.
#[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
fn violates_primary_key(err: &sea_orm::DbErr) -> bool {
    driver_error(err).is_some_and(|db| {
        db.constraint()
            .is_some_and(|constraint| constraint.ends_with("_pkey"))
            || db.code().as_deref() == Some(SQLITE_PRIMARY_KEY)
    }) || unique_field(err).as_deref() == Some(PRIMARY_KEY)
}

impl Forms {
    /// Translates a database error into a user-facing form error.
    ///
    /// A `DbErr::Custom` is a sentence already chosen by the caller (`written`
    /// shows those as they are): it is stored unchanged. A driver error is
    /// classed from SQLx. A unique violation lands on the named field when
    /// the message or the constraint gives the column; every other class is
    /// one global sentence. The engine text is logged, never shown. Without
    /// a compiled engine there is nothing to class, so the sentence is the
    /// generic one.
    ///
    /// The field is looked up by the name of the column. A form written
    /// through `save` or the admin finds it under any name (`column:`,
    /// `columns:`), because its model is known there.
    pub fn database_error(&mut self, db_err: &sea_orm::DbErr) {
        self.report_database_error(db_err, &[], |_| None);
    }

    /// [`database_error`](Self::database_error) for a write of `E`: a unique
    /// violation lands on the field its column belongs to, the primary key's
    /// included when the form asks for it. A key of several columns is taken as
    /// a whole: the form says so, and no field of it is blamed.
    pub(crate) fn database_error_of<E: sea_orm::EntityTrait>(&mut self, db_err: &sea_orm::DbErr) {
        let key: Vec<&str> = crate::utils::key_fields::<E>().collect();
        self.report_database_error(db_err, &key, |column| crate::utils::field_name::<E>(column));
    }

    /// `key` is the fields of the primary key, empty when the model isn't
    /// known. `field_of` gives the field of a column, `None` to keep the
    /// column's name.
    #[cfg_attr(
        not(any(feature = "sqlite", feature = "postgres", feature = "mysql")),
        allow(unused_variables)
    )]
    fn report_database_error(
        &mut self,
        db_err: &sea_orm::DbErr,
        key: &[&'static str],
        field_of: impl Fn(&str) -> Option<&'static str>,
    ) {
        if let sea_orm::DbErr::Custom(message) = db_err {
            self.errors.push(message.clone());
            return;
        }
        tracing::warn!(error = %db_err, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::FORM_DATABASE_ERROR));
        #[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
        match classify_driver(db_err) {
            Violation::Unique => self.push_unique(db_err, key, field_of),
            Violation::ForeignKey => self
                .errors
                .push(t(runique_i18n::keys::framework::forms::error::DB_FOREIGN_KEY).into_owned()),
            Violation::NotNull => self
                .errors
                .push(t(runique_i18n::keys::framework::forms::error::DB_NOT_NULL).into_owned()),
            Violation::Check => self
                .errors
                .push(t(runique_i18n::keys::framework::forms::error::DB_CHECK).into_owned()),
            Violation::Other => self
                .errors
                .push(t(runique_i18n::keys::framework::forms::error::DB).into_owned()),
        }
        #[cfg(not(any(feature = "sqlite", feature = "postgres", feature = "mysql")))]
        self.errors
            .push(t(runique_i18n::keys::framework::forms::error::DB).into_owned());
    }

    #[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
    fn push_unique(
        &mut self,
        db_err: &sea_orm::DbErr,
        key: &[&'static str],
        field_of: impl Fn(&str) -> Option<&'static str>,
    ) {
        let key = match violates_primary_key(db_err) {
            true => key,
            false => &[],
        };
        if key.len() > 1 {
            let names: Vec<String> = key.iter().map(|name| name.replace('_', " ")).collect();
            self.errors.push(tf(
                runique_i18n::keys::framework::forms::error::UNIQUE_FIELDS_TAKEN,
                &[&names.join(", ")],
            ));
            return;
        }
        if let [key] = key
            && let Some(form_field) = self.field_mut(key)
        {
            form_field.set_error(tf(
                runique_i18n::keys::framework::forms::error::UNIQUE_FIELD_TAKEN,
                &[&key.replace('_', " ")],
            ));
            return;
        }
        let Some(column) = unique_field(db_err) else {
            self.errors.push(
                t(runique_i18n::keys::framework::forms::error::UNIQUE_CONSTRAINT_VIOLATED)
                    .into_owned(),
            );
            return;
        };
        let field = field_of(&column).map_or(column, str::to_string);
        if let Some(form_field) = self.field_mut(&field) {
            let friendly_name = field.replace("_", " ");
            form_field.set_error(tf(
                runique_i18n::keys::framework::forms::error::UNIQUE_FIELD_TAKEN,
                &[&friendly_name],
            ));
        } else {
            self.errors.push(tf(
                runique_i18n::keys::framework::forms::error::UNIQUE_VALUE_TAKEN,
                &[&field],
            ));
        }
    }

    #[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
    fn extract_field_name(err_msg: &str) -> Option<String> {
        use crate::forms::constants::{CONSTRAINT_REGEX, FAILED_REGEX, FOR_KEY_REGEX, KEY_REGEX};

        if let Some(cap) = CONSTRAINT_REGEX.captures(err_msg).ok()? {
            let constraint = cap.get(1)?.as_str();
            // Only return early if parse succeeds; _pkey/_fkey fall through to other regexes.
            if let Some(field) = Self::parse_constraint_name(constraint) {
                return Some(field);
            }
        }

        if let Some(cap) = KEY_REGEX.captures(err_msg).ok()? {
            return Some(cap.get(1)?.as_str().to_string());
        }

        if let Some(cap) = FAILED_REGEX.captures(err_msg).ok()? {
            return Some(cap.get(1)?.as_str().to_string());
        }

        if let Some(cap) = FOR_KEY_REGEX.captures(err_msg).ok()? {
            return Some(cap.get(1)?.as_str().to_string());
        }

        None
    }

    #[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
    fn parse_constraint_name(constraint: &str) -> Option<String> {
        // PK and FK constraints are not field-level unique violations.
        if constraint.ends_with("_pkey") || constraint.ends_with("_fkey") {
            return None;
        }
        // PostgreSQL convention: tablename_fieldname_key
        // The field is the second-to-last segment (parts[-2] before "_key").
        // Taking parts[1..len-1] incorrectly includes the table name when it contains underscores.
        // Taking just parts[len-2] gives the last field segment — correct for single-word fields,
        // and a best-effort fallback for multi-word ones (handled upstream by KEY_REGEX / FAILED_REGEX).
        let parts: Vec<&str> = constraint.split('_').collect();
        if parts.len() >= 3 {
            return Some(parts[parts.len() - 2].to_string());
        }
        None
    }
}

#[cfg(test)]
#[path = "tests/database_error_tests.rs"]
mod database_error_tests;

#[cfg(all(test, any(feature = "sqlite", feature = "postgres", feature = "mysql")))]
#[path = "tests/driver_error_tests.rs"]
mod driver_error_tests;
