//! Champs texte : `TextField`, `EmailField`, `UrlField`, `TextAreaField`, `PasswordField`.
use async_trait::async_trait;
use sea_orm::{
    Value,
    sea_query::{ColumnType, StringLen},
};
use serde::Serialize;
use validator::ValidateEmail;

pub use crate::forms::fields::generic::GenericField;
use crate::{
    aliases::ATera,
    component::keys::form::Field,
    forms::{
        config::{
            FieldConfig, Limit, TextConfig,
            field_config::{FieldBounds, hidden},
        },
        data::column_value::read_field,
        traits::form_field::{FormField, is_staged_path},
    },
    security::{
        html::sanitizer::{sanitize_rich, sanitize_strict},
        password::{PasswordConfig, PasswordService, on_blocking_thread, password_get},
    },
    translation::{t, tf},
};

/// Whether `value` is an absolute `http` / `https` URL. Read by the parser
/// browsers follow, so what it says is what an `href` would do:
/// `java<TAB>script:alert(1)` is `javascript:` to both, and refused.
fn is_web_url(value: &str) -> bool {
    url::Url::parse(value).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}

/// Single-line text input. Construct with [`TextField::text`], [`::email`](TextField::email),
/// [`::password`](TextField::password), [`::url`](TextField::url), [`::phone`](TextField::phone),
/// [`::textarea`](TextField::textarea), [`::richtext`](TextField::richtext),
/// or [`::plaintext`](TextField::plaintext).
#[derive(Clone, Serialize)]
pub struct TextField {
    pub base: FieldConfig,
    pub config: TextConfig,
    pub format: TextFormat,
    pub hash_password: bool, // true by default
    /// The value came from the request: a password is then hashed whatever it
    /// looks like. Only a value set by code may already be a hash.
    #[serde(skip)]
    pub(crate) submitted: bool,
    /// The hash `finalize` made: while the value is still that one, it is
    /// never hashed again, and `to_value` gives it whatever the algorithm's
    /// hashes look like. A value written any other way no longer matches it.
    #[serde(skip)]
    hashed: Option<String>,
}

/// Written by hand: the hash of a password never reaches a log.
impl std::fmt::Debug for TextField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextField")
            .field("base", &self.base)
            .field("config", &self.config)
            .field("format", &self.format)
            .field("hash_password", &self.hash_password)
            .field("submitted", &self.submitted)
            .field("hashed", &self.hashed.as_deref().map(hidden))
            .finish()
    }
}

/// Validation format applied to a [`TextField`].
#[derive(Clone, Debug, Serialize, PartialEq)]
pub enum TextFormat {
    None,
    Email,
    Url,
    Password,
    RichText,
    /// Text that isn't HTML: nothing is removed from it. The protection is the
    /// escaping on display, so never render it with `| safe`.
    PlainText,
    Csrf,
    Phone,
}
field_base!(TextField, label, required, placeholder);

// Implementation of methods for TextField
impl TextField {
    // Private generic constructor based on the generic field — avoids code duplication
    fn create(name: &str, type_field: &str, format: TextFormat) -> Self {
        Self {
            base: FieldConfig::new(name, type_field, Field::Text),
            config: TextConfig::default(),
            format,
            hash_password: true,
            submitted: false,
            hashed: None,
        }
    }
    fn hashed_by_finalize(&self) -> bool {
        self.hashed.as_deref() == Some(self.base.value.as_str())
    }
    /// Characters of `val`. A browser sends a line break as `\r\n` and counts
    /// one for `maxlength`: plain text keeps both, the sanitizers don't.
    fn length(&self, val: &str) -> u32 {
        let pairs = match self.format {
            TextFormat::PlainText => val.matches("\r\n").count(),
            _ => 0,
        };
        (val.chars().count() - pairs) as u32
    }
    /// Disables automatic password hashing (helper)
    pub fn no_hash(mut self) -> Self {
        self.hash_password = false;
        self
    }
    /// Minimum character count. `msg` overrides the default error message (pass `""` for default).
    pub fn min_length(mut self, min: u32, msg: &str) -> Self {
        self.config.min_length = Some(Limit::new(min, msg));
        self
    }

    /// Maximum character count. `msg` overrides the default error message (pass `""` for default).
    pub fn max_length(mut self, max: u32, msg: &str) -> Self {
        self.config.max_length = Some(Limit::new(max, msg));
        self
    }

