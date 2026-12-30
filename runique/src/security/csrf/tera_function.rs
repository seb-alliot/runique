//! `csrf_token()` in a template: the hidden field of a form.
use runique_i18n::keys::framework::csrf::error::ESCAPE_TOKEN_FAILED;
use tera::{Function, Kwargs, TeraResult, Value};

use super::{CSRF_TOKEN_KEY, hidden_input};

/// Tera function backing the `{{ csrf_token(...) }}` template call: renders
/// the current request's CSRF token as a hidden `<input>`, HTML-escaping it
/// before emitting the unescaped tag markup.
pub struct CsrfTokenFunction;

// `tera::State` is aliased locally: `axum::extract::State` is already imported above.
impl Function<TeraResult<Value>> for CsrfTokenFunction {
    fn is_safe(&self) -> bool {
        true
    }

    fn call(&self, kwargs: Kwargs, _: &tera::State) -> TeraResult<Value> {
        let token = kwargs.get::<&str>(CSRF_TOKEN_KEY)?.unwrap_or("");
        hidden_input(token, ESCAPE_TOKEN_FAILED)
    }
}
