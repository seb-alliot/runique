//! Reading validated form values into an entity's Rust types: the runtime half
//! of the `admin_from_form` / `admin_partial_update` code that `model!{}` and
//! `extend!{}` generate.
//!
//! A value that can't be read is an error the caller shows on the form, never
//! a default (`0`, `false`) saved in its place.
use std::error::Error;

use sea_orm::DbErr;

use crate::{
    security::password::{PasswordService, hash, password_get},
    translation::tf,
    utils::aliases::StrMap,
};

/// Why a value from the form data can't be saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormDataError {
    /// Present, but not a value of the column's type.
    Invalid(String),
    /// Missing or empty, for a column that can't be left empty.
    Required(String),
    /// The password couldn't be hashed; the submitted text is never saved instead.
    Password(String),
    /// The app's own rule (`pre_hash_hook`) refused the password typed.
    PasswordRefused { field: String, message: String },
}

impl std::fmt::Display for FormDataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            // The rule's own words, written by the app for its users.
            Self::PasswordRefused { message, .. } => message.clone(),
            Self::Invalid(field) => tf(
                runique_i18n::keys::framework::forms::error::DATA_INVALID,
                &[field],
            ),
            Self::Required(field) => tf(
                runique_i18n::keys::framework::forms::error::DATA_REQUIRED,
                &[field],
            ),
            Self::Password(field) => tf(
                runique_i18n::keys::framework::forms::error::DATA_PASSWORD,
                &[field],
            ),
        };
        f.write_str(&message)
    }
}

impl Error for FormDataError {}

/// So the generated code can use `?` inside create/update functions, which
/// return a `DbErr`: the admin shows a `Custom` error on the form.
impl From<FormDataError> for DbErr {
    fn from(e: FormDataError) -> Self {
        DbErr::Custom(e.to_string())
    }
}

/// The value `name` holds in `data`, read with `parse`: `Ok(None)` when it's
/// absent or empty, an error when it's there but `parse` can't read it.
pub fn read<T>(
    data: &StrMap,
    name: &str,
    parse: impl FnOnce(&str) -> Option<T>,
) -> Result<Option<T>, FormDataError> {
    match data.get(name).map(|v| v.trim()).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) => parse(v)
            .map(Some)
            .ok_or_else(|| FormDataError::Invalid(name.to_string())),
    }
}

/// A value the column can't do without: missing or empty is an error.
pub fn required<T>(value: Option<T>, name: &str) -> Result<T, FormDataError> {
    value.ok_or_else(|| FormDataError::Required(name.to_string()))
}

/// The password of an account created for someone else: a random one,
/// hashed, that nobody knows; its owner sets theirs from the email link.
pub fn unknown_password(name: &str) -> Result<String, FormDataError> {
    hash(&uuid::Uuid::new_v4().to_string()).map_err(|_| FormDataError::Password(name.to_string()))
}

/// What to store for a password read from the form data: judged by the app's
/// rule (`pre_hash_hook`), then always hashed, as a form's `finalize` does.
/// The data says nothing of where a value comes from, so a hash in it is never
/// stored as is, with cost parameters of the sender's choosing: one in a
/// built-in format is refused, a custom algorithm's is hashed like any text.
/// Code that holds a hash sets it on the `ActiveModel`.
pub fn password(value: &str, name: &str) -> Result<String, FormDataError> {
    PasswordService::new(password_get())
        .check_typed(value)
        .map_err(|message| FormDataError::PasswordRefused {
            field: name.to_string(),
            message,
        })?;
    hash(value).map_err(|_| FormDataError::Password(name.to_string()))
}
