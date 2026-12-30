//! Hidden field `HiddenField` for non-displayed data (tokens, internal IDs).
use async_trait::async_trait;
use sea_orm::{
    Value,
    sea_query::{ColumnType, StringLen},
};
use serde::Serialize;
use subtle::ConstantTimeEq;
use tera::{Context, TeraResult};

use crate::{
    component::keys::form::FieldKey,
    forms::{
        config::field_config::{FieldConfig, hidden},
        constants::FORM_NAME_KEY,
        data::column_family::{is_integer, is_text},
        data::column_value::read_field,
        traits::form_field::FormField,
    },
    translation::t,
};

/// Hidden input field. Used internally for CSRF tokens; also available for opaque data
/// that should be submitted with the form but not displayed to the user.
#[derive(Clone, Serialize)]
pub struct HiddenField {
    pub base: FieldConfig,
    /// Expected session token (for CSRF validation). Never serialized.
    #[serde(skip)]
    pub expected_value: Option<String>,
}

/// Written by hand: the expected token never reaches a log.
impl std::fmt::Debug for HiddenField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HiddenField")
            .field("base", &self.base)
            .field(
                "expected_value",
                &self.expected_value.as_deref().map(hidden),
            )
            .finish()
    }
}

impl HiddenField {
    /// Specific constructor for a CSRF hidden field
    pub fn new_csrf() -> Self {
        Self {
            base: FieldConfig::with_key("csrf_token", "hidden", FieldKey::Csrf),
            expected_value: None,
        }
    }

    /// Generic constructor for a hidden field
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::with_key(name, "hidden", FieldKey::Hidden),
            expected_value: None,
        }
    }

    /// Sets the expected value for validation (session token)
    pub fn set_expected_value(&mut self, expected: &str) {
        self.expected_value = Some(expected.to_string());
    }
}

field_base!(HiddenField, label);

/// What the hidden component reads besides the field.
#[derive(Serialize)]
struct HiddenContext<'a> {
    input_type: &'a str,
}

/// All the form name's component reads.
#[derive(Serialize)]
struct FormNameContext<'a> {
    field: FormName<'a>,
}

#[derive(Serialize)]
struct FormName<'a> {
    name: &'a str,
    /// Left out when empty: the template reads it unconditionally, so Tera
    /// fails the render instead of shipping a nameless form whose submissions
    /// would never validate.
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<&'a str>,
}

/// Hidden field carrying the form's name, set by `ValidationForm::try_form`.
/// Registered in every form; never filled from the request nor stored.
#[derive(Clone, Serialize, Debug)]
pub struct FormNameField {
    pub base: FieldConfig,
}

impl FormNameField {
    pub fn new() -> Self {
        Self {
            base: FieldConfig::with_key(FORM_NAME_KEY, "hidden", FieldKey::FormName),
        }
    }
}

impl Default for FormNameField {
    fn default() -> Self {
        Self::new()
    }
}

field_base!(FormNameField);

#[async_trait]
impl FormField for FormNameField {
    /// It names the form, it fills no column.
    fn accepts_column(&self, _column: &sea_orm::sea_query::ColumnType) -> bool {
        false
    }

    fn to_value(&self) -> Result<Option<Value>, String> {
        Ok(None)
    }

    async fn check(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// The name and the value alone, without the context of the other fields.
    fn base_context(&self) -> TeraResult<Context> {
        let value = self.base.value.as_str();
        Context::from_serialize(&FormNameContext {
            field: FormName {
                name: &self.base.name,
                value: (!value.is_empty()).then_some(value),
            },
        })
    }
}

/// HoneypotField - invisible anti-bot trap field
#[derive(Clone, Serialize, Debug)]
pub struct HoneypotField {
    pub base: FieldConfig,
}

impl HoneypotField {
    /// Creates a honeypot field with the given name. Always validates as
    /// `true`: the anti-bot middleware, not the field itself, checks
    /// whether it was filled in and rejects the submission.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::with_key(name, "text", FieldKey::Honeypot),
        }
    }
}

field_base!(HoneypotField);

#[async_trait]
impl FormField for HoneypotField {
    /// It catches robots, it fills no column.
    fn accepts_column(&self, _column: &sea_orm::sea_query::ColumnType) -> bool {
        false
    }

    /// A trap for bots: never stored.
    fn to_value(&self) -> Result<Option<Value>, String> {
        Ok(None)
    }

    async fn check(&mut self) -> Result<(), String> {
        Ok(())
    }
}

#[async_trait]
impl FormField for HiddenField {
    /// Code sets a hidden value, not the user: any column a form can fill.
    fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
        use sea_orm::sea_query::ColumnType as C;
        is_text(column)
            || is_integer(column)
            || matches!(column, C::Uuid | C::Boolean | C::Decimal(_))
    }

    /// Stored only when given a column: the CSRF token, say, never is.
    fn to_value(&self) -> Result<Option<Value>, String> {
        if self.base.column_type.is_none() {
            return Ok(None);
        }
        read_field(
            &self.base,
            &self.base.value,
            ColumnType::String(StringLen::None),
        )
    }

    async fn check(&mut self) -> Result<(), String> {
        self.base
            .check_required(runique_i18n::keys::framework::forms::error::REQUIRED)?;
        // For a CSRF field, check that the value matches the expected one
        if self.base.name == "csrf_token"
            && let Some(expected) = &self.expected_value
        {
            if self.base.value.trim().is_empty() {
                return Err(t(runique_i18n::keys::framework::csrf::error::MISSING).to_string());
            }

            // ct_eq: constant-time comparison — prevents an attacker
            // guessing the token byte by byte via response time
            if !bool::from(self.base.value.as_bytes().ct_eq(expected.as_bytes())) {
                return Err(t(runique_i18n::keys::framework::csrf::error::INVALID).to_string());
            }
        }

        Ok(())
    }

    fn own_context(&self) -> TeraResult<Context> {
        Context::from_serialize(&HiddenContext {
            input_type: &self.base.type_field,
        })
    }
}