    /// Plain text `<input type="text">`.
    pub fn text(name: &str) -> Self {
        Self::create(name, "text", TextFormat::None)
    }
    /// Multi-line `<textarea>`.
    pub fn textarea(name: &str) -> Self {
        Self::create(name, "textarea", TextFormat::None)
    }
    /// Rich-text editor (HTML sanitized on save).
    pub fn richtext(name: &str) -> Self {
        Self::create(name, "richtext", TextFormat::RichText)
    }
    /// Multi-line `<textarea>` for text that isn't HTML but may look like it
    /// (`<t:1700000000:R>`, `a < b`): no tag is removed and no entity decoded.
    /// Validation only trims both ends, as for every text field.
    ///
    /// The value can hold any markup, scripts included: the protection is the
    /// escaping on display. Never render it with `| safe`. The `plaintext`
    /// template filter is something else: it removes the tags.
    pub fn plaintext(name: &str) -> Self {
        Self::create(name, "textarea", TextFormat::PlainText)
    }
    /// Password input. Value is auto-hashed on `finalize()` when password mode is `Auto`.
    ///
    /// The protection doesn't depend on this constructor: `FieldConfig::new`
    /// marks every field of type `password`.
    pub fn password(name: &str) -> Self {
        Self::create(name, "password", TextFormat::Password)
    }
    /// Email input. Validates RFC format and normalizes to lowercase.
    pub fn email(name: &str) -> Self {
        let mut field = Self::create(name, "email", TextFormat::Email);
        field.base.value = field.base.value.to_lowercase();
        field
    }
    /// URL input. Accepts an absolute `http` or `https` URL only: the value
    /// can go into an `href`.
    pub fn url(name: &str) -> Self {
        Self::create(name, "url", TextFormat::Url)
    }
    /// Phone number input (`<input type="tel">`). Validates E.164-compatible format.
    pub fn phone(name: &str) -> Self {
        Self::create(name, "tel", TextFormat::Phone)
    }

    /// Renders the field as read-only. `msg` is shown instead of the input when displayed.
    pub fn readonly(mut self, msg: &str) -> Self {
        self.set_readonly(true, Some(msg));
        self
    }

    /// Renders the field as disabled. `msg` is shown instead of the input when displayed.
    pub fn disabled(mut self, msg: &str) -> Self {
        self.set_disabled(true, Some(msg));
        self
    }

    /// Number of visible rows for `textarea` fields.
    pub fn rows(mut self, rows: usize) -> Self {
        self.base
            .extra_context
            .insert("rows".to_string(), serde_json::json!(rows));
        self
    }
}

#[async_trait]
impl FormField for TextField {
    /// A `VARCHAR(n)` column bounds the field to `n`, never above what it
    /// already allowed.
    fn apply_column_type(&mut self, column: &ColumnType) {
        if let ColumnType::String(StringLen::N(n)) = column
            && self.config.max_length.as_ref().is_none_or(|m| m.value > *n)
        {
            self.config.max_length = Some(Limit::new(*n, ""));
        }
        self.base.column_type = Some(column.clone());
    }

    /// A password leaves only as the hash `finalize` made of it: read before
    /// validation, or from a `no_hash` field (a login check), it's `None`,
    /// never the text typed in.
    fn to_value(&self) -> Result<Option<Value>, String> {
        if self.base.is_password() {
            let hashed = self.hash_password
                && !self.submitted
                && (self.hashed_by_finalize()
                    || PasswordService::new(password_get()).is_already_hashed(&self.base.value));
            if !hashed {
                return Ok(None);
            }
        }
        read_field(
            &self.base,
            &self.base.value,
            ColumnType::String(StringLen::None),
        )
    }

    fn bounds(&self) -> FieldBounds {
        FieldBounds {
            min_length: self.config.min_length.as_ref().map(|l| l.value),
            max_length: self.config.max_length.as_ref().map(|l| l.value),
            ..Default::default()
        }
    }

    fn set_value(&mut self, value: &str) {
        let cleaned = match self.format {
            TextFormat::Password | TextFormat::Csrf | TextFormat::PlainText => value.to_string(),
            TextFormat::RichText => sanitize_rich(value),
            // `sanitize_strict` already strips every tag (scripts included) via ammonia
            // and decodes entities, so legitimate `>`, `&`, `<` survive. The XSS guard
            // stays the output-side auto-escaping; no lossy input mutation needed.
            _ => sanitize_strict(value),
        };
        self.base.value = cleaned;
        self.submitted = false;
        self.hashed = None;
    }

