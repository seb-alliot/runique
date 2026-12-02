//! Rename 3.1: a name too long for the database is refused, for a key or
//! an index that takes a new name.
mod long_names;

pub(crate) use long_names::long_names;
