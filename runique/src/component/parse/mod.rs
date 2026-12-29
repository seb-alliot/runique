//! Reads the source of a component: its tags, its body, its versions.
pub(super) mod body;
#[cfg(feature = "admin")]
pub(super) mod model;
pub(crate) mod source;
