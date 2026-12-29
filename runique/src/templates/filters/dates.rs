//! Dates and times, shown in the time zone of the site.
use chrono::{DateTime, NaiveDateTime, NaiveTime};
use tera::{Kwargs, State, Tera, Value};

// Filter to format a NaiveDateTime string → "dd/mm/yyyy HH:MM"
pub(in crate::templates) fn format_date_filter(value: &str, _: Kwargs, _: &State) -> String {
    // Avec un `T` ou, comme l'ORM l'écrit en base, séparée par une espace.
    NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S"))
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S%.f"))
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S"))
        .map(|dt| dt.format("%d/%m/%Y %H:%M").to_string())
        .unwrap_or_else(|_| value.to_string())
}

/// A date-time as the admin shows it, in every page.
pub(crate) fn display_datetime(value: &NaiveDateTime) -> String {
    value.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// The readable form of a date-time or time as a row's JSON gives it; `None`
/// for anything else, a plain date included, which reads well as it is.
fn display_time_text(value: &str, zone: Option<chrono_tz::Tz>) -> Option<String> {
    if let Ok(with_offset) = DateTime::parse_from_rfc3339(value) {
        // A date that carries its offset is an exact instant: shown at the
        // site's hour. Without a zone, as stored.
        let local = match zone {
            Some(zone) => with_offset.with_timezone(&zone).naive_local(),
            None => with_offset.naive_local(),
        };
        return Some(display_datetime(&local));
    }
    if let Ok(datetime) = NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f") {
        return Some(display_datetime(&datetime));
    }
    // La même forme, séparée par une espace : celle que l'ORM écrit en base.
    if let Ok(datetime) = NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S%.f") {
        return Some(display_datetime(&datetime));
    }
    NaiveTime::parse_from_str(value, "%H:%M:%S%.f")
        .ok()
        .map(|time| time.format("%H:%M:%S").to_string())
}

// Any other value goes through untouched: a row's cell can be a number too.
pub(in crate::templates) fn display_time_filter(
    zone: Option<chrono_tz::Tz>,
) -> impl Fn(Value, Kwargs, &State) -> Value {
    move |value, _, _| match value
        .as_str()
        .and_then(|text| display_time_text(text, zone))
    {
        Some(text) => Value::from(text),
        None => value,
    }
}

/// Registers `display_time` for the site's time zone. Registering again
/// replaces the zone.
pub fn register_time_zone(tera: &mut Tera, zone: chrono_tz::Tz) {
    tera.register_filter("display_time", display_time_filter(Some(zone)));
}

#[cfg(test)]
#[path = "tests/dates.rs"]
mod display_time_tests;
