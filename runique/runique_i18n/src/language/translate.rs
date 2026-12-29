//! A message looked up by its key, with or without parameters.
use std::{borrow::Cow, fmt::Display};

use super::{current_language::current_index, lang::Lang, loaded_languages::registry};

/// Translates a key with the global language.
#[must_use]
pub fn t(key: &str) -> Cow<'static, str> {
    message_of(current_index(), key)
}

/// Translates a key with parameters using the global language.
pub fn tf<T: Display>(key: &str, args: &[T]) -> String {
    filled(&t(key), args)
}

/// The message of `key` for the language at `at`, or the key itself.
fn message_of(at: usize, key: &str) -> Cow<'static, str> {
    registry()
        .message(at, key)
        .map_or_else(|| Cow::Owned(key.to_string()), Cow::Borrowed)
}

/// `template` with each `{}` replaced by the next of `args`.
fn filled<T: Display>(template: &str, args: &[T]) -> String {
    let mut result = template.to_string();
    for arg in args {
        result = result.replacen("{}", &arg.to_string(), 1);
    }
    result
}

impl Lang {
    /// Retrieves a translated message by its key (e.g., `keys::framework::forms::error::REQUIRED`):
    /// in the project's files, then Runique's, then the language it falls
    /// back on, down to English. The key itself when nothing has it.
    #[must_use]
    pub fn get(&self, key: &str) -> Cow<'static, str> {
        message_of(self.index(), key)
    }

    /// Retrieves a message with parameters (replaces {} with args)
    pub fn format<T: Display>(self, key: &str, args: &[T]) -> String {
        filled(&self.get(key), args)
    }
}
