//! A field's configuration: `FieldConfig`, common to every field, and what
//! the text and numeric fields add to it.
use std::{collections::HashMap, fmt};

use sea_orm::sea_query::ColumnType;
use serde::{Deserialize, Serialize, Serializer, ser::SerializeStruct};

use super::{BoolChoice, Limit};
use crate::{
    component::form::{Field, FieldKey},
    utils::aliases::{JsonMap, StrMap},
};

/// Common configuration for a form field (name, label, value, error, HTML attributes).
///
/// `Debug` never shows the value, whatever the field. Serialized, a password's
/// value is empty; the others keep theirs, which the templates show.
#[derive(Deserialize, Clone)]
pub struct FieldConfig {
    pub name: String,
    pub label: String,
    pub value: String,
    pub placeholder: String,
    pub is_required: BoolChoice,
    /// Shown, never written: the field is sent, so its value could be forged.
    #[serde(default)]
    pub readonly: BoolChoice,
    /// Shown, never written: the browser doesn't send the field.
    #[serde(default)]
    pub disabled: BoolChoice,
    pub error: Option<String>,
    pub type_field: String,
    pub html_attributes: StrMap,
    /// What renders the field.
    pub(crate) component: FieldKey,
    pub extra_context: JsonMap,
    /// Field whose value must **never** leak out: not in the rendered widget,
    /// not in an audit trail, not in an admin view.
    ///
    /// Private, with no way to turn it back off: the only way to set it is
    /// [`FieldConfig::mark_password`]; there's no way to unset it. Read via
    /// [`FieldConfig::is_password`], which also returns `true` for any field of
    /// type `password`, so a sensitive field stays protected even if no one
    /// thought to set the flag.
    #[serde(default)]
    is_password: bool,
    /// The column this field is stored in, set by
    /// [`FormField::apply_column_type`](crate::forms::traits::form_field::FormField::apply_column_type). `None`: a field no column was given
    /// to (a form without a model, a confirmation, a captcha).
    #[serde(skip)]
    pub column_type: Option<ColumnType>,
    /// Name of the form this field belongs to, set by `try_form`: prefixes the
    /// field's HTML `id` (`id_{form}-{field}`), unique across forms on a page.
    #[serde(skip)]
    pub form_name: Option<&'static str>,
    /// The request's CSP nonce, set by `Forms::set_csp_nonce`: for a component
    /// that brings its own script (the color field's).
    #[serde(skip)]
    pub(crate) csp_nonce: Option<String>,
}

impl fmt::Debug for FieldConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FieldConfig")
            .field("name", &self.name)
            .field("label", &self.label)
            .field("value", &hidden(&self.value))
            .field("placeholder", &self.placeholder)
            .field("is_required", &self.is_required)
            .field("readonly", &self.readonly)
            .field("disabled", &self.disabled)
            .field("error", &self.error)
            .field("type_field", &self.type_field)
            .field("html_attributes", &self.html_attributes)
            .field("component", &self.component)
            .field("extra_context", &self.extra_context)
            .field("is_password", &self.is_password)
            .field("column_type", &self.column_type)
            .field("form_name", &self.form_name)
            .field("csp_nonce", &self.csp_nonce)
            .finish()
    }
}

/// What `Debug` shows of a value: whether there is one.
pub(crate) fn hidden(value: &str) -> &'static str {
    if value.is_empty() { "" } else { "***" }
}

impl Serialize for FieldConfig {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let value = if self.is_password() { "" } else { &self.value };
        let mut state = serializer.serialize_struct("FieldConfig", 13)?;
        state.serialize_field("name", &self.name)?;
        state.serialize_field("label", &self.label)?;
        state.serialize_field("value", value)?;
        state.serialize_field("placeholder", &self.placeholder)?;
        state.serialize_field("is_required", &self.is_required)?;
        state.serialize_field("readonly", &self.readonly)?;
        state.serialize_field("disabled", &self.disabled)?;
        state.serialize_field("error", &self.error)?;
        state.serialize_field("type_field", &self.type_field)?;
        state.serialize_field("html_attributes", &self.html_attributes)?;
        state.serialize_field("component", &self.component)?;
        state.serialize_field("extra_context", &self.extra_context)?;
        state.serialize_field("is_password", &self.is_password)?;
        state.end()
    }
}

impl FieldConfig {
    /// Creates a config with the given name, semantic `type_field` (e.g. `"text"`,
    /// `"password"`), and the `component` that renders it. `is_password` is derived from
    /// `type_field` here, so a `"password"` type is always protected from the start.
    pub fn new(name: &str, type_field: &str, component: Field) -> Self {
        Self::with_key(name, type_field, FieldKey::Open(component))
    }

