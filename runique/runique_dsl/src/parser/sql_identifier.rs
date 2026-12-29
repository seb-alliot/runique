//! Table/identifier name validation shared by the DSL parser.
use runique_i18n::keys::crates::dsl::error;
use syn::{LitStr, Result};

use crate::message::say;

/// Rejects table names that are not a plain SQL identifier (letters/digits/underscore,
/// not starting with a digit). This name is later interpolated unescaped into generated
/// Rust source (migration files, `Alias::new("...")`), so a stray `"` or `;` in the DSL
/// would corrupt or inject into that generated file rather than just failing to compile.
pub(crate) fn validate_sql_identifier(lit: &LitStr) -> Result<()> {
    let value = lit.value();
    let valid = is_sql_identifier(&value);
    if !valid {
        return Err(syn::Error::new(
            lit.span(),
            say(error::INVALID_TABLE_NAME, &[&value]),
        ));
    }
    Ok(())
}

fn is_sql_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 63
        && value
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Same rule for the name a field's `column:` gives.
pub(crate) fn validate_column_name(lit: &LitStr) -> Result<()> {
    let value = lit.value();
    if !is_sql_identifier(&value) {
        return Err(syn::Error::new(
            lit.span(),
            say(error::INVALID_COLUMN_NAME, &[&value]),
        ));
    }
    Ok(())
}

/// Same rule for the name a `changed_from` gives. `makemigrations` builds a
/// snapshot path from it and writes it into the migration: anything but a
/// plain identifier would let a model reach a file outside the snapshots or
/// corrupt the generated source.
pub(crate) fn validate_changed_from(lit: &LitStr) -> Result<()> {
    let value = lit.value();
    if !is_sql_identifier(&value) {
        return Err(syn::Error::new(
            lit.span(),
            say(error::INVALID_CHANGED_FROM, &[&value]),
        ));
    }
    Ok(())
}

/// Same rule for the name `as` gives the type of an enum, written into the
/// migration, and the files of the enum named after it.
pub(crate) fn validate_enum_type_name(lit: &LitStr) -> Result<()> {
    let value = lit.value();
    if !is_sql_identifier(&value) {
        return Err(syn::Error::new(
            lit.span(),
            say(error::INVALID_ENUM_TYPE_NAME, &[&value]),
        ));
    }
    Ok(())
}

/// Same rule for the name an index of `meta:` is given, written unescaped into
/// the migration too.
pub(crate) fn validate_index_name(lit: &LitStr) -> Result<()> {
    let value = lit.value();
    if !is_sql_identifier(&value) {
        return Err(syn::Error::new(
            lit.span(),
            say(error::INVALID_INDEX_NAME, &[&value]),
        ));
    }
    Ok(())
}

/// Same rule for the name `as` gives the foreign key of a `belongs_to`.
pub(crate) fn validate_key_name(lit: &LitStr) -> Result<()> {
    let value = lit.value();
    if !is_sql_identifier(&value) {
        return Err(syn::Error::new(
            lit.span(),
            say(error::INVALID_KEY_NAME, &[&value]),
        ));
    }
    Ok(())
}

/// Same rule for the search configuration of `full_text("...")`.
pub(crate) fn validate_search_config(lit: &LitStr) -> Result<()> {
    let value = lit.value();
    if !is_sql_identifier(&value) {
        return Err(syn::Error::new(
            lit.span(),
            say(error::INVALID_SEARCH_CONFIG, &[&value]),
        ));
    }
    Ok(())
}

/// The name of an extension may also hold a dash: `uuid-ossp`.
pub(crate) fn validate_extension_name(lit: &LitStr) -> Result<()> {
    let value = lit.value();
    if !is_sql_identifier(&value.replace('-', "_")) {
        return Err(syn::Error::new(
            lit.span(),
            say(error::INVALID_EXTENSION_NAME, &[&value]),
        ));
    }
    Ok(())
}
