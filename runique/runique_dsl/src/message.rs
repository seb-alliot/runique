//! The words of the errors the DSL reports, in the language in use: the CLI
//! sets its own, the macros of `derive_form` the one of the crate they compile.
use std::fmt::Display;

use runique_i18n::tf;

/// Translates `key`, filling its `{}` in order with `args`.
pub fn say(key: &str, args: &[&dyn Display]) -> String {
    tf(key, args)
}