    /// `new` for any key, the closed ones included.
    pub(crate) fn with_key(name: &str, type_field: &str, component: FieldKey) -> Self {
        Self {
            name: name.to_string(),
            label: String::new(),
            value: String::new(),
            placeholder: String::new(),
            is_required: BoolChoice::default(),
            readonly: BoolChoice::default(),
            disabled: BoolChoice::default(),
            error: None,
            type_field: type_field.to_string(),
            html_attributes: HashMap::new(),
            component,
            extra_context: HashMap::new(),
            // Derived from the type right at construction: any `password` field,
            // whatever constructor was used, is born protected. The flag can
            // therefore never be missed by omission.
            is_password: type_field == "password",
            column_type: None,
            form_name: None,
            csp_nonce: None,
        }
    }

    /// `true` if this field's value must never be exposed.
    ///
    /// The type wins over the flag: even if the field was built by hand without
    /// going through `mark_password`, a `type_field` of `password` is enough to
    /// protect it.
    #[must_use]
    pub fn is_password(&self) -> bool {
        self.is_password || self.type_field == "password"
    }

    /// Marks the field as carrying a secret (API key, token…).
    ///
    /// One-way, on purpose: there is no reverse operation. A field declared
    /// sensitive can't stop being sensitive along the way, which rules out any
    /// code path accidentally "unmasking" it.
    pub fn mark_password(&mut self) {
        self.is_password = true;
    }
}

/// Length constraints for text-like fields (min/max character length).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct TextConfig {
    pub max_length: Option<Limit<u32>>,
    pub min_length: Option<Limit<u32>>,
}

/// Per-kind numeric validation state. Which variant a field holds depends on
/// its semantic (integer, float, decimal, percent, or a stepped range slider);
/// [`NumericField::min`](crate::forms::fields::NumericField::min) and `::max`
/// match on it to update the right bound representation.
#[derive(Clone, Serialize, Debug)]
pub enum NumericConfig {
    Integer {
        min: Option<i64>,
        max: Option<i64>,
    },
    Float {
        value: Option<MinMax>,
    },
    Decimal {
        value: Option<MinMax>,
    },
    /// Bounded `0.0..=100.0` by default (see [`NumericField::percent`](crate::forms::fields::NumericField::percent)).
    Percent {
        value: MinMax,
    },
    /// Backs an `<input type="range">`; `default` is the initial value and
    /// `step` the increment.
    Range {
        value: MinMax,
        default: f64,
        step: f64,
    },
}

/// The bounds a field accepts: lengths for text, values for numbers. Read
/// after `customize` to check it didn't loosen what the model declares.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct FieldBounds {
    pub min_length: Option<u32>,
    pub max_length: Option<u32>,
    pub min_int: Option<i64>,
    pub max_int: Option<i64>,
    pub min_float: Option<f64>,
    pub max_float: Option<f64>,
    /// A decimal's digits after the point.
    pub max_decimal_places: Option<usize>,
    /// A decimal's digits before the point.
    pub max_integer_digits: Option<usize>,
}

/// An inclusive `min..=max` bound used by [`NumericConfig`] variants.
/// Serialized, a bound nobody declared is `null`: no `min`/`max` to render.
#[derive(Clone, Serialize, Debug)]
pub struct MinMax {
    #[serde(serialize_with = "declared_bound")]
    pub min: f64,
    #[serde(serialize_with = "declared_bound")]
    pub max: f64,
}

/// The limits of `f64` (one bound given, not the other) and of `f32` (its
/// column's width) stand for "no bound".
fn declared_bound<S: Serializer>(bound: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    let limit = bound.abs();
    if limit == f64::MAX || limit == f64::from(f32::MAX) {
        serializer.serialize_none()
    } else {
        serializer.serialize_f64(*bound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(type_field: &str) -> FieldConfig {
        let mut field = FieldConfig::new("f", type_field, Field::Text);
        field.value = "typed-text".into();
        field
    }

    #[test]
    fn debug_shows_no_value() {
        for type_field in ["text", "hidden", "password"] {
            assert!(!format!("{:?}", field(type_field)).contains("typed-text"));
        }
    }

    #[test]
    fn only_a_password_is_serialized_without_its_value() {
        let shown = |field: &FieldConfig| serde_json::to_value(field).unwrap()["value"].clone();
        assert_eq!(shown(&field("text")), "typed-text");
        assert_eq!(shown(&field("password")), "");
        let mut key = field("text");
        key.mark_password();
        assert_eq!(shown(&key), "");
    }

    /// A field added to the struct must be added to `Serialize` too.
    #[test]
    fn what_is_serialized_is_read_back() {
        let json = serde_json::to_value(field("text")).unwrap();
        let read: FieldConfig = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(serde_json::to_value(read).unwrap(), json);
    }
}
