//! The CSRF token: generated, then verified.
use hmac::{Hmac, KeyInit, Mac};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use super::{
    handed_out::note_token_handed_out,
    mask::{mask_token, unmask_csrf_token},
};
use crate::schema::pk_type::Pk;

/// Session key storing the CSRF token for the session; also the name of the
/// hidden form field / header carrying it back on submit.
pub const CSRF_TOKEN_KEY: &str = "csrf_token";

type HmacSha256 = Hmac<Sha256>;

/// Context for token generation
pub enum CsrfContext<'a> {
    Anonymous { session_id: &'a str },
    Authenticated { user_id: Pk },
}

/// Typed CSRF token
#[derive(Clone, Deserialize, Serialize)]
pub struct CsrfToken(pub String);

/// Written by hand: the token never reaches a log.
impl std::fmt::Debug for CsrfToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CsrfToken(..)")
    }
}

impl CsrfToken {
    /// Generation according to context
    #[must_use]
    pub fn generate_with_context(ctx: &CsrfContext, secret: &str) -> Self {
        let raw = match ctx {
            CsrfContext::Anonymous { session_id } => generation_token(secret, session_id),
            CsrfContext::Authenticated { user_id } => {
                generation_user_token(secret, &user_id.to_string())
            }
        };
        CsrfToken(raw)
    }
    /// Masks the token for injection. The token is taken as handed out to
    /// the client: a visitor without a session gets one to keep it.
    pub fn masked(&self) -> Result<Self, &'static str> {
        note_token_handed_out();
        self.masked_unnoted()
    }

    /// [`masked`](Self::masked) for a copy that may never reach the client
    /// (the template context, the response header): whoever sends it calls
    /// [`note_token_handed_out`].
    pub(crate) fn masked_unnoted(&self) -> Result<Self, &'static str> {
        mask_token(&self.0).map(CsrfToken)
    }

    /// Unmasks the token
    pub fn unmasked(masked: &str) -> Result<Self, &'static str> {
        let unmasked_hex = unmask_csrf_token(masked)?;
        Ok(CsrfToken(unmasked_hex))
    }

    /// Access to the raw token
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// HMAC-SHA256(secret, domain-tag ‖ len-prefixed option ‖ 32 random bytes) as a hex token.
/// The token is stored server-side in the session and compared constant-time;
/// the HMAC + the random nonce only serve to make it unpredictable and unique.
/// Entropy comes from the RNG alone, never from the wall clock.
fn generation(secret_key: &str, option: &str) -> String {
    let mut mac =
        HmacSha256::new_from_slice(secret_key.as_bytes()).expect("HMAC can take key of any size");

    mac.update(b"runique.middleware.csrf");
    mac.update(&(option.len() as u64).to_be_bytes());
    mac.update(option.as_bytes());

    let mut nonce = [0u8; 32];
    rand::rng().fill_bytes(&mut nonce);
    mac.update(&nonce);

    hex::encode(mac.finalize().into_bytes())
}

/// HMAC-SHA256 generation for an anonymous session (keyed on the session id).
#[must_use]
pub fn generation_token(secret_key: &str, option: &str) -> String {
    generation(secret_key, option)
}

/// HMAC-SHA256 generation for an authenticated user (keyed on the user id).
/// Identical construction to [`generation_token`]: the context only changes
/// what `option` carries, not the algorithm.
#[must_use]
pub fn generation_user_token(secret_key: &str, option: &str) -> String {
    generation(secret_key, option)
}

/// The text of `key`, as a `&'static str`: the error type of the masking
/// functions is public. A message of the registry lives as long as the program.
pub(super) fn static_text(key: &'static str) -> &'static str {
    match crate::translation::t(key) {
        std::borrow::Cow::Borrowed(text) => text,
        std::borrow::Cow::Owned(_) => key,
    }
}

/// Whether a masked token from the request is the session's, compared in
/// constant time (`ct_eq`) so a wrong guess can't be told from a right one by
/// response time.
pub(crate) fn verify_token(masked: &str, csrf_session: &str) -> bool {
    unmask_csrf_token(masked)
        .is_ok_and(|unmasked| bool::from(unmasked.as_bytes().ct_eq(csrf_session.as_bytes())))
}
