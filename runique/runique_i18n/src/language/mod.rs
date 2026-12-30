//! The language in use, and the lookup of a message by its key.
//!
//! A language is a folder of `locales/`: the nine Runique ships, embedded in
//! this crate, and the ones a project brings in its own `locales/` folder
//! (see [`crate::project_locales`]). A message is looked for in the project's files
//! first, then in Runique's, then in the language it falls back on.
mod accept_language;
mod current_language;
mod embedded_messages;
mod lang;
mod lang_file;
mod loaded_languages;
mod translate;
pub use current_language::{current_lang, is_lang_set, set_default_lang, set_lang, with_lang};
pub(crate) use embedded_messages::{Messages, english, flatten, insert_at};
pub(crate) use lang::ENGLISH;
pub use lang::{Lang, LangId};
pub(crate) use lang_file::Fiche;
pub(crate) use loaded_languages::{Language, REGISTRY, Registry, normalize};
pub use translate::{t, tf};
