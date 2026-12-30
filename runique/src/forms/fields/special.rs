//! Special fields: `ColorField`, `UUIDField`, `IPAddressField`, `JSONField`, `SlugField`.
use std::net::IpAddr;

use async_trait::async_trait;
use sea_orm::sea_query::ColumnType;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    aliases::ATera,
    component::keys::form::Field,
    forms::{
        config::field_config::FieldConfig, data::column_value::read_field,
        traits::form_field::FormField,
    },
    translation::{t, tf},
};

/// ColorField - HTML5 color selector
#[derive(Clone, Serialize, Debug)]
pub struct ColorField {
    pub base: FieldConfig,
}

impl ColorField {
    /// Creates a new color field rendered as an HTML5 `<input type="color">`.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "color", Field::Color),
        }
    }

    /// Sets the default color value. Only accepted if it matches the `#RGB` or
    /// `#RRGGBB` hex format; otherwise the value passed in is silently ignored.
    pub fn default_color(mut self, color: &str) -> Self {
        // Validate the hex format
        if color.starts_with('#') && (color.len() == 7 || color.len() == 4) {
            self.base.value = color.to_string();
        }
        self
    }
}

field_base!(ColorField, label, required);

#[async_trait]
impl FormField for ColorField {
    fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
        crate::forms::data::column_family::is_text(column)
    }

    fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
        crate::forms::fields::read_text_field(&self.base)
    }

    async fn check(&mut self) -> Result<(), String> {
        self.base
            .check_required(runique_i18n::keys::framework::forms::error::REQUIRED)?;
        let val = self.base.value.trim();

        if !val.is_empty() {
            // Validate the hexadecimal format #RRGGBB or #RGB
            if !val.starts_with('#') {
                return Err(
                    t(runique_i18n::keys::framework::forms::error::COLOR_NO_HASH).to_string(),
                );
            }

            let hex = &val[1..];
            if hex.len() != 6 && hex.len() != 3 {
                return Err(
                    t(runique_i18n::keys::framework::forms::error::COLOR_INVALID).to_string(),
                );
            }

            if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(
                    t(runique_i18n::keys::framework::forms::error::COLOR_BAD_HEX).to_string(),
                );
            }
        }

        Ok(())
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();
        // Left out when unset, like the component's own default.
        if let Some(nonce) = &self.base.csp_nonce {
            context.insert("csp_nonce", nonce);
        }

        self.render_template(tera, &context)
    }
}

/// SlugField - Field for URL-friendly slugs
#[derive(Clone, Serialize, Debug)]
pub struct SlugField {
    pub base: FieldConfig,
    /// When `true`, allows unicode letters and digits in the slug in addition
    /// to `-` and `_`; when `false` (the default), only ASCII alphanumerics are allowed.
    pub allow_unicode: bool,
}

field_base!(SlugField, label, required, placeholder);

impl SlugField {
    /// Creates a new slug field with ASCII-only validation by default.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "text", Field::Special),
            allow_unicode: false,
        }
    }

    /// Enables unicode letters and digits in slug validation, instead of
    /// restricting to ASCII alphanumerics.
    pub fn allow_unicode(mut self) -> Self {
        self.allow_unicode = true;
        self
    }
}

#[async_trait]
impl FormField for SlugField {
    fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
        crate::forms::data::column_family::is_text(column)
    }

    fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
        crate::forms::fields::read_text_field(&self.base)
    }

    async fn check(&mut self) -> Result<(), String> {
        self.base
            .check_required(runique_i18n::keys::framework::forms::error::REQUIRED)?;
        let val = self.base.value.trim();

        if !val.is_empty() {
            // Slug validation
            if self.allow_unicode {
                // Unicode slug: letters, numbers, dashes, underscores
                let valid = val
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '-' || c == '_');
                if !valid {
                    return Err(t(
                        runique_i18n::keys::framework::forms::error::SLUG_UNICODE_INVALID,
                    )
                    .to_string());
                }
            } else {
                // ASCII slug only
                let valid = val
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
                if !valid {
                    return Err(
                        t(runique_i18n::keys::framework::forms::error::SLUG_INVALID).to_string()
                    );
                }
            }

            // Must not start or end with a dash
            if val.starts_with('-') || val.ends_with('-') {
                return Err(
                    t(runique_i18n::keys::framework::forms::error::SLUG_NO_DASH).to_string()
                );
            }
        }

        Ok(())
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();
        context.insert(
            "field_hint",
            &t(runique_i18n::keys::framework::forms::hint::SLUG).to_string(),
        );

        self.render_template(tera, &context)
    }
}

/// UUIDField - Field for UUID identifiers
#[derive(Clone, Serialize, Debug)]
pub struct UUIDField {
    pub base: FieldConfig,
}

impl UUIDField {
    /// Creates a new UUID field rendered as a plain text input.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "text", Field::Special),
        }
    }
}

field_base!(UUIDField, label, required, placeholder);

