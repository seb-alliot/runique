//! `Lang`: a language, by its code or by the name a project gives it.
use super::{
    embedded_messages::CODES,
    loaded_languages::{Language, normalize, registry},
};

/// A language: one of the nine Runique ships, or one found in the project's
/// `locales/` folder.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    Fr,
    #[default]
    En,
    It,
    Es,
    De,
    Pt,
    Ja,
    Zh,
    Ru,
    /// A language of the project. Only loading its folder gives one: it is
    /// obtained with `Lang::from("nl")`, never written by hand.
    Other(LangId),
}

/// The place of a project's language among the ones loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LangId(u16);

/// Runique's own languages, in the order of the `languages` list below.
const BUILT_IN: [Lang; 9] = [
    Lang::Fr,
    Lang::En,
    Lang::It,
    Lang::Es,
    Lang::De,
    Lang::Pt,
    Lang::Ja,
    Lang::Zh,
    Lang::Ru,
];

/// English: where every chain of fallbacks ends.
pub(crate) const ENGLISH: usize = 1;

impl From<&str> for Lang {
    /// The language written `s`: its code or one of the aliases of its
    /// `lang.json` (`fr`, `fr-CA`, `fr_FR.UTF-8`). English for anything else.
    fn from(s: &str) -> Self {
        registry()
            .position(&normalize(s))
            .map_or(Lang::En, Lang::from_index)
    }
}

impl From<String> for Lang {
    fn from(s: String) -> Self {
        Lang::from(s.as_str())
    }
}

impl Lang {
    /// The language of the user's locale, read from `LANG`, then `LC_ALL`,
    /// then `LC_MESSAGES`. `None` when none of them is set.
    #[must_use]
    pub fn from_env() -> Option<Lang> {
        ["LANG", "LC_ALL", "LC_MESSAGES"]
            .iter()
            .find_map(|key| std::env::var(key).ok())
            .map(Lang::from)
    }

    /// The language written `code` (`fr`, `fr-FR`, `fr_FR.UTF-8`), or `None`
    /// when no loaded language answers to it, where [`Lang::from`] says English.
    #[must_use]
    pub fn find(code: &str) -> Option<Lang> {
        registry().position(&normalize(code)).map(Lang::from_index)
    }

    /// The language the `.env` file sets, under the same keys, read without
    /// touching the environment: the system always sets `LANG`, so the file's
    /// would never win otherwise, while every other key (`DATABASE_URL`…)
    /// keeps the environment first. `None` without a `.env` or such a key.
    #[must_use]
    pub fn from_dotenv() -> Option<Lang> {
        let vars: Vec<(String, String)> = dotenvy::dotenv_iter()
            .ok()?
            .filter_map(Result::ok)
            .collect();
        ["LANG", "LC_ALL", "LC_MESSAGES"]
            .iter()
            .find_map(|key| vars.iter().find(|(k, _)| k == key))
            .map(|(_, v)| Lang::from(v.as_str()))
    }

    /// Every language loaded: Runique's nine, then the project's.
    #[must_use]
    pub fn available() -> Vec<Lang> {
        (0..registry().languages.len())
            .map(Lang::from_index)
            .collect()
    }

    /// The place of the language among the ones loaded.
    pub(super) fn index(self) -> usize {
        match self {
            Lang::Other(LangId(n)) => BUILT_IN.len().saturating_add(usize::from(n)),
            built_in => BUILT_IN
                .iter()
                .position(|lang| *lang == built_in)
                .unwrap_or(ENGLISH),
        }
    }

    pub(crate) fn from_index(at: usize) -> Self {
        match BUILT_IN.get(at) {
            Some(lang) => *lang,
            None => at
                .checked_sub(BUILT_IN.len())
                .and_then(|n| u16::try_from(n).ok())
                .map_or(Lang::En, |n| Lang::Other(LangId(n))),
        }
    }

    /// Returns the language code: the name of its folder (`fr`, `nl`).
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.of_language(|language| language.code)
    }

    /// The name of the language, in that language (`Français`): the `name`
    /// of its `lang.json`, or its code when it gives none.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.of_language(|language| language.name)
    }

    /// What `pick` reads in the registered language, English's code when the
    /// language is not registered.
    fn of_language(&self, pick: impl FnOnce(&Language) -> &'static str) -> &'static str {
        registry()
            .languages
            .get(self.index())
            .map_or(CODES[ENGLISH], pick)
    }
}
