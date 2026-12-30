//! Date/time fields: `DateField`, `TimeField`, `DateTimeField` with min/max validation.
use std::{borrow::Cow, fmt::Display};

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Utc};
use sea_orm::{Value, sea_query::ColumnType};
use serde::Serialize;
use tera::{Context, TeraResult};

use crate::{
    component::keys::form::Field,
    forms::{
        config::{Limit, check_bounds, field_config::FieldConfig},
        data::column_value::read_field,
        traits::form_field::{FormField, refuses_staged_path},
    },
    translation::t,
};

/// The methods of a field that tells a value sent by the browser from one set by
/// the code, kept in its `submitted`.
macro_rules! remembers_who_set_the_value {
    () => {
        fn set_value(&mut self, value: &str) {
            self.base.value = value.to_string();
            self.submitted = false;
        }

        fn set_submitted_value(&mut self, value: &str) {
            if !refuses_staged_path(&self.base, value) {
                self.set_value(value);
                self.submitted = true;
            }
        }

        fn sent_to_the_second(&self) -> bool {
            self.submitted && !self.base.value.trim().is_empty()
        }
    };
}

/// The builder methods of `$field` that set its lowest and highest `$value`.
macro_rules! bound_builders {
    (
        $field:ident, $value:literal, $type:ty,
        $min:ident => $lowest:ident, $max:ident => $highest:ident
    ) => {
        impl $field {
            #[doc = concat!("Minimum accepted ", $value, ". `msg` overrides the default error (pass `\"\"` for default).")]
            pub fn $min(mut self, bound: $type, msg: &str) -> Self {
                self.$lowest = Some(Limit::new(bound, msg));
                self
            }

            #[doc = concat!("Maximum accepted ", $value, ". `msg` overrides the default error (pass `\"\"` for default).")]
            pub fn $max(mut self, bound: $type, msg: &str) -> Self {
                self.$highest = Some(Limit::new(bound, msg));
                self
            }
        }
    };
}

/// The message keys of a field with two bounds: a value that can't be read, one
/// under the lowest, one over the highest.
struct Messages<'a> {
    invalid: &'a str,
    bounds: [&'a str; 2],
}

/// Checks a value read by `read` and held between two `bounds`: present when
/// required, readable, within them.
fn check_within<T: PartialOrd + Display>(
    base: &FieldConfig,
    read: impl Fn(&str) -> Option<T>,
    bounds: [&Option<Limit<T>>; 2],
    messages: Messages<'_>,
) -> Result<(), String> {
    let Some(value) = base.filled(runique_i18n::keys::framework::forms::error::REQUIRED)? else {
        return Ok(());
    };
    let value = read(value).ok_or_else(|| t(messages.invalid).into_owned())?;
    check_bounds(&value, bounds, messages.bounds)
}

/// What the datetime component reads for a date; a bound not set is left out.
#[derive(Serialize)]
struct DateContext {
    #[serde(skip_serializing_if = "Option::is_none")]
    min_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_date: Option<String>,
}

/// What the datetime component reads for a time; a bound not set is left out.
#[derive(Serialize)]
struct TimeContext<'a> {
    field: &'a FieldConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    min_time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_time: Option<String>,
}

/// What the datetime component reads for a date and time; a bound not set is left out.
#[derive(Serialize)]
struct DateTimeContext<'a> {
    field: &'a FieldConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    min_datetime: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_datetime: Option<String>,
}

/// What the datetime component reads for a duration; a bound not set is left out.
#[derive(Serialize)]
struct DurationContext {
    field_hint: Cow<'static, str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    min_seconds: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_seconds: Option<u64>,
}

/// A bound as its input takes it, written by `format`.
fn shown_bound<T, D: Display>(
    bound: &Option<Limit<T>>,
    format: impl Fn(&T) -> D,
) -> Option<String> {
    bound.as_ref().map(|limit| format(&limit.value).to_string())
}

/// Date input (`<input type="date">`). Validates `YYYY-MM-DD` format with optional min/max bounds.
#[derive(Clone, Serialize, Debug)]
pub struct DateField {
    pub base: FieldConfig,
    pub min_date: Option<Limit<NaiveDate>>,
    pub max_date: Option<Limit<NaiveDate>>,
}

impl DateField {
    /// Creates a date field.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "date", Field::Datetime),
            min_date: None,
            max_date: None,
        }
    }
}

field_base!(DateField, label, required, placeholder);
bound_builders!(DateField, "date", NaiveDate, min => min_date, max => max_date);

