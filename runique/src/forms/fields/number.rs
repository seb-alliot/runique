//! Numeric fields: `NumericField` (integer, decimal) with min/max validation and precision.
use async_trait::async_trait;
use sea_orm::Value;
use serde::Serialize;

use crate::{
    component::form::Field,
    forms::{config::field_config::*, data::column_value::read_field, traits::form_field::*},
    translation::{t, tf},
    utils::aliases::ATera,
};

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
        Self::create(name, "number", NumericConfig::Float { value: None })
    }

    /// Decimal input (arbitrary precision via `rust_decimal`). Accepts `,` as decimal separator.
    pub fn decimal(name: &str) -> Self {
        Self::create(name, "number", NumericConfig::Decimal { value: None })
    }

    /// Percentage input. Valid range: `0.0–100.0`.
    pub fn percent(name: &str) -> Self {
        Self::create(
            name,
            "number",
            NumericConfig::Percent {
                value: MinMax {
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
                value: MinMax { min, max },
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
            NumericConfig::Float { value } | NumericConfig::Decimal { value, .. } => {
                if let Some(f) = value {
                    f.min = val;
                } else {
                    *value = Some(MinMax {
                        min: val,
                        max: f64::MAX,
                    });
                }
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
            NumericConfig::Float { value } | NumericConfig::Decimal { value, .. } => {
                if let Some(f) = value {
                    f.max = val;
                } else {
                    *value = Some(MinMax {
                        min: f64::MIN,
                        max: val,
                    });
                }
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
}

// --- Trait Implementation ---
#[async_trait]
impl FormField for NumericField {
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
        // An `f32` column turns anything past `f32::MAX` into an infinity it
        // refuses: bounded here, the field says so instead of the write failing.
        if let C::Float = column
            && let NumericConfig::Float { value } = &mut self.config
        {
            let limit = f64::from(f32::MAX);
            let range = value.get_or_insert(MinMax {
                min: f64::MIN,
                max: f64::MAX,
            });
            range.min = range.min.max(-limit);
            range.max = range.max.min(limit);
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
                min_float: value.as_ref().map(|r| r.min),
                max_float: value.as_ref().map(|r| r.max),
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

    async fn validate(&mut self) -> bool {
        if self.fails_required(runique_i18n::keys::framework::forms::error::NUMBER_REQUIRED) {
            return false;
        }
        let val = self.base.value.trim();
        if val.is_empty() {
            return true;
        }

        let normalized = val.replace(',', ".");

        // --- STEP 1: Precision validation (digits) ---
        let current_digits = normalized
            .find('.')
            .map(|dot| normalized[dot.saturating_add(1)..].len())
            .unwrap_or(0);

        if current_digits < self.min_digits.unwrap_or(0) {
            self.set_error(tf(
                runique_i18n::keys::framework::forms::error::PRECISION_MIN,
                &[&self.min_digits.unwrap_or(0)],
            ));
            return false;
        }
        if current_digits > self.max_digits.unwrap_or(usize::MAX) {
            self.set_error(tf(
                runique_i18n::keys::framework::forms::error::PRECISION_MAX,
                &[&self.max_digits.unwrap_or(usize::MAX)],
            ));
            return false;
        }

        if let Some(max) = self.max_integer_digits {
            let integer_part = normalized.split('.').next().unwrap_or_default();
            let integer_digits = integer_part
                .trim_start_matches(['-', '+'])
                .trim_start_matches('0')
                .len();
            if integer_digits > max {
                self.set_error(tf(
                    runique_i18n::keys::framework::forms::error::INTEGER_DIGITS_MAX,
                    &[&max],
                ));
                return false;
            }
        }

        // --- STEP 2: Value bounds validation (min/max) ---
        let canonical = match &self.config {
            NumericConfig::Integer { min, max } => {
                let Ok(v) = normalized.parse::<i128>() else {
                    self.set_error(
                        t(runique_i18n::keys::framework::forms::error::INTEGER_REQUIRED)
                            .to_string(),
                    );
                    return false;
                };
                let (lo, hi) = self.int_range.unwrap_or((i64::MIN.into(), i64::MAX.into()));
                let lo = min.map_or(lo, |m| lo.max(m.into()));
                let hi = max.map_or(hi, |m| hi.min(m.into()));
                if v < lo {
                    let msg = Self::bound_message(&self.min_message, || {
                        tf(
                            runique_i18n::keys::framework::forms::error::MIN_VALUE,
                            &[&lo],
                        )
                    });
                    self.set_error(msg);
                    return false;
                }
                if v > hi {
                    let msg = Self::bound_message(&self.max_message, || {
                        tf(
                            runique_i18n::keys::framework::forms::error::MAX_VALUE,
                            &[&hi],
                        )
                    });
                    self.set_error(msg);
                    return false;
                }
                v.to_string()
            }
            NumericConfig::Decimal { value, .. } | NumericConfig::Float { value } => {
                // A decimal is read the way it's saved (`Decimal`, exact, no
                // exponent), not as an `f64` that would accept `1e5` and round.
                let is_decimal = matches!(self.config, NumericConfig::Decimal { .. });
                let decimal_value = if is_decimal {
                    rust_decimal::Decimal::from_str_exact(&normalized).ok()
                } else {
                    None
                };
                let float_value = if !is_decimal {
                    normalized.parse::<f64>().ok().filter(|v| v.is_finite())
                } else {
                    None
                };
                if (is_decimal && decimal_value.is_none()) || (!is_decimal && float_value.is_none())
                {
                    self.set_error(
                        t(runique_i18n::keys::framework::forms::error::NUMBER_INVALID).to_string(),
                    );
                    return false;
                }
                if let Some(f) = value.as_ref() {
                    if let Some(v) = decimal_value {
                        // `min` alone leaves `max` at `f64::MAX` (and the
                        // reverse), which no `Decimal` holds: an unset bound
                        // is no bound, never a value to convert.
                        let bound = |b: f64, unset: f64| {
                            if b == unset {
                                Ok(None)
                            } else {
                                rust_decimal::Decimal::from_str_exact(&b.to_string()).map(Some)
                            }
                        };
                        let (Ok(min), Ok(max)) = (bound(f.min, f64::MIN), bound(f.max, f64::MAX))
                        else {
                            self.set_error(
                                t(runique_i18n::keys::framework::forms::error::NUMBER_INVALID)
                                    .to_string(),
                            );
                            return false;
                        };
                        if let Some(min) = min
                            && v < min
                        {
                            let msg = Self::bound_message(&self.min_message, || {
                                tf(
                                    runique_i18n::keys::framework::forms::error::MIN_VALUE,
                                    &[&f.min],
                                )
                            });
                            self.set_error(msg);
                            return false;
                        }
                        if let Some(max) = max
                            && v > max
                        {
                            let msg = Self::bound_message(&self.max_message, || {
                                tf(
                                    runique_i18n::keys::framework::forms::error::MAX_VALUE,
                                    &[&f.max],
                                )
                            });
                            self.set_error(msg);
                            return false;
                        }
                    } else if let Some(v) = float_value {
                        if v < f.min {
                            let msg = Self::bound_message(&self.min_message, || {
                                tf(
                                    runique_i18n::keys::framework::forms::error::MIN_VALUE,
                                    &[&f.min],
                                )
                            });
                            self.set_error(msg);
                            return false;
                        }
                        if v > f.max {
                            let msg = Self::bound_message(&self.max_message, || {
                                tf(
                                    runique_i18n::keys::framework::forms::error::MAX_VALUE,
                                    &[&f.max],
                                )
                            });
                            self.set_error(msg);
                            return false;
                        }
                    }
                }
                normalized
            }
            NumericConfig::Percent { value } | NumericConfig::Range { value, .. } => {
                let (min, max) = (value.min, value.max);
                match normalized.parse::<f64>() {
                    Ok(v) if v >= min && v <= max => normalized,
                    Ok(v) if v.is_finite() => {
                        let custom = if v < min {
                            &self.min_message
                        } else {
                            &self.max_message
                        };
                        let msg = Self::bound_message(custom, || {
                            t(runique_i18n::keys::framework::forms::error::NUMBER_INVALID)
                                .to_string()
                        });
                        self.set_error(msg);
                        return false;
                    }
                    _ => {
                        self.set_error(
                            t(runique_i18n::keys::framework::forms::error::NUMBER_INVALID)
                                .to_string(),
                        );
                        return false;
                    }
                }
            }
        };
        // What gets saved is the value that was checked: the conversion after
        // validation parses this string again, without the `,` → `.` or the trim.
        self.base.value = canonical;
        self.clear_error();
        true
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();
        context.insert("config", &self.config);
        if let NumericConfig::Percent { value } = &self.config {
            context.insert(
                "field_hint",
                &tf(
                    runique_i18n::keys::framework::forms::hint::PERCENT,
                    &[value.min, value.max],
                ),
            );
        }

        self.render_template(tera, &context)
    }
}