    fn set_submitted_value(&mut self, value: &str) {
        if is_staged_path(value) {
            tracing::warn!(field = %self.base.name, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::FILE_SENT_FIELD_THAT_TAKES_NONE));
            return;
        }
        self.set_value(value);
        self.submitted = true;
    }
    async fn validate(&mut self) -> bool {
        if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
            return false;
        }
        // Initial trim
        let mut val = self.base.value.trim().to_string();

        if val.is_empty() {
            // The sanitizers already emptied the other formats: spaces alone
            // must not be stored here either.
            if self.format == TextFormat::PlainText {
                self.base.value = val;
            }
            return true;
        }

        // Minimum length validation
        if let Some(limits) = &self.config.min_length {
            let count = self.length(&val);
            if count < limits.value {
                let msg = limits.message_or(|| {
                    tf(
                        runique_i18n::keys::framework::forms::error::TOO_SHORT,
                        &[&limits.value],
                    )
                });
                self.set_error(msg);
                return false;
            }
        }

        // Maximum length validation
        if let Some(limits) = &self.config.max_length {
            let count = self.length(&val);
            if count > limits.value {
                let msg = limits.message_or(|| {
                    tf(
                        runique_i18n::keys::framework::forms::error::TOO_LONG,
                        &[&limits.value],
                    )
                });
                self.set_error(msg);
                return false;
            }
        }

        // Special format validation
        match &self.format {
            TextFormat::Email if !val.validate_email() => {
                self.set_error(
                    t(runique_i18n::keys::framework::forms::error::EMAIL_INVALID).to_string(),
                );
                return false;
            }
            TextFormat::Email => {
                val = val.to_lowercase();
            }
            TextFormat::Url if !is_web_url(&val) => {
                self.set_error(
                    t(runique_i18n::keys::framework::forms::error::URL_INVALID).to_string(),
                );
                return false;
            }
            TextFormat::Phone => {
                let digit_count = val.chars().filter(|c| c.is_ascii_digit()).count();
                let has_only_valid_chars = val
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, '+' | ' ' | '-' | '(' | ')'));
                // '+' is only allowed in first position
                let plus_only_at_start = val.match_indices('+').all(|(i, _)| i == 0);
                if !has_only_valid_chars || !plus_only_at_start || !(7..=15).contains(&digit_count)
                {
                    self.set_error(
                        t(runique_i18n::keys::framework::forms::error::PHONE_INVALID).to_string(),
                    );
                    return false;
                }
            }
            _ => {}
        }

        // Update the cleaned value
        self.base.value = val;

        self.clear_error();
        true
    }

    async fn finalize(&mut self) -> Result<(), String> {
        if let TextFormat::Password = &self.format
            && self.hash_password
            && !self.base.value.is_empty()
        {
            let config = password_get();
            if let PasswordConfig::Auto(_) = config {
                let service = PasswordService::new(config);
                // A typed value is hashed even when it looks like a hash: stored
                // as is, it would carry cost parameters of the visitor's choosing.
                if !self.hashed_by_finalize()
                    && (self.submitted || !service.is_already_hashed(&self.base.value))
                {
                    service.check_typed(&self.base.value)?;
                    let typed = self.base.value.clone();
                    self.base.value = match on_blocking_thread(move || service.hash(&typed)).await {
                        Ok(hash) => hash,
                        Err(error) => {
                            // The algorithm's own words stay in the log: a
                            // custom hasher's may name a file or a secret.
                            if let Some(level) = crate::log::log_level!(forms.finalize) {
                                crate::runique_log!(level, field = %self.base.name, error = %error, "{}", t(runique_i18n::keys::framework::forms::log::FINALIZE_ERROR));
                            }
                            return Err(tf(
                                runique_i18n::keys::framework::forms::error::DATA_PASSWORD,
                                &[&self.base.name],
                            ));
                        }
                    };
                    self.submitted = false;
                    self.hashed = Some(self.base.value.clone());
                }
            }
        }
        Ok(())
    }
    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();

        // Prepare a "secured" version of the base.
        // Clearing is driven by `is_password`, not by `TextFormat`, so that
        // a field flagged as sensitive some other way than `SpecialField::password`
        // gets the same rule.
        let mut base_data = self.base.clone();
        if base_data.is_password() {
            base_data.value = String::new();
        }

        // Overrides the `field` of the base context: a password value must
        // never make its way back into the rendered HTML.
        context.insert("field", &base_data);
        context.insert("input_type", &self.base.type_field);

        if let Some(l) = &self.config.min_length {
            context.insert("min_length", &l.value);
        }
        if let Some(l) = &self.config.max_length {
            context.insert("max_length", &l.value);
        }

        if let Some(rows) = self.base.extra_context.get("rows").and_then(|r| r.as_u64()) {
            context.insert("rows", &rows);
        }

        self.render_template(tera, &context)
    }
}
