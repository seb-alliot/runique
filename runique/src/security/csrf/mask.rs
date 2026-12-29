//! The token masked differently each time it is sent, so that compression does not reveal it.
use base64::{Engine as _, engine::general_purpose};
use rand::RngExt;

use super::{handed_out::note_token_handed_out, token::static_text};

/// Masking for BREACH protection. The token is taken as handed out to the
/// client, as with [`CsrfToken::masked`].
pub fn mask_csrf_token(token_hex: &str) -> Result<String, &'static str> {
    note_token_handed_out();
    mask_token(token_hex)
}

pub(super) fn mask_token(token_hex: &str) -> Result<String, &'static str> {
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
