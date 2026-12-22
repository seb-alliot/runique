//! CSRF token generation and validation: HMAC-SHA256, base64 masking, anonymous/authenticated contexts.
use std::cell::Cell;

use base64::{Engine as _, engine::general_purpose};
use hmac::{Hmac, KeyInit, Mac};
use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::schema::pk::Pk;

type HmacSha256 = Hmac<Sha256>;

tokio::task_local! {
    /// Whether the request being answered has given its CSRF token to the
    /// client. Set by the CSRF middleware around the handler; outside of a
    /// request there is none.
    static TOKEN_HANDED_OUT: Cell<bool>;
}

/// Notes that the request's CSRF token leaves for the client (a form, a page,
/// a JSON answer). A visitor without a session only gets one when this is
/// called: the CSRF middleware then keeps the token in it. Does nothing
/// outside of a request.
pub(crate) fn note_token_handed_out() {
    let _ = TOKEN_HANDED_OUT.try_with(|handed_out| handed_out.set(true));
}

/// Whether the request being answered has handed its CSRF token out so far.
/// `false` outside of a request.
pub(crate) fn token_handed_out() -> bool {
    TOKEN_HANDED_OUT.try_with(Cell::get).unwrap_or(false)
}

/// Runs `handler`, and tells whether the request's CSRF token was handed out
/// meanwhile ([`note_token_handed_out`]).
pub(crate) async fn watch_token_hand_out<F: Future>(handler: F) -> (F::Output, bool) {
    TOKEN_HANDED_OUT
        .scope(Cell::new(false), async {
            let output = handler.await;
            (output, TOKEN_HANDED_OUT.with(Cell::get))
        })
        .await
}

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
fn static_text(key: &'static str) -> &'static str {
    match crate::translation::t(key) {
        std::borrow::Cow::Borrowed(text) => text,
        std::borrow::Cow::Owned(_) => key,
    }
}

/// Masking for BREACH protection. The token is taken as handed out to the
/// client, as with [`CsrfToken::masked`].
pub fn mask_csrf_token(token_hex: &str) -> Result<String, &'static str> {
    note_token_handed_out();
    mask_token(token_hex)
}

fn mask_token(token_hex: &str) -> Result<String, &'static str> {
    let token_bytes = hex::decode(token_hex)
        .map_err(|_| static_text(runique_i18n::keys::framework::csrf::error::INVALID_HEX_TOKEN))?;

    let mut rng = rand::rng();

    let mask: Vec<u8> = (0..token_bytes.len()).map(|_| rng.random::<u8>()).collect();

    // XOR the token with the mask
    let masked: Vec<u8> = token_bytes
        .iter()
        .zip(mask.iter())
        .map(|(t, m)| t ^ m)
        .collect();

    // Concatenate mask + masked_token
    let mut result = mask;
    result.extend(masked);

    // Encode in base64 URL-safe (avoids + and / which are corrupted by URL-encoded forms)
    Ok(general_purpose::URL_SAFE_NO_PAD.encode(&result))
}

/// Unmasking
pub fn unmask_csrf_token(masked_token_b64: &str) -> Result<String, &'static str> {
    let decoded = general_purpose::URL_SAFE_NO_PAD
        .decode(masked_token_b64)
        .map_err(|_| static_text(runique_i18n::keys::framework::csrf::error::INVALID_BASE64))?;

    // Check that the size is even (mask + token)
    if decoded.len() % 2 != 0 {
        return Err(static_text(
            runique_i18n::keys::framework::csrf::error::INVALID_TOKEN_LENGTH,
        ));
    }

    let token_len = decoded.len() / 2;

    // Split mask and masked token
    let (mask, masked) = decoded.split_at(token_len);

    // Inverse XOR to retrieve the original token
    let token_bytes: Vec<u8> = masked.iter().zip(mask.iter()).map(|(m, k)| m ^ k).collect();

    // Convert to hex
    Ok(hex::encode(token_bytes))
}
