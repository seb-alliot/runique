//! `Limit`: a bound a field checks, and the message shown when it's crossed.
use std::fmt::Display;

use serde::{Deserialize, Serialize};

use crate::translation::tf;

/// A bound (a length, a date, a duration…) with an optional custom error
/// message shown when a value crosses it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Limit<T> {
    pub value: T,
    pub message: Option<String>,
}

impl<T> Limit<T> {
    /// An empty `message` keeps the field's default error.
    pub fn new(value: T, message: &str) -> Self {
        Self {
            value,
            message: (!message.is_empty()).then(|| message.to_string()),
        }
    }

    /// The custom message, else `default`.
    pub fn message_or(&self, default: impl FnOnce() -> String) -> String {
        self.message.clone().unwrap_or_else(default)
    }
}

/// Refuses a `value` under the lowest or over the highest accepted, with the
/// message of the bound it crosses: its own, else the one of its key in
/// `defaults`.
pub(crate) fn check_bounds<T: PartialOrd + Display>(
    value: &T,
    [min, max]: [&Option<Limit<T>>; 2],
    defaults: [&str; 2],
) -> Result<(), String> {
    let refused = |bound: &Limit<T>, key: &str| Err(bound.message_or(|| tf(key, &[&bound.value])));
    match (min, max) {
        (Some(min), _) if *value < min.value => refused(min, defaults[0]),
        (_, Some(max)) if *value > max.value => refused(max, defaults[1]),
        _ => Ok(()),
    }
}
