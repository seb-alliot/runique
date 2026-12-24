//! Date/time fields: `DateField`, `TimeField`, `DateTimeField` with min/max validation.
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Utc};
use sea_orm::{Value, sea_query::ColumnType};
use serde::Serialize;

use crate::{
    component::form::Field,
    forms::{
        config::{Limit, field_config::FieldConfig},
        data::column_value::read_field,
        traits::form_field::{FormField, refuses_staged_path},
    },
    translation::{t, tf},
    utils::aliases::ATera,
};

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

    /// Minimum accepted date. `msg` overrides the default error (pass `""` for default).
    pub fn min(mut self, date: NaiveDate, msg: &str) -> Self {
        self.min_date = Some(Limit::new(date, msg));
        self
    }

    /// Maximum accepted date. `msg` overrides the default error (pass `""` for default).
    pub fn max(mut self, date: NaiveDate, msg: &str) -> Self {
        self.max_date = Some(Limit::new(date, msg));
        self
    }
}

field_base!(DateField, label, required, placeholder);

#[async_trait]
impl FormField for DateField {
    fn to_value(&self) -> Result<Option<Value>, String> {
        read_field(&self.base, self.base.value.trim(), ColumnType::Date)
    }

    async fn validate(&mut self) -> bool {
        if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
            return false;
        }
        let val = self.base.value.trim();

        if val.is_empty() {
            return true;
        }

        // Parse the date
        let date = match NaiveDate::parse_from_str(val, "%Y-%m-%d") {
            Ok(d) => d,
            Err(_) => {
                self.set_error(
                    t(runique_i18n::keys::framework::forms::error::DATE_INVALID).to_string(),
                );
                return false;
            }
        };

        // Check min
        if let Some(min) = &self.min_date
            && date < min.value
        {
            let msg = min.message_or(|| {
                tf(
                    runique_i18n::keys::framework::forms::error::DATE_TOO_OLD,
                    &[&min.value],
                )
            });
            self.set_error(msg);
            return false;
        }

        // Check max
        if let Some(max) = &self.max_date
            && date > max.value
        {
            let msg = max.message_or(|| {
                tf(
                    runique_i18n::keys::framework::forms::error::DATE_TOO_FAR,
                    &[&max.value],
                )
            });
            self.set_error(msg);
            return false;
        }

        self.clear_error();
        true
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();

        if let Some(min) = &self.min_date {
            context.insert("min_date", &min.value.format("%Y-%m-%d").to_string());
        }
        if let Some(max) = &self.max_date {
            context.insert("max_date", &max.value.format("%Y-%m-%d").to_string());
        }

        self.render_template(tera, &context)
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

    /// Minimum accepted time. `msg` overrides the default error (pass `""` for default).
    pub fn min(mut self, time: NaiveTime, msg: &str) -> Self {
        self.min_time = Some(Limit::new(time, msg));
        self
    }

    /// Maximum accepted time. `msg` overrides the default error (pass `""` for default).
    pub fn max(mut self, time: NaiveTime, msg: &str) -> Self {
        self.max_time = Some(Limit::new(time, msg));
        self
    }
}

field_base!(TimeField, label, required);
#[async_trait]
impl FormField for TimeField {
    fn to_value(&self) -> Result<Option<Value>, String> {
        read_field(&self.base, self.base.value.trim(), ColumnType::Time)
    }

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

    async fn validate(&mut self) -> bool {
        if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
            return false;
        }
        let val = self.base.value.trim();

        if val.is_empty() {
            return true;
        }

        let time = match parse_time(val) {
            Some(t) => t,
            None => {
                self.set_error(
                    t(runique_i18n::keys::framework::forms::error::TIME_INVALID).to_string(),
                );
                return false;
            }
        };

        // Check min
        if let Some(min) = &self.min_time
            && time < min.value
        {
            let msg = min.message_or(|| {
                tf(
                    runique_i18n::keys::framework::forms::error::TIME_TOO_OLD,
                    &[&min.value],
                )
            });
            self.set_error(msg);
            return false;
        }

        // Check max
        if let Some(max) = &self.max_time
            && time > max.value
        {
            let msg = max.message_or(|| {
                tf(
                    runique_i18n::keys::framework::forms::error::TIME_TOO_FAR,
                    &[&max.value],
                )
            });
            self.set_error(msg);
            return false;
        }

        self.clear_error();
        true
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();

        if let Some(time) = parse_time(&self.base.value) {
            let field = shown_in_input(&self.base, &time, |format| time.format(format).to_string());
            context.insert("field", &field);
        }

        if let Some(min) = &self.min_time {
            context.insert("min_time", &min.value.format("%H:%M").to_string());
        }
        if let Some(max) = &self.max_time {
            context.insert("max_time", &max.value.format("%H:%M").to_string());
        }

