//! Numeric fields: `NumericField` (integer, decimal) with min/max validation and precision.
use std::{cmp::Ordering, fmt::Display};

use async_trait::async_trait;
use runique_i18n::keys::framework::forms::error;
use rust_decimal::{Decimal, prelude::ToPrimitive};
use sea_orm::Value;
use serde::Serialize;
use tera::{Context, TeraResult};

use crate::{
    component::keys::form::Field,
    forms::{config::field_config::*, data::column_value::read_field, traits::form_field::*},
    translation::{t, tf},
};

/// What the number component reads besides the field.
#[derive(Serialize)]
struct NumberContext<'a> {
    config: &'a NumericConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    field_hint: Option<String>,
}

/// Numeric input (integer, decimal, float, percent, or range slider).
/// Construct with [`NumericField::integer`], [`::decimal`](NumericField::decimal),
/// [`::float`](NumericField::float), [`::percent`](NumericField::percent),
/// or [`::range`](NumericField::range).
#[derive(Clone, Serialize, Debug)]
pub struct NumericField {
    pub base: FieldConfig,
    pub config: NumericConfig,
    pub min_digits: Option<usize>,
    pub max_digits: Option<usize>,
    /// Digits allowed before the point: a decimal column's precision minus
    /// its scale (`decimal_len`).
    pub max_integer_digits: Option<usize>,
    /// The message given to `min`, shown instead of the default error.
    pub min_message: Option<String>,
    /// The message given to `max`, shown instead of the default error.
    pub max_message: Option<String>,
    /// What the Rust field behind an integer can hold (`integer_in`); `i64`
    /// otherwise. Checked before the `min`/`max` the developer adds.
    #[serde(skip)]
    pub int_range: Option<(i128, i128)>,
}

field_base!(NumericField, label, required, placeholder);

impl NumericField {
    fn create(name: &str, type_field: &str, config: NumericConfig) -> Self {
        Self {
            base: FieldConfig::new(name, type_field, Field::Number),
            config,
            min_digits: None,
            max_digits: None,
            max_integer_digits: None,
            min_message: None,
            max_message: None,
            int_range: None,
        }
    }
    /// Holds the value to its `DECIMAL(max_digits, decimal_places)` column:
    /// at most `decimal_places` digits after the point, the rest before it.
    /// A tighter `digits(..)` already set is kept.
    pub fn decimal_len(mut self, max_digits: u32, decimal_places: u32) -> Self {
        self.tighten_decimal_len(max_digits, decimal_places);
        self
    }

    fn tighten_decimal_len(&mut self, max_digits: u32, decimal_places: u32) {
        let places = decimal_places as usize;
        let integer_digits = max_digits.saturating_sub(decimal_places) as usize;
        self.max_digits = Some(self.max_digits.map_or(places, |m| m.min(places)));
        self.max_integer_digits = Some(
            self.max_integer_digits
                .map_or(integer_digits, |m| m.min(integer_digits)),
        );
    }
    /// Constrains the number of decimal digits (e.g. `digits(2, 4)` for `12.34` to `12.3456`).
    pub fn digits(mut self, min: usize, max: usize) -> Self {
        self.min_digits = Some(min);
        self.max_digits = Some(max);
        self
    }
    /// Integer input (`i64` range). No decimal part allowed.
    pub fn integer(name: &str) -> Self {
        Self::create(
            name,
            "number",
            NumericConfig::Integer {
                min: None,
                max: None,
            },
        )
    }

    /// Integer input limited to `min..=max`: what the Rust field it's saved
    /// into can hold (`-128..=127` for an `i8`, `0..=u64::MAX` for a `u64`).
    pub fn integer_in(name: &str, min: i128, max: i128) -> Self {
        let mut field = Self::integer(name);
        field.int_range = Some((min, max));
        field
    }

    /// Floating-point input (`f64`). Accepts `,` as decimal separator.
    pub fn float(name: &str) -> Self {
        Self::create(
            name,
            "number",
            NumericConfig::Float {
                value: MinMax::default(),
            },
        )
    }

