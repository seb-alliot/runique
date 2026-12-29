//! A message looked up by its key, with or without parameters.
use std::{borrow::Cow, fmt::Display};

use super::{current_language::current_lang, lang::Lang, loaded_languages::registry};

/// Translates a key with the global language.
#[must_use]
pub fn t(key: &str) -> Cow<'static, str> {
    current_lang().get(key)
}

/// Translates a key with parameters using the global language.
pub fn tf<T: Display>(key: &str, args: &[T]) -> String {
    current_lang().format(key, args)
}

impl Lang {
    /// Retrieves a translated message by its key (e.g., `keys::framework::forms::error::REQUIRED`):
    /// in the project's files, then Runique's, then the language it falls
    /// back on, down to English. The key itself when nothing has it.
    #[must_use]
    pub fn get(&self, key: &str) -> Cow<'static, str> {
        registry()
            .message(self.index(), key)
            .map_or_else(|| Cow::Owned(key.to_string()), Cow::Borrowed)
    }

    /// Retrieves a message with parameters (replaces {} with args)
    pub fn format<T: Display>(self, key: &str, args: &[T]) -> String {
        let template = self.get(key);
        let mut result = template.to_string();

        for arg in args {
            result = result.replacen("{}", &arg.to_string(), 1);
        }

        result
    }
}
