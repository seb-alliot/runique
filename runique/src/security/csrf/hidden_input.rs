//! The hidden input carrying the token in a form.
use tera::{Error, TeraResult, Value, escape_html};

use super::note_token_handed_out;
use crate::translation::t;

/// `token` in its hidden `<input>`, marked safe; `failure` is the message
/// when it can't be escaped.
///
/// The token comes from Runique's own generator, so its alphabet is already
/// attribute-safe. It is escaped anyway: the tag is emitted unescaped, so its
/// safety must not rest on a guarantee made in another module.
pub(crate) fn hidden_input(token: &str, failure: &'static str) -> TeraResult<Value> {
    note_token_handed_out();
    let mut escaped = Vec::new();
    escape_html(token, &mut escaped).map_err(|e| Error::chain(t(failure), e))?;
    let token = String::from_utf8(escaped)?;

    Ok(Value::safe_string(&format!(
        r#"<input type="hidden" name="csrf_token" value="{token}">"#
    )))
}
