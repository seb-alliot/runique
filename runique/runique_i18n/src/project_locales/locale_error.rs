//! Why a translation file of the project was refused.
use std::{fmt, path::PathBuf};

use crate::{
    keys,
    language::{t, tf},
};

/// Why a project's folder was refused. Nothing of it is kept: the languages
/// stay as they were.
#[derive(Debug, PartialEq, Eq)]
pub enum LocaleError {
    /// A folder or a file that can't be read.
    Unreadable { path: PathBuf, reason: String },
    /// A folder whose name isn't a language code.
    NotALanguage { path: PathBuf },
    /// A file that isn't valid JSON, or a `lang.json` with a wrong field.
    Invalid { path: PathBuf, reason: String },
    /// A value that is neither a text nor a section.
    NotText { path: PathBuf, key: String },
    /// Two languages under the same code or alias.
    SameName { name: String },
    /// A `fallback` that names no language.
    UnknownFallback { language: String, fallback: String },
    /// Fallbacks that never reach English.
    FallbackLoop { language: String },
    /// More languages than can be numbered.
    TooMany,
}

impl fmt::Display for LocaleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use keys::crates::locales::error;
        match self {
            Self::Unreadable { path, reason } | Self::Invalid { path, reason } => {
                write!(f, "{}: {reason}", path.display())
            }
            Self::NotALanguage { path } => f.write_str(&tf(
                error::NOT_A_LANGUAGE,
                &[path.display().to_string().as_str()],
            )),
            Self::NotText { path, key } => f.write_str(&tf(
                error::NOT_TEXT,
                &[path.display().to_string().as_str(), key.as_str()],
            )),
            Self::SameName { name } => f.write_str(&tf(error::SAME_NAME, &[name])),
            Self::UnknownFallback { language, fallback } => f.write_str(&tf(
                error::UNKNOWN_FALLBACK,
                &[language.as_str(), fallback.as_str()],
            )),
            Self::FallbackLoop { language } => f.write_str(&tf(error::FALLBACK_LOOP, &[language])),
            Self::TooMany => f.write_str(&t(error::TOO_MANY)),
        }
    }
}

impl std::error::Error for LocaleError {}
