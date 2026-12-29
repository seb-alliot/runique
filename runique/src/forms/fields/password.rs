//! Hashing a password field in place.
use crate::{
    forms::{TextField, TextFormat},
    security::password::{PasswordConfig, PasswordHasher, PasswordService},
    translation::{t, tf},
};

impl PasswordService {
    /// Processes a password field the application hands it (the forms of
    /// Runique don't call it: they hash in `finalize`). Only acts in `Auto`
    /// mode on a `TextFormat::Password` field. In that case:
    /// an empty value is always rejected;
    /// a value that already carries a recognized hash prefix is left untouched
    /// (idempotent re-save of an unchanged password); a value that merely
    /// *resembles* an unrecognized hash is rejected (prevents a raw value that
    /// happens to collide with a hash prefix from silently overwriting the real
    /// hash); otherwise the optional `pre_hash_hook` runs, then the field's
    /// plaintext value is replaced in place with its hash. No-op outside `Auto` mode.
    pub fn auto_process(&self, field: &mut TextField) -> Result<(), String> {
        match &self.config {
            PasswordConfig::Auto(config) => {
                if field.format != TextFormat::Password {
                    return Ok(());
                }

                let value = &field.base.value;

                if value.is_empty() {
                    return Err(t(
                        runique_i18n::keys::framework::forms::error::PASSWORD_EMPTY_REFUSED,
                    )
                    .into_owned());
                }

                // As in `finalize`: a typed value is hashed whatever it looks like.
                if !field.submitted && self.is_already_hashed(value) {
                    return Ok(());
                }

                if self.looks_like_hash(value) {
                    return Err(tf(
                        runique_i18n::keys::framework::forms::error::FIELD_LOOKS_HASHED,
                        &[&field.base.name],
                    ));
                }

                if let Some(hook) = &config.pre_hash_hook {
                    hook(value)?;
                }

                field.base.value = config.algorithm.hash(value)?;
                Ok(())
            }
            _ => Ok(()),
        }
    }
}