#[async_trait]
impl FormField for DateField {
    fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
        matches!(column, sea_orm::sea_query::ColumnType::Date)
    }

    fn to_value(&self) -> Result<Option<Value>, String> {
        read_field(&self.base, self.base.value.trim(), ColumnType::Date)
    }

    async fn check(&mut self) -> Result<(), String> {
        check_within(
            &self.base,
            |value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok(),
            [&self.min_date, &self.max_date],
            Messages {
                invalid: runique_i18n::keys::framework::forms::error::DATE_INVALID,
                bounds: [
                    runique_i18n::keys::framework::forms::error::DATE_TOO_OLD,
                    runique_i18n::keys::framework::forms::error::DATE_TOO_FAR,
                ],
            },
        )
    }

    fn own_context(&self) -> TeraResult<Context> {
        Context::from_serialize(&DateContext {
            min_date: shown_bound(&self.min_date, |date| date.format("%Y-%m-%d")),
            max_date: shown_bound(&self.max_date, |date| date.format("%Y-%m-%d")),
        })
    }
}

/// Time input (`<input type="time">`). Accepts `HH:MM[:SS[.fraction]]`. Optional min/max bounds.
#[derive(Clone, Serialize, Debug)]
pub struct TimeField {
    pub base: FieldConfig,
    pub min_time: Option<Limit<NaiveTime>>,
    pub max_time: Option<Limit<NaiveTime>>,
    /// Whether the value comes from the request, not from the code.
    #[serde(skip)]
    submitted: bool,
}

impl TimeField {
    /// Creates a time field.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "time", Field::Datetime),
            min_time: None,
            max_time: None,
            submitted: false,
        }
    }
}

field_base!(TimeField, label, required);
bound_builders!(TimeField, "time", NaiveTime, min => min_time, max => max_time);

#[async_trait]
impl FormField for TimeField {
    fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
        matches!(column, sea_orm::sea_query::ColumnType::Time)
    }

    fn to_value(&self) -> Result<Option<Value>, String> {
        read_field(&self.base, self.base.value.trim(), ColumnType::Time)
    }

    remembers_who_set_the_value!();

    async fn check(&mut self) -> Result<(), String> {
        check_within(
            &self.base,
            parse_time,
            [&self.min_time, &self.max_time],
            Messages {
                invalid: runique_i18n::keys::framework::forms::error::TIME_INVALID,
                bounds: [
                    runique_i18n::keys::framework::forms::error::TIME_TOO_OLD,
                    runique_i18n::keys::framework::forms::error::TIME_TOO_FAR,
                ],
            },
        )
    }

    fn own_context(&self) -> TeraResult<Context> {
        let shown = parse_time(&self.base.value).map(|time| {
            shown_in_input(&self.base, &time, |format| time.format(format).to_string())
        });
        Context::from_serialize(&TimeContext {
            field: shown.as_ref().unwrap_or(&self.base),
            min_time: shown_bound(&self.min_time, |time| time.format("%H:%M")),
            max_time: shown_bound(&self.max_time, |time| time.format("%H:%M")),
        })
    }
}

/// Combined date and time input (`<input type="datetime-local">`). Accepts `YYYY-MM-DDTHH:MM`. Optional min/max bounds.
#[derive(Clone, Serialize, Debug)]
pub struct DateTimeField {
    pub base: FieldConfig,
    pub min_datetime: Option<Limit<NaiveDateTime>>,
    pub max_datetime: Option<Limit<NaiveDateTime>>,
    /// Whether the value comes from the request, not from the code.
    #[serde(skip)]
    submitted: bool,
}

impl DateTimeField {
    /// Creates a datetime-local field.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "datetime-local", Field::Datetime),
            min_datetime: None,
            max_datetime: None,
            submitted: false,
        }
    }
}

field_base!(DateTimeField, label, required);
bound_builders!(DateTimeField, "datetime", NaiveDateTime, min => min_datetime, max => max_datetime);

