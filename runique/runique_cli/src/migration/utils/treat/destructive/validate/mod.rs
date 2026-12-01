//! Destructive elements 3: the destructive elements are told to the
//! developer, and the run stops unless they were let through.
mod check_destructive;
mod refuse_if_any;

pub(crate) use check_destructive::check_destructive;
pub(crate) use refuse_if_any::refuse_if_any;