    /// Decimal input (arbitrary precision via `rust_decimal`). Accepts `,` as decimal separator.
    pub fn decimal(name: &str) -> Self {
        Self::create(
            name,
            "number",
            NumericConfig::Decimal {
                value: MinMax::default(),
            },
        )
    }

    /// Percentage input. Valid range: `0.0–100.0`.
    pub fn percent(name: &str) -> Self {
        Self::create(
            name,
            "number",
            NumericConfig::Percent {
                value: SliderBounds {
                    min: 0.0,
                    max: 100.0,
                },
            },
        )
    }

    /// Range slider `<input type="range">`. `default` is the initial value.
    pub fn range(name: &str, min: f64, max: f64, default: f64) -> Self {
        let mut field = Self::create(
            name,
            "range",
            NumericConfig::Range {
                value: SliderBounds { min, max },
                default,
                step: 1.0,
            },
        );
        field.base.value = default.to_string();
        field
    }

    /// Minimum accepted value. `msg` overrides the default error (pass `""` for default).
    pub fn min(mut self, val: f64, msg: &str) -> Self {
        match &mut self.config {
            NumericConfig::Integer { min, .. } => *min = Some(val as i64),
            NumericConfig::Float { value } | NumericConfig::Decimal { value } => {
                value.min = Some(val);
            }
            NumericConfig::Percent { value } | NumericConfig::Range { value, .. } => {
                value.min = val;
            }
        }
        if !msg.is_empty() {
            self.min_message = Some(msg.to_string());
        }
        self
    }

    /// Maximum accepted value. `msg` overrides the default error (pass `""` for default).
    pub fn max(mut self, val: f64, msg: &str) -> Self {
        match &mut self.config {
            NumericConfig::Integer { max, .. } => *max = Some(val as i64),
            NumericConfig::Float { value } | NumericConfig::Decimal { value } => {
                value.max = Some(val);
            }
            NumericConfig::Percent { value } | NumericConfig::Range { value, .. } => {
                value.max = val;
            }
        }
        if !msg.is_empty() {
            self.max_message = Some(msg.to_string());
        }
        self
    }

    /// `min` with an integer bound, kept exact on an integer field: through
    /// `f64`, a bound past 2^53 would be rounded.
    pub fn min_i64(self, val: i64, msg: &str) -> Self {
        let mut field = self.min(val as f64, msg);
        if let NumericConfig::Integer { min, .. } = &mut field.config {
            *min = Some(val);
        }
        field
    }

    /// `max` with an integer bound, kept exact on an integer field.
    pub fn max_i64(self, val: i64, msg: &str) -> Self {
        let mut field = self.max(val as f64, msg);
        if let NumericConfig::Integer { max, .. } = &mut field.config {
            *max = Some(val);
        }
        field
    }

    /// Step increment for range sliders.
    pub fn step(mut self, s: f64) -> Self {
        if let NumericConfig::Range { step, .. } = &mut self.config {
            *step = s;
        }
        self
    }
}

impl NumericField {
    /// The message given to `min` / `max` for this bound, else the default.
    fn bound_message(custom: &Option<String>, default: impl FnOnce() -> String) -> String {
        custom.clone().unwrap_or_else(default)
    }

    /// Refuses a value under `min` or over `max`, with that bound's message.
    /// `order` places the value against a bound.
    fn check_between<T: Display>(
        &self,
        min: Option<T>,
        max: Option<T>,
        order: impl Fn(&T) -> Option<Ordering>,
    ) -> Result<(), String> {
        let refusal = |custom, key, bound| Self::bound_message(custom, || tf(key, &[bound]));
        match (min, max) {
            (Some(min), _) if order(&min) == Some(Ordering::Less) => {
                Err(refusal(&self.min_message, error::MIN_VALUE, min))
            }
            (_, Some(max)) if order(&max) == Some(Ordering::Greater) => {
                Err(refusal(&self.max_message, error::MAX_VALUE, max))
            }
            _ => Ok(()),
        }
    }

