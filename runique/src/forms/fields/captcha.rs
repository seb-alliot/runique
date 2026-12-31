//! `CaptchaField`: a puzzle to solve before the form is accepted.
use std::borrow::Cow;

use async_trait::async_trait;
use sea_orm::{Value, sea_query::ColumnType};
use serde::Serialize;
use tera::{Context, Error, TeraResult};

use crate::{
    component::keys::form::Field,
    forms::{config::field_config::FieldConfig, traits::form_field::FormField},
    security::abuse::captcha::{CAPTCHA_URL, CHALLENGES, CaptchaKind, is_served},
    translation::t,
};

/// A puzzle the visitor solves before sending the form. Needs
/// `.middleware(|m| m.with_captcha())`, which serves the puzzles.
///
/// Its value is the id of the challenge the browser solved. The server checks
/// it on its own side: the form is refused without a solved challenge, and
/// each challenge lets one form through. When another field is refused, the
/// puzzle stays solved. A sound, beeps to count, replaces the image for
/// whoever can't see it.
///
/// ```rust,ignore
/// form.field(&CaptchaField::slide("captcha").label("Verification"));
/// ```
#[derive(Clone, Serialize, Debug)]
pub struct CaptchaField {
    pub base: FieldConfig,
    pub kind: CaptchaKind,
}

impl CaptchaField {
    /// A piece to slide along a line, to its hole.
    pub fn slide(name: &str) -> Self {
        Self::new(name, CaptchaKind::Slide)
    }

    /// A piece to drop on its hole, anywhere on the image.
    pub fn place(name: &str) -> Self {
        Self::new(name, CaptchaKind::Place)
    }

    /// A disc to turn until the image is whole again.
    pub fn rotate(name: &str) -> Self {
        Self::new(name, CaptchaKind::Rotate)
    }

    fn new(name: &str, kind: CaptchaKind) -> Self {
        let mut base = FieldConfig::new(name, "captcha", Field::Captcha);
        // Shown as such: `check` never lets the form through without it.
        base.is_required.choice = true;
        Self { base, kind }
    }
}

field_base!(CaptchaField, label);

/// What the captcha component reads besides the field.
#[derive(Serialize)]
struct CaptchaContext<'a> {
    kind: CaptchaKind,
    url: &'static str,
    /// The challenge named by the value is solved and not used yet.
    solved: bool,
    texts: Texts,
    #[serde(skip_serializing_if = "Option::is_none")]
    csp_nonce: Option<&'a str>,
}

#[derive(Serialize)]
struct Texts {
    instructions: Cow<'static, str>,
    horizontal: Cow<'static, str>,
    vertical: Cow<'static, str>,
    check: Cow<'static, str>,
    renew: Cow<'static, str>,
    solved: Cow<'static, str>,
    failed: Cow<'static, str>,
    unavailable: Cow<'static, str>,
    no_script: Cow<'static, str>,
    sound: Cow<'static, str>,
    listen: Cow<'static, str>,
    code: Cow<'static, str>,
    sound_instructions: Cow<'static, str>,
    sound_failed: Cow<'static, str>,
}

impl Texts {
    fn of(kind: CaptchaKind) -> Self {
        use runique_i18n::keys::framework::forms::{hint, label};
        let (instructions, horizontal) = match kind {
            CaptchaKind::Slide => (hint::CAPTCHA_SLIDE, label::CAPTCHA_HORIZONTAL),
            CaptchaKind::Place => (hint::CAPTCHA_PLACE, label::CAPTCHA_HORIZONTAL),
            CaptchaKind::Rotate => (hint::CAPTCHA_ROTATE, label::CAPTCHA_ANGLE),
        };
        Self {
            instructions: t(instructions),
            horizontal: t(horizontal),
            vertical: t(label::CAPTCHA_VERTICAL),
            check: t(label::CAPTCHA_CHECK),
            renew: t(label::CAPTCHA_RENEW),
            solved: t(hint::CAPTCHA_SOLVED),
            failed: t(hint::CAPTCHA_FAILED),
            unavailable: t(hint::CAPTCHA_UNAVAILABLE),
            no_script: t(hint::CAPTCHA_NO_SCRIPT),
            sound: t(label::CAPTCHA_SOUND),
            listen: t(label::CAPTCHA_LISTEN),
            code: t(label::CAPTCHA_CODE),
            sound_instructions: t(hint::CAPTCHA_SOUND),
            sound_failed: t(hint::CAPTCHA_SOUND_FAILED),
        }
    }
}

fn unsolved() -> String {
    t(runique_i18n::keys::framework::forms::error::CAPTCHA_UNSOLVED).into_owned()
}

#[async_trait]
impl FormField for CaptchaField {
    /// It proves something about the visitor, it fills no column.
    fn accepts_column(&self, _column: &ColumnType) -> bool {
        false
    }

    fn to_value(&self) -> Result<Option<Value>, String> {
        Ok(None)
    }

    /// The challenge is only looked at here: used up now, it would have to be
    /// solved again whenever another field is refused.
    async fn check(&mut self) -> Result<(), String> {
        if CHALLENGES.is_solved(&self.base.value, self.kind) {
            Ok(())
        } else {
            Err(unsolved())
        }
    }

    /// Every field is valid: the challenge is used up. Of two simultaneous
    /// requests with the same one, only the first goes through.
    async fn finalize(&mut self) -> Result<(), String> {
        if CHALLENGES.take(&self.base.value, self.kind) {
            Ok(())
        } else {
            Err(unsolved())
        }
    }

    fn own_context(&self) -> TeraResult<Context> {
        if !is_served() {
            return Err(Error::message(t(
                runique_i18n::keys::framework::forms::error::CAPTCHA_NOT_SERVED,
            )));
        }
        Context::from_serialize(&CaptchaContext {
            kind: self.kind,
            url: CAPTCHA_URL,
            solved: CHALLENGES.is_solved(&self.base.value, self.kind),
            texts: Texts::of(self.kind),
            csp_nonce: self.base.csp_nonce.as_deref(),
        })
    }
}

#[cfg(test)]
#[path = "tests/captcha.rs"]
mod tests;
