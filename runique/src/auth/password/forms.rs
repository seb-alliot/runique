//! The two forms: the email asking for a link, then the new password.
use async_trait::async_trait;
use serde::Serialize;

use crate::{
    aliases::StrMap,
    forms::{
        Forms,
        fields::{hidden::HiddenField, text::TextField},
        traits::runique_form::{FormAccess, RuniqueForm},
    },
    impl_form_access,
    security::password::password_get,
    translation::{t, tf},
};

// ─── ForgotPasswordForm ───────────────────────────────────────────────────────

/// "Forgot password" form: a single required email field, used to trigger a
/// reset token email without revealing whether the address exists.
#[derive(Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct ForgotPasswordForm {
    pub form: Forms,
}

impl FormAccess for ForgotPasswordForm {
    fn register_fields(form: &mut Forms) {
        form.field(
            &TextField::email("email")
                .label(&t(runique_i18n::keys::framework::reset::label::EMAIL_LABEL))
                .required(),
        );
    }
    impl_form_access!();
}

impl RuniqueForm for ForgotPasswordForm {
    // `allow_get` defaults to `false` — the reset-token email send (a
    // state-changing action) never runs on a GET, no override needed.
}

// ─── PasswordResetForm ────────────────────────────────────────────────────────

/// Password reset form submitted from the emailed link: carries the token as a
/// hidden field, plus email/password/confirm for the user to fill in. `clean()`
/// enforces the password policy (10+ chars, upper/lower/digit/special). The
/// typed email is checked against the account bound to the token in the handler
/// (the link itself never carries an email).
#[derive(Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct PasswordResetForm {
    pub form: Forms,
}

impl FormAccess for PasswordResetForm {
    fn register_fields(form: &mut Forms) {
        form.field(&HiddenField::new("token"));
        form.field(
            &TextField::email("email")
                .label(&t(runique_i18n::keys::framework::reset::label::EMAIL_LABEL))
                .required(),
        );
        form.field(
            &TextField::password("password")
                .no_hash()
                .label(&t(
                    runique_i18n::keys::framework::reset::label::NEW_PASSWORD_LABEL,
                ))
                .required(),
        );
        form.field(
            &TextField::password("confirm")
                .no_hash()
                .label(&t(
                    runique_i18n::keys::framework::reset::label::CONFIRM_LABEL,
                ))
                .required(),
        );
    }
    impl_form_access!();
}

#[async_trait]
impl RuniqueForm for PasswordResetForm {
    async fn clean(&mut self) -> Result<(), StrMap> {
        let password = self.cleaned::<String>("password").unwrap_or_default();
        let confirm = self.cleaned::<String>("confirm").unwrap_or_default();
        let mut errors = StrMap::new();

        const SPECIAL: &str = "!@#$%^&*()_+-=[]{}|;':\",./<>?";
        let max_len = password_get().max_input_len();
        if password.chars().count() < 10 {
            errors.insert(
                "password".to_string(),
                tf(
                    runique_i18n::keys::framework::reset::error::PASSWORD_MIN_LENGTH,
                    &["10"],
                ),
            );
        } else if let Some(max) = max_len.filter(|max| password.len() > *max) {
            errors.insert(
                "password".to_string(),
                tf(
                    runique_i18n::keys::framework::reset::error::PASSWORD_MAX_LENGTH,
                    &[max],
                ),
            );
        } else if !password.chars().any(|c| c.is_uppercase())
            || !password.chars().any(|c| c.is_lowercase())
            || !password.chars().any(|c| c.is_ascii_digit())
            || !password.chars().any(|c| SPECIAL.contains(c))
        {
            errors.insert(
                "password".to_string(),
                t(runique_i18n::keys::framework::reset::error::PASSWORD_WEAK).to_string(),
            );
        }

        if password != confirm {
            errors.insert(
                "confirm".to_string(),
                t(runique_i18n::keys::framework::reset::error::PASSWORD_MISMATCH).to_string(),
            );
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
    // `allow_get` defaults to `false` — the password update never runs on
    // a GET, no override needed.
}