#[async_trait]
impl FormField for DateTimeField {
    fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
        use sea_orm::sea_query::ColumnType as C;
        matches!(
            column,
            C::DateTime | C::Timestamp | C::TimestampWithTimeZone
        )
    }

    fn to_value(&self) -> Result<Option<Value>, String> {
        read_field(&self.base, self.base.value.trim(), ColumnType::DateTime)
    }

    remembers_who_set_the_value!();

    async fn check(&mut self) -> Result<(), String> {
        check_within(
            &self.base,
            parse_datetime_local,
            [&self.min_datetime, &self.max_datetime],
            Messages {
                invalid: runique_i18n::keys::framework::forms::error::DATE_INVALID,
                bounds: [
                    runique_i18n::keys::framework::forms::error::DATETIME_TOO_OLD,
                    runique_i18n::keys::framework::forms::error::DATETIME_TOO_FAR,
                ],
            },
        )
    }

    fn own_context(&self) -> TeraResult<Context> {
        let shown = parse_datetime_local(&self.base.value).map(|dt| {
            shown_in_input(&self.base, &dt, |format| {
                dt.format(&format!("%Y-%m-%dT{format}")).to_string()
            })
        });
        Context::from_serialize(&DateTimeContext {
            field: shown.as_ref().unwrap_or(&self.base),
            min_datetime: shown_bound(&self.min_datetime, |dt| dt.format("%Y-%m-%dT%H:%M")),
            max_datetime: shown_bound(&self.max_datetime, |dt| dt.format("%Y-%m-%dT%H:%M")),
        })
    }
}

/// Duration input stored as seconds (`u64`). Optional min/max bounds in seconds.
#[derive(Clone, Serialize, Debug)]
pub struct DurationField {
    pub base: FieldConfig,
    pub min_seconds: Option<Limit<u64>>,
    pub max_seconds: Option<Limit<u64>>,
}

impl DurationField {
    /// Creates a duration field.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "number", Field::Datetime),
            min_seconds: None,
            max_seconds: None,
        }
    }
}

field_base!(DurationField, label, required);
bound_builders!(DurationField, "duration, in seconds", u64, min_seconds => min_seconds, max_seconds => max_seconds);

#[async_trait]
impl FormField for DurationField {
    stored_as_text!();

    async fn check(&mut self) -> Result<(), String> {
        check_within(
            &self.base,
            |value| value.parse::<u64>().ok(),
            [&self.min_seconds, &self.max_seconds],
            Messages {
                invalid: runique_i18n::keys::framework::forms::error::DURATION_INVALID,
                bounds: [
                    runique_i18n::keys::framework::forms::error::DURATION_TOO_SHORT,
                    runique_i18n::keys::framework::forms::error::DURATION_TOO_LONG,
                ],
            },
        )
    }

    fn own_context(&self) -> TeraResult<Context> {
        Context::from_serialize(&DurationContext {
            field_hint: t(runique_i18n::keys::framework::forms::hint::DURATION),
            min_seconds: self.min_seconds.as_ref().map(|min| min.value),
            max_seconds: self.max_seconds.as_ref().map(|max| max.value),
        })
    }
}

/// A time field's config with the value its input takes: `at` to the minute, or
/// to the second when it has seconds or a fraction, which isn't shown.
/// `formatted` gives `at` with the time in the format it receives.
fn shown_in_input(
    base: &FieldConfig,
    at: &impl Timelike,
    formatted: impl Fn(&str) -> String,
) -> FieldConfig {
    let mut field = base.clone();
    field.value = if at.second() == 0 && at.nanosecond() == 0 {
        formatted("%H:%M")
    } else {
        // The input's default step is 60 s: a value with seconds would
        // be refused by the browser on submit unless the step allows them.
        field
            .html_attributes
            .entry("step".to_string())
            .or_insert_with(|| "1".to_string());
        formatted("%H:%M:%S")
    };
    field
}

/// Reads a `TimeField` value: what the `time` input sends (`HH:MM[:SS]`), and
/// what a form filled from a model holds, with a fraction of a second.
pub fn parse_time(value: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(value, "%H:%M:%S%.f")
        .or_else(|_| NaiveTime::parse_from_str(value, "%H:%M"))
        .ok()
}

/// Reads a `DateTimeField` value: what the `datetime-local` input sends
/// (`YYYY-MM-DDTHH:MM[:SS]`), and what a form filled from a model holds: a
/// `timestamp` with a fractional part, or a `timestamp_tz` in RFC 3339, taken
/// in UTC like `parse_utc_datetime` stores it. The input shows neither an
/// offset nor more than seconds, so `render` rewrites the value into its shape.
pub fn parse_datetime_local(value: &str) -> Option<NaiveDateTime> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(value) {
        return Some(dt.naive_utc());
    }
    NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M"))
        .ok()
}

/// Reads a value meant for a `timestamp_tz` column. An RFC 3339 value keeps its
/// offset; the `YYYY-MM-DDTHH:MM[:SS]` a `datetime-local` input sends carries
/// none, so it's taken as UTC: the browser gives no way to know the user's zone.
pub fn parse_utc_datetime(value: &str) -> Option<DateTime<Utc>> {
    parse_datetime_local(value).map(|dt| dt.and_utc())
}
