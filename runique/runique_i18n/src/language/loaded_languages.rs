//! Every language loaded: Runique's nine, then the project's.
use std::sync::{LazyLock, PoisonError, RwLock, RwLockReadGuard};

use super::{
    embedded_messages::{BASE, CODES, FICHES, Messages},
    lang::ENGLISH,
    lang_file::Fiche,
};

/// A language as loaded: what it is called, and where its messages are.
pub(crate) struct Language {
    pub(crate) code: &'static str,
    pub(crate) name: &'static str,
    pub(crate) aliases: Vec<String>,
    /// The place of the language to look in next. English points to itself.
    pub(crate) fallback: usize,
    /// The project's files for this language: looked in first.
    pub(crate) project: Option<&'static Messages>,
    /// Runique's files for this language, when it is one of its own.
    base: Option<&'static LazyLock<Messages>>,
}

impl Language {
    /// A language Runique doesn't ship: its messages are the project's.
    pub(crate) fn of_project(code: &'static str, name: &'static str, aliases: Vec<String>) -> Self {
        Self {
            code,
            name,
            aliases,
            fallback: ENGLISH,
            project: None,
            base: None,
        }
    }

    /// The message of `key` in this language's own files, the project's first.
    pub(crate) fn find(&self, key: &str) -> Option<&'static str> {
        self.project
            .and_then(|messages| messages.get(key))
            .or_else(|| self.base.and_then(|messages| messages.get(key)))
            .map(String::as_str)
    }
}

/// Every language loaded: Runique's nine first, then the project's.
pub(crate) struct Registry {
    pub(crate) languages: Vec<Language>,
}

impl Registry {
    /// Runique's languages alone, as their `lang.json` describe them.
    pub(crate) fn built_in() -> Self {
        let languages = CODES
            .iter()
            .zip(FICHES)
            .zip(&BASE)
            .map(|((&code, fiche), base)| {
                let fiche = Fiche::parse(fiche)
                    .unwrap_or_else(|e| panic!("Invalid 'locales/{code}/lang.json': {e:?}"));
                let fallback = fiche
                    .fallback
                    .and_then(|wanted| CODES.iter().position(|code| *code == wanted))
                    .unwrap_or(ENGLISH);
                Language {
                    code,
                    name: fiche.name.map_or(code, |name| &*name.leak()),
                    aliases: fiche.aliases,
                    fallback,
                    project: None,
                    base: Some(base),
                }
            })
            .collect();
        Self { languages }
    }

    /// The place of the language written `name`: only its first part counts,
    /// `fr-lu` is `fr`. An alias is looked for as written. `name` is expected
    /// normalized.
    pub(crate) fn position(&self, name: &str) -> Option<usize> {
        let language = name.split('-').next().unwrap_or(name);
        self.languages.iter().position(|loaded| {
            loaded.code == language || loaded.aliases.iter().any(|alias| alias == name)
        })
    }

    /// The message of `key` for the language at `at`, following its
    /// fallbacks; English's for a place that isn't loaded. A chain is never longer than the number of languages:
    /// loading refuses a loop.
    pub(super) fn message(&self, at: usize, key: &str) -> Option<&'static str> {
        let mut at = if at < self.languages.len() {
            at
        } else {
            ENGLISH
        };
        for _ in &self.languages {
            let language = self.languages.get(at)?;
            if let Some(text) = language.find(key) {
                return Some(text);
            }
            if language.fallback == at {
                return None;
            }
            at = language.fallback;
        }
        None
    }
}

pub(crate) static REGISTRY: LazyLock<RwLock<Registry>> =
    LazyLock::new(|| RwLock::new(Registry::built_in()));

/// The languages as they are now. A thread that panicked while loading
/// leaves the former ones in place: they are still read.
pub(super) fn registry() -> RwLockReadGuard<'static, Registry> {
    REGISTRY.read().unwrap_or_else(PoisonError::into_inner)
}

/// A language name as it is compared: `fr_FR.UTF-8` and `FR-fr` are `fr-fr`.
pub(crate) fn normalize(name: &str) -> String {
    name.split('.')
        .next()
        .unwrap_or(name)
        .trim()
        .replace('_', "-")
        .to_lowercase()
}