#[async_trait]
impl FormField for UUIDField {
    fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
        matches!(column, sea_orm::sea_query::ColumnType::Uuid)
    }

    fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
        read_field(&self.base, self.base.value.trim(), ColumnType::Uuid)
    }

    async fn check(&mut self) -> Result<(), String> {
        self.base
            .check_required(runique_i18n::keys::framework::forms::error::REQUIRED)?;
        let val = self.base.value.trim();

        if !val.is_empty() {
            // Validate the UUID format
            if Uuid::parse_str(val).is_err() {
                return Err(
                    t(runique_i18n::keys::framework::forms::error::UUID_INVALID).to_string()
                );
            }
        }

        Ok(())
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();
        context.insert(
            "field_hint",
            &t(runique_i18n::keys::framework::forms::hint::UUID).to_string(),
        );

        self.render_template(tera, &context)
    }
}

/// JSONField - Textarea with JSON validation
#[derive(Clone, Serialize, Debug)]
pub struct JSONField {
    pub base: FieldConfig,
}

impl JSONField {
    /// Creates a new JSON field rendered as a textarea.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "textarea", Field::Special),
        }
    }

    /// Sets the number of visible rows on the rendered textarea (defaults to 10 if never set).
    pub fn rows(mut self, rows: usize) -> Self {
        self.base
            .extra_context
            .insert("rows".to_string(), json!(rows));
        self
    }
}

field_base!(JSONField, label, required, placeholder);

#[async_trait]
impl FormField for JSONField {
    /// An array is typed as a JSON list.
    fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
        use sea_orm::sea_query::ColumnType as C;
        match column {
            C::Json | C::JsonBinary => true,
            C::Array(item) => {
                matches!(
                    item.as_ref(),
                    C::Text | C::Integer | C::DateTime | C::Enum { .. }
                )
            }
            _ => false,
        }
    }

    fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
        read_field(&self.base, self.base.value.trim(), ColumnType::Json)
    }

    /// The column's JSON as it is: a text alone keeps its quotes, without which
    /// `"abc"` is no JSON and `"12"` reads as a number.
    fn set_stored_value(&mut self, stored: &serde_json::Value) {
        if !stored.is_null() {
            self.set_value(&stored.to_string());
        }
    }

    async fn check(&mut self) -> Result<(), String> {
        self.base
            .check_required(runique_i18n::keys::framework::forms::error::REQUIRED)?;
        let val = self.base.value.trim();

        if !val.is_empty() {
            // Validate the JSON
            if let Err(e) = serde_json::from_str::<serde_json::Value>(val) {
                return Err(tf(
                    runique_i18n::keys::framework::forms::error::JSON_INVALID,
                    &[&e],
                ));
            }
        }

        Ok(())
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();
        context.insert(
            "field_hint",
            &t(runique_i18n::keys::framework::forms::hint::JSON).to_string(),
        );
        // Number of lines
        let rows = self
            .base
            .extra_context
            .get("rows")
            .and_then(|r| r.as_u64().map(|v| v as usize))
            .unwrap_or(10);
        context.insert("rows", &rows);

        self.render_template(tera, &context)
    }
}

/// The IP versions an [`IPAddressField`] accepts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum IpVersion {
    #[default]
    Any,
    V4,
    V6,
}

/// IPAddressField - IP address validation (v4 or v6)
#[derive(Clone, Serialize, Debug)]
pub struct IPAddressField {
    pub base: FieldConfig,
    /// The versions accepted. Set via [`IPAddressField::ipv4_only`] and
    /// [`IPAddressField::ipv6_only`].
    pub version: IpVersion,
}

impl IPAddressField {
    /// Creates a new IP address field accepting both IPv4 and IPv6 by default.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "text", Field::Special),
            version: IpVersion::Any,
        }
    }

    /// Restricts validation to IPv4 addresses only.
    pub fn ipv4_only(mut self) -> Self {
        self.version = IpVersion::V4;
        self
    }

    /// Restricts validation to IPv6 addresses only.
    pub fn ipv6_only(mut self) -> Self {
        self.version = IpVersion::V6;
        self
    }
}

field_base!(IPAddressField, label, required, placeholder);

#[async_trait]
impl FormField for IPAddressField {
    fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
        crate::forms::data::column_family::is_text(column)
    }

    fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
        crate::forms::fields::read_text_field(&self.base)
    }

    async fn check(&mut self) -> Result<(), String> {
        self.base
            .check_required(runique_i18n::keys::framework::forms::error::REQUIRED)?;
        let val = self.base.value.trim();
        if val.is_empty() {
            return Ok(());
        }
        let ip = val
            .parse::<IpAddr>()
            .map_err(|_| t(runique_i18n::keys::framework::forms::error::IP_INVALID).into_owned())?;
        let refusal = match self.version {
            IpVersion::V4 if ip.is_ipv6() => runique_i18n::keys::framework::forms::error::IPV4_ONLY,
            IpVersion::V6 if ip.is_ipv4() => runique_i18n::keys::framework::forms::error::IPV6_ONLY,
            _ => return Ok(()),
        };
        Err(t(refusal).into_owned())
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();

        let hint = match self.version {
            IpVersion::Any => runique_i18n::keys::framework::forms::hint::IP,
            IpVersion::V4 => runique_i18n::keys::framework::forms::hint::IP_V4,
            IpVersion::V6 => runique_i18n::keys::framework::forms::hint::IP_V6,
        };
        context.insert("field_hint", &t(hint));

        self.render_template(tera, &context)
    }
}
