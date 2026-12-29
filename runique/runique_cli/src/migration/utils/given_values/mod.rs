//! The values the developer types for `migration down`: `migration down`
//! asks for them, the migration crate it launches uses them. They go from
//! one to the other through the environment of the crate, as the address of
//! the database does.
mod given_value;
mod values_variable;

pub(crate) use given_value::GivenValue;
#[cfg(test)]
pub(crate) use values_variable::with_given_values;
pub(crate) use values_variable::{VARIABLE, given_to, to_text};
