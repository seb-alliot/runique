//! Destructive elements 3: the destructive elements are told to the
//! developer, table by table, and the run stops when no one can answer,
//! unless they were let through; a value that leaves an enum a column uses
//! without a `changed_from` stops it too.
mod check_destructive;
mod console;
mod enum_value_without_change;
mod refuse_if_any;

pub(crate) use check_destructive::check_destructive;
pub(crate) use console::{Answer, Ask, Console, value_of};
pub(crate) use enum_value_without_change::enum_value_without_change;
pub(crate) use refuse_if_any::refuse_if_any;