        self.render_template(tera, &context)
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

    /// Minimum accepted datetime. `msg` overrides the default error (pass `""` for default).
    pub fn min(mut self, datetime: NaiveDateTime, msg: &str) -> Self {
        self.min_datetime = Some(Limit::new(datetime, msg));
        self
    }

    /// Maximum accepted datetime. `msg` overrides the default error (pass `""` for default).
    pub fn max(mut self, datetime: NaiveDateTime, msg: &str) -> Self {
        self.max_datetime = Some(Limit::new(datetime, msg));
        self
    }
}
field_base!(DateTimeField, label, required);

#[async_trait]
impl FormField for DateTimeField {
    fn to_value(&self) -> Result<Option<Value>, String> {
        read_field(&self.base, self.base.value.trim(), ColumnType::DateTime)
    }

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

    async fn validate(&mut self) -> bool {
        if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
            return false;
        }
        let val = self.base.value.trim();

        if val.is_empty() {
            return true;
        }

        let datetime = match parse_datetime_local(val) {
            Some(dt) => dt,
            None => {
                self.set_error(
                    t(runique_i18n::keys::framework::forms::error::DATE_INVALID).to_string(),
                );
                return false;
            }
        };

        // Check min
        if let Some(min) = &self.min_datetime
            && datetime < min.value
        {
            let msg = min.message_or(|| {
                tf(
                    runique_i18n::keys::framework::forms::error::DATETIME_TOO_OLD,
                    &[&min.value],
                )
            });
            self.set_error(msg);
            return false;
        }

        // Check max
        if let Some(max) = &self.max_datetime
            && datetime > max.value
        {
            let msg = max.message_or(|| {
                tf(
                    runique_i18n::keys::framework::forms::error::DATETIME_TOO_FAR,
                    &[&max.value],
                )
            });
            self.set_error(msg);
            return false;
        }

        self.clear_error();
        true
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();

        if let Some(dt) = parse_datetime_local(&self.base.value) {
            let field = shown_in_input(&self.base, &dt, |format| {
                dt.format(&format!("%Y-%m-%dT{format}")).to_string()
            });
            context.insert("field", &field);
        }

        if let Some(min) = &self.min_datetime {
            context.insert(
                "min_datetime",
                &min.value.format("%Y-%m-%dT%H:%M").to_string(),
            );
        }
        if let Some(max) = &self.max_datetime {
            context.insert(
                "max_datetime",
                &max.value.format("%Y-%m-%dT%H:%M").to_string(),
            );
        }

        self.render_template(tera, &context)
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

    /// Minimum duration in seconds. `msg` overrides the default error (pass `""` for default).
    pub fn min_seconds(mut self, seconds: u64, msg: &str) -> Self {
        self.min_seconds = Some(Limit::new(seconds, msg));
        self
    }

    /// Maximum duration in seconds. `msg` overrides the default error (pass `""` for default).
    pub fn max_seconds(mut self, seconds: u64, msg: &str) -> Self {
        self.max_seconds = Some(Limit::new(seconds, msg));
        self
    }
}

field_base!(DurationField, label, required);

#[async_trait]
impl FormField for DurationField {
    fn to_value(&self) -> Result<Option<Value>, String> {
        crate::utils::read_text_field(&self.base)
    }

    async fn validate(&mut self) -> bool {
        if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
            return false;
        }
        let val = self.base.value.trim();

        if val.is_empty() {
            return true;
        }

        // Parse the duration (in seconds)
        let seconds = match val.parse::<u64>() {
            Ok(s) => s,
            Err(_) => {
                self.set_error(
                    t(runique_i18n::keys::framework::forms::error::DURATION_INVALID).to_string(),
                );
                return false;
            }
        };

        // Check min
        if let Some(min) = &self.min_seconds
            && seconds < min.value
        {
            let msg = min.message_or(|| {
                tf(
                    runique_i18n::keys::framework::forms::error::DURATION_TOO_SHORT,
                    &[&min.value],
                )
            });
            self.set_error(msg);
            return false;
        }

        // Check max
        if let Some(max) = &self.max_seconds
            && seconds > max.value
        {
            let msg = max.message_or(|| {
                tf(
                    runique_i18n::keys::framework::forms::error::DURATION_TOO_LONG,
                    &[&max.value],
                )
            });
            self.set_error(msg);
            return false;
        }

        self.clear_error();
        true
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();
        context.insert(
            "field_hint",
            &t(runique_i18n::keys::framework::forms::hint::DURATION),
        );

        if let Some(min) = &self.min_seconds {
            context.insert("min_seconds", &min.value);
        }
        if let Some(max) = &self.max_seconds {
            context.insert("max_seconds", &max.value);
        }

        self.render_template(tera, &context)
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
