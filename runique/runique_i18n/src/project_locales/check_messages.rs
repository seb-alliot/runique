//! The project's messages compared with Runique's English.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::Map;

use super::{language_folder::flatten, load_report::LanguageReport, locale_error::LocaleError};
use crate::language::{ENGLISH, Registry, english, normalize};

/// Holds the messages of a project's language against Runique's English.
pub(super) fn check(code: &str, new: bool, messages: &BTreeMap<String, &str>) -> LanguageReport {
    let empty = Map::new();
    let reference = flatten(english().as_object().unwrap_or(&empty));
    let subject = |key: &str| key.split('.').next().unwrap_or_default().to_string();
    let subjects: BTreeSet<String> = reference.keys().map(|key| subject(key)).collect();

    let mut report = LanguageReport {
        code: code.to_string(),
        new,
        messages: messages.len(),
        ..LanguageReport::default()
    };
    for (key, text) in messages {
        match reference.get(key) {
            Some(expected) => {
                if expected.matches("{}").count() != text.matches("{}").count() {
                    report.mismatched.push(key.clone());
                }
            }
            // A subject of the project's own is its business.
            None if subjects.contains(&subject(key)) => report.unknown.push(key.clone()),
            None => {}
        }
    }
    if new {
        let mut missing: BTreeMap<String, usize> = BTreeMap::new();
        for key in reference.keys().filter(|key| !messages.contains_key(*key)) {
            let count = missing.entry(subject(key)).or_default();
            *count = count.saturating_add(1);
        }
        report.missing = missing.into_iter().collect();
    }
    report
}

/// A code or an alias names one language only: `Lang::from` would otherwise
/// answer with the first one, whichever was meant.
pub(super) fn unique_names(registry: &Registry) -> Result<(), LocaleError> {
    let mut seen = BTreeSet::new();
    for language in &registry.languages {
        let names =
            std::iter::once(normalize(language.code)).chain(language.aliases.iter().cloned());
        for name in names {
            if !seen.insert(name.clone()) {
                return Err(LocaleError::SameName { name });
            }
        }
    }
    Ok(())
}

/// Every language falls back, step by step, on English: a chain that comes
/// back on itself would never end.
pub(super) fn reaches_english(registry: &Registry) -> Result<(), LocaleError> {
    for language in &registry.languages {
        let mut at = language.fallback;
        let mut steps = registry.languages.iter();
        while at != ENGLISH {
            let next = registry.languages.get(at).map(|language| language.fallback);
            match (steps.next(), next) {
                (Some(_), Some(next)) => at = next,
                _ => {
                    return Err(LocaleError::FallbackLoop {
                        language: language.code.to_string(),
                    });
                }
            }
        }
    }
    Ok(())
}
