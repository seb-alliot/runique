//! Helper functions on aliases: `new()` and `new_registry()`.
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use crate::aliases::ARlockmap;

/// Creates a new `Arc` around a value.
#[doc = include_str!("../../doc-tests/aliases/aliases_new.md")]
pub fn new<T>(value: T) -> Arc<T> {
    Arc::new(value)
}

/// Creates a new shared registry (`ARlockmap`).
#[doc = include_str!("../../doc-tests/aliases/aliases_new_registry.md")]
#[must_use]
pub fn new_registry() -> ARlockmap {
    Arc::new(RwLock::new(HashMap::new()))
}
