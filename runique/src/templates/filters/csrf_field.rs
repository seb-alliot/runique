//! The hidden field holding the CSRF token.
use runique_i18n::keys::framework::csrf::error::ESCAPE_FIELD_FAILED;
use tera::{Filter, Kwargs, State, TeraResult, Value};

use crate::security::csrf::hidden_input;

// Filter to generate a hidden CSRF field.
//
// Implemented on a unit struct rather than as a plain function: only a `Filter`
// impl can override `is_safe()`, and that declaration is what replaces the `| safe`
// the preprocessor used to inject into the template source. The rule for every
// filter below is the same — sanitize (or build) the HTML first, mark it safe last.
/// Tera filter rendering a hidden `<input type="hidden" name="csrf_token">` field
/// from a raw CSRF token, HTML-escaping the token and marking the output safe.
pub struct CsrfFieldFilter;

impl Filter<&str, TeraResult<Value>> for CsrfFieldFilter {
    fn is_safe(&self) -> bool {
        true
    }

    fn call(&self, token: &str, _: Kwargs, _: &State) -> TeraResult<Value> {
        hidden_input(token, ESCAPE_FIELD_FAILED)
    }
}