    /// `value` as it is saved, once its digits and its bounds are checked; the
    /// message to show otherwise.
    fn checked_value(&self, value: String) -> Result<String, String> {
        self.check_digits(&value)?;
        match &self.config {
            NumericConfig::Integer { min, max } => self.checked_integer(&value, *min, *max),
            NumericConfig::Decimal { value: range } => {
                self.check_decimal(&value, range)?;
                Ok(value)
            }
            NumericConfig::Float { value: range } => {
                self.check_float(&value, range)?;
                Ok(value)
            }
            NumericConfig::Percent { value: range } | NumericConfig::Range { value: range, .. } => {
                self.check_slider(&value, range)?;
                Ok(value)
            }
        }
    }

    /// The digits after the point, then those before it.
    fn check_digits(&self, value: &str) -> Result<(), String> {
        let (integer_part, decimals) = value.split_once('.').unwrap_or((value, ""));

        let min = self.min_digits.unwrap_or(0);
        if decimals.len() < min {
            return Err(tf(error::PRECISION_MIN, &[&min]));
        }
        let max = self.max_digits.unwrap_or(usize::MAX);
        if decimals.len() > max {
            return Err(tf(error::PRECISION_MAX, &[&max]));
        }

        let integer_digits = integer_part
            .trim_start_matches(['-', '+'])
            .trim_start_matches('0')
            .len();
        match self.max_integer_digits {
            Some(max) if integer_digits > max => Err(tf(error::INTEGER_DIGITS_MAX, &[&max])),
            _ => Ok(()),
        }
    }

    fn checked_integer(
        &self,
        value: &str,
        min: Option<i64>,
        max: Option<i64>,
    ) -> Result<String, String> {
        let v = value
            .parse::<i128>()
            .map_err(|_| t(error::INTEGER_REQUIRED).into_owned())?;
        let (lo, hi) = self.int_range.unwrap_or((i64::MIN.into(), i64::MAX.into()));
        let lo = min.map_or(lo, |m| lo.max(m.into()));
        let hi = max.map_or(hi, |m| hi.min(m.into()));
        self.check_between(Some(lo), Some(hi), |bound| Some(v.cmp(bound)))?;
        Ok(v.to_string())
    }

    /// A decimal is read the way it's saved (`Decimal`, exact, no exponent),
    /// not as an `f64` that would accept `1e5` and round.
    fn check_decimal(&self, value: &str, range: &MinMax) -> Result<(), String> {
        let v = Decimal::from_str_exact(value).map_err(|_| Self::not_a_number())?;
        self.check_between(range.min, range.max, |bound| {
            match Decimal::from_str_exact(&bound.to_string()) {
                Ok(bound) => Some(v.cmp(&bound)),
                // Too large or too fine for a `Decimal`: placed as an `f64`.
                Err(_) => v.to_f64()?.partial_cmp(bound),
            }
        })
    }

    fn check_float(&self, value: &str, range: &MinMax) -> Result<(), String> {
        let v = value
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(Self::not_a_number)?;
        let mut range = *range;
        // An `f32` column turns anything past `f32::MAX` into an infinity it
        // refuses: the field says so instead of the write failing.
        if let Some(sea_orm::sea_query::ColumnType::Float) = self.base.column_type {
            let limit = f64::from(f32::MAX);
            range.min = Some(range.min.map_or(-limit, |min| min.max(-limit)));
            range.max = Some(range.max.map_or(limit, |max| max.min(limit)));
        }
        self.check_between(range.min, range.max, |bound| v.partial_cmp(bound))
    }

    /// A percentage or a slider: both bounds are always set.
    fn check_slider(&self, value: &str, range: &SliderBounds) -> Result<(), String> {
        match value.parse::<f64>() {
            Ok(v) if v >= range.min && v <= range.max => Ok(()),
            Ok(v) if v.is_finite() => {
                let custom = if v < range.min {
                    &self.min_message
                } else {
                    &self.max_message
                };
                Err(Self::bound_message(custom, Self::not_a_number))
            }
            _ => Err(Self::not_a_number()),
        }
    }

    fn not_a_number() -> String {
        t(error::NUMBER_INVALID).into_owned()
    }
}

