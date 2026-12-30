//! Special fields: `ColorField`, `UUIDField`, `IPAddressField`, `JSONField`, `SlugField`.
use std::{borrow::Cow, net::IpAddr};

use async_trait::async_trait;
use sea_orm::sea_query::ColumnType;
use serde::Serialize;
use serde_json::json;
use tera::{Context, TeraResult};
use uuid::Uuid;

use crate::{
    component::keys::form::Field,
    forms::{
        config::field_config::FieldConfig, data::column_value::read_field,
        traits::form_field::FormField,
    },
    translation::{t, tf},
};

/// What the color component reads besides the field.
#[derive(Serialize)]
struct ColorContext<'a> {
    /// Left out when unset, like the component's own default.
    #[serde(skip_serializing_if = "Option::is_none")]
    csp_nonce: Option<&'a str>,
}

/// What the special component reads besides the field.
#[derive(Serialize)]
struct HintContext {
    field_hint: Cow<'static, str>,
}

/// What the special component reads for JSON.
#[derive(Serialize)]
struct JsonContext {
    field_hint: Cow<'static, str>,
    /// Number of lines
    rows: u64,
}

/// The context of a field that only shows the hint of `key`.
fn hint_context(key: &str) -> TeraResult<Context> {
    Context::from_serialize(&HintContext { field_hint: t(key) })
}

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
    stored_as_text!();

    async fn check(&mut self) -> Result<(), String> {
        let Some(val) = self
            .base
            .filled(runique_i18n::keys::framework::forms::error::REQUIRED)?
        else {
            return Ok(());
        };
        // Validate the hexadecimal format #RRGGBB or #RGB
        let Some(hex) = val.strip_prefix('#') else {
            return Err(t(runique_i18n::keys::framework::forms::error::COLOR_NO_HASH).into_owned());
        };
        if hex.len() != 6 && hex.len() != 3 {
            return Err(t(runique_i18n::keys::framework::forms::error::COLOR_INVALID).into_owned());
        }
        if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(t(runique_i18n::keys::framework::forms::error::COLOR_BAD_HEX).into_owned());
        }
        Ok(())
    }

    fn own_context(&self) -> TeraResult<Context> {
        Context::from_serialize(&ColorContext {
            csp_nonce: self.base.csp_nonce.as_deref(),
        })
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
    stored_as_text!();

    async fn check(&mut self) -> Result<(), String> {
        let Some(val) = self
            .base
            .filled(runique_i18n::keys::framework::forms::error::REQUIRED)?
        else {
            return Ok(());
        };
        // Letters, numbers, dashes, underscores
        let (accepted, refusal): (fn(char) -> bool, _) = match self.allow_unicode {
            true => (
                char::is_alphanumeric,
                runique_i18n::keys::framework::forms::error::SLUG_UNICODE_INVALID,
            ),
            false => (
                |c| c.is_ascii_alphanumeric(),
                runique_i18n::keys::framework::forms::error::SLUG_INVALID,
            ),
        };
        if !val.chars().all(|c| accepted(c) || matches!(c, '-' | '_')) {
            return Err(t(refusal).into_owned());
        }

        // Must not start or end with a dash
        if val.starts_with('-') || val.ends_with('-') {
            return Err(t(runique_i18n::keys::framework::forms::error::SLUG_NO_DASH).into_owned());
        }
        Ok(())
    }

    fn own_context(&self) -> TeraResult<Context> {
        hint_context(runique_i18n::keys::framework::forms::hint::SLUG)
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
        let Some(val) = self
            .base
            .filled(runique_i18n::keys::framework::forms::error::REQUIRED)?
        else {
            return Ok(());
        };
        Uuid::parse_str(val)
            .map(|_| ())
            .map_err(|_| t(runique_i18n::keys::framework::forms::error::UUID_INVALID).into_owned())
    }

    fn own_context(&self) -> TeraResult<Context> {
        hint_context(runique_i18n::keys::framework::forms::hint::UUID)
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
        let Some(val) = self
            .base
            .filled(runique_i18n::keys::framework::forms::error::REQUIRED)?
        else {
            return Ok(());
        };
        serde_json::from_str::<serde_json::Value>(val)
            .map(|_| ())
            .map_err(|e| {
                tf(
                    runique_i18n::keys::framework::forms::error::JSON_INVALID,
                    &[&e],
                )
            })
    }

    fn own_context(&self) -> TeraResult<Context> {
        let rows = self.base.extra_context.get("rows");
        Context::from_serialize(&JsonContext {
            field_hint: t(runique_i18n::keys::framework::forms::hint::JSON),
            rows: rows.and_then(|rows| rows.as_u64()).unwrap_or(10),
        })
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
    stored_as_text!();

    async fn check(&mut self) -> Result<(), String> {
        let Some(val) = self
            .base
            .filled(runique_i18n::keys::framework::forms::error::REQUIRED)?
        else {
            return Ok(());
        };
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

    fn own_context(&self) -> TeraResult<Context> {
        hint_context(match self.version {
            IpVersion::Any => runique_i18n::keys::framework::forms::hint::IP,
            IpVersion::V4 => runique_i18n::keys::framework::forms::hint::IP_V4,
            IpVersion::V6 => runique_i18n::keys::framework::forms::hint::IP_V6,
        })
    }
}
