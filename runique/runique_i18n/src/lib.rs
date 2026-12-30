//! Internationalization of the Runique framework: the language in use
//! (`set_lang`), `t()` / `tf()`, the messages in 9 languages, and the ones a
//! project adds in its own `locales/` folder (`load_project`).
//!
//! Used through `runique::utils::translation`, which re-exports this crate.
pub mod keys;
pub mod language;
pub mod project_locales;

pub use language::{
    Lang, LangId, current_lang, is_lang_set, set_default_lang, set_lang, t, tf, with_lang,
};
pub use project_locales::{LanguageReport, LocaleError, ProjectReport, load_project, project_dir};
