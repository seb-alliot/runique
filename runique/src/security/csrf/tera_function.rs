//! `csrf_token()` in a template: the hidden field of a form.
use tera::{Function, Kwargs, TeraResult, Value, escape_html};

use crate::security::csrf::{CSRF_TOKEN_KEY, note_token_handed_out};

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
        note_token_handed_out();

        // Escaped even though the generator only emits attribute-safe characters:
        // the tag is emitted unescaped, so it must not depend on a guarantee made
        // elsewhere. Mirrors the `csrf_field` filter.
        let mut escaped = Vec::new();
        escape_html(token, &mut escaped).map_err(|e| {
            tera::Error::chain(
                crate::translation::t(
                    runique_i18n::keys::framework::csrf::error::ESCAPE_TOKEN_FAILED,
                ),
                e,
            )
        })?;
        let token = String::from_utf8(escaped)?;

        Ok(Value::safe_string(&format!(
            r#"<input type="hidden" name="csrf_token" value="{token}">"#
        )))
    }
}