// --- Trait Implementation ---
#[async_trait]
impl FormField for NumericField {
    fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
        use sea_orm::sea_query::ColumnType as C;
        match self.config {
            NumericConfig::Integer { .. } => crate::forms::data::column_family::is_integer(column),
            NumericConfig::Decimal { .. } => matches!(column, C::Decimal(_)),
            NumericConfig::Float { .. }
            | NumericConfig::Percent { .. }
            | NumericConfig::Range { .. } => matches!(column, C::Float | C::Double),
        }
    }

    /// An integer column bounds the field to its width, a decimal one to its
    /// precision and scale; never above what the field already allowed.
    fn apply_column_type(&mut self, column: &sea_orm::sea_query::ColumnType) {
        use sea_orm::sea_query::ColumnType as C;
        let width: Option<(i128, i128)> = match column {
            C::TinyInteger => Some((i8::MIN.into(), i8::MAX.into())),
            C::SmallInteger => Some((i16::MIN.into(), i16::MAX.into())),
            C::Integer => Some((i32::MIN.into(), i32::MAX.into())),
            C::BigInteger => Some((i64::MIN.into(), i64::MAX.into())),
            C::TinyUnsigned => Some((0, u8::MAX.into())),
            C::SmallUnsigned => Some((0, u16::MAX.into())),
            C::Unsigned => Some((0, u32::MAX.into())),
            C::BigUnsigned => Some((0, u64::MAX.into())),
            _ => None,
        };
        if let Some((min, max)) = width {
            let (min, max) = self
                .int_range
                .map_or((min, max), |(lo, hi)| (lo.max(min), hi.min(max)));
            self.set_type_bounds(min, max);
        }
        if let C::Decimal(Some((max_digits, decimal_places))) = column {
            self.tighten_decimal_len(*max_digits, *decimal_places);
        }
        self.base.column_type = Some(column.clone());
    }

    fn to_value(&self) -> Result<Option<Value>, String> {
        use sea_orm::sea_query::ColumnType as C;
        let default = match self.config {
            NumericConfig::Integer { .. } => C::BigInteger,
            NumericConfig::Decimal { .. } => C::Decimal(None),
            NumericConfig::Float { .. }
            | NumericConfig::Percent { .. }
            | NumericConfig::Range { .. } => C::Double,
        };
        read_field(&self.base, self.base.value.trim(), default)
    }

    fn bounds(&self) -> crate::forms::config::field_config::FieldBounds {
        use crate::forms::config::field_config::FieldBounds;
        match &self.config {
            NumericConfig::Integer { min, max } => FieldBounds {
                min_int: *min,
                max_int: *max,
                ..Default::default()
            },
            NumericConfig::Float { value } | NumericConfig::Decimal { value } => FieldBounds {
                min_float: value.min,
                max_float: value.max,
                max_decimal_places: self.max_digits,
                max_integer_digits: self.max_integer_digits,
                ..Default::default()
            },
            NumericConfig::Percent { value } | NumericConfig::Range { value, .. } => FieldBounds {
                min_float: Some(value.min),
                max_float: Some(value.max),
                ..Default::default()
            },
        }
    }

    fn set_type_bounds(&mut self, min: i128, max: i128) -> bool {
        if !matches!(self.config, NumericConfig::Integer { .. }) {
            return false;
        }
        self.int_range = Some((min, max));
        true
    }

    async fn check(&mut self) -> Result<(), String> {
        let Some(val) = self.base.filled(error::NUMBER_REQUIRED)? else {
            return Ok(());
        };
        // What gets saved is the value that was checked: the conversion after
        // validation parses this string again, without the `,` → `.` or the trim.
        self.base.value = self.checked_value(val.replace(',', "."))?;
        Ok(())
    }

    fn own_context(&self) -> TeraResult<Context> {
        let field_hint = match &self.config {
            NumericConfig::Percent { value } => Some(tf(
                runique_i18n::keys::framework::forms::hint::PERCENT,
                &[value.min, value.max],
            )),
            _ => None,
        };
        Context::from_serialize(&NumberContext {
            config: &self.config,
            field_hint,
        })
    }
}
