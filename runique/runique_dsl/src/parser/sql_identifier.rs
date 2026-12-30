//! Table/identifier name validation shared by the DSL parser.
use runique_i18n::keys::crates::dsl::error;
use syn::{LitStr, Result, Token, parse::ParseStream};

use crate::message::say;

/// Refuses, with the message of the key `refusal`, a name that is not a plain SQL
/// identifier (letters/digits/underscore, not starting with a digit). The name
/// is later interpolated unescaped into generated Rust source (migration files,
/// `Alias::new("...")`), so a stray `"` or `;` in the DSL would corrupt or
/// inject into that generated file rather than just failing to compile. The
/// former name of a `changed_from` and the type name of an enum also make file
/// paths: anything else would let a model reach a file outside the snapshots.
pub(crate) fn validate_sql_identifier(lit: &LitStr, refusal: &str) -> Result<()> {
    refuse_unless(is_sql_identifier(&lit.value()), lit, refusal)
}

/// The optional `as "name"` after an enum, a key or an index, checked by
/// [`validate_sql_identifier`].
pub(crate) fn optional_as_name(input: ParseStream, refusal: &str) -> Result<Option<LitStr>> {
    if !input.peek(Token![as]) {
        return Ok(None);
    }
    input.parse::<Token![as]>()?;
    let given: LitStr = input.parse()?;
    validate_sql_identifier(&given, refusal)?;
    Ok(Some(given))
}

/// The name of an extension may also hold a dash: `uuid-ossp`.
pub(crate) fn validate_extension_name(lit: &LitStr) -> Result<()> {
    let valid = is_sql_identifier(&lit.value().replace('-', "_"));
    refuse_unless(valid, lit, error::INVALID_EXTENSION_NAME)
}

fn refuse_unless(valid: bool, lit: &LitStr, refusal: &str) -> Result<()> {
    match valid {
        true => Ok(()),
        false => Err(syn::Error::new(lit.span(), say(refusal, &[&lit.value()]))),
    }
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
