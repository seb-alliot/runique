//! Reads the `locales/` folder of the project, once, at the start.
use std::{
    path::{Path, PathBuf},
    sync::PoisonError,
};

use super::{
    check_messages::{check, reaches_english, unique_names},
    language_folder::{LanguageFolder, language_folders, read_language},
    load_report::{LanguageReport, ProjectReport},
    locale_error::LocaleError,
};
use crate::language::{Fiche, Language, Messages, REGISTRY, Registry};

/// The folder read when `LOCALES_DIR` doesn't name another.
pub const DEFAULT_DIR: &str = "locales";

/// The project's folder: `LOCALES_DIR`, or `locales` under the current folder.
#[must_use]
pub fn project_dir() -> PathBuf {
    std::env::var_os("LOCALES_DIR")
        .filter(|dir| !dir.is_empty())
        .map_or_else(|| PathBuf::from(DEFAULT_DIR), PathBuf::from)
}

/// Reads the project's folder and puts its languages in place of the ones of
/// a former call. No folder at `dir`: Runique's languages alone.
///
/// On an error nothing changes: the languages are replaced only once the
/// whole folder has been read and checked.
pub fn load_project(dir: &Path) -> Result<ProjectReport, LocaleError> {
    let mut registry = Registry::built_in();
    let mut report = ProjectReport::default();
    let mut fallbacks: Vec<(usize, String)> = Vec::new();

    for (code, folder) in language_folders(dir)? {
        let LanguageFolder {
            messages,
            fiche,
            files,
        } = read_language(&folder)?;
        let known = registry.position(&code);
        let at = match known {
            Some(at) => at,
            None => {
                let fiche = fiche.unwrap_or(Fiche {
                    name: None,
                    aliases: Vec::new(),
                    fallback: None,
                });
                // Numbered in a `u16`: see `Lang::Other`.
                if registry.languages.len() >= usize::from(u16::MAX) {
                    return Err(LocaleError::TooMany);
                }
                let code: &'static str = code.clone().leak();
                let name: &'static str = fiche.name.map_or(code, |name| &*name.leak());
                fallbacks.push((
                    registry.languages.len(),
                    fiche.fallback.unwrap_or_else(|| "en".to_string()),
                ));
                registry
                    .languages
                    .push(Language::of_project(code, name, fiche.aliases));
                registry.languages.len().saturating_sub(1)
            }
        };
        report.languages.push(LanguageReport {
            files,
            ..check(&code, known.is_none(), &messages)
        });
        let messages: &'static Messages = Box::leak(Box::new(messages.into_iter().collect()));
        registry.languages[at].project = Some(messages);
    }

    unique_names(&registry)?;
    for (at, wanted) in fallbacks {
        let Some(fallback) = registry.position(&wanted) else {
            return Err(LocaleError::UnknownFallback {
                language: registry.languages[at].code.to_string(),
                fallback: wanted,
            });
        };
        registry.languages[at].fallback = fallback;
    }
    reaches_english(&registry)?;

    *REGISTRY.write().unwrap_or_else(PoisonError::into_inner) = registry;
    Ok(report)
}
