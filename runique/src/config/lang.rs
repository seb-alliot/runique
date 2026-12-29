//! The languages of the site, and the `{lang}` segment of its routes.
use crate::translation::{Lang, current_lang};

/// The segment of a route that names the language.
pub(crate) const LANG_SEGMENT: &str = "{lang}";

/// Where `route` has its `{lang}` among its segments.
pub(crate) fn lang_position(route: &str) -> Option<usize> {
    route.split('/').position(|s| s == LANG_SEGMENT)
}

/// The languages an application answers in.
#[doc(hidden)]
#[derive(Debug)]
pub struct SiteLangs {
    /// The application's own first: `x-default` names it.
    pub(crate) langs: Vec<Lang>,
    /// Listed in `.with_lang(vec![…])`: a browser gets no other.
    pub(crate) listed: bool,
    /// The home page's route when it is written with `{lang}`: `/` leads there.
    pub(crate) home: Option<String>,
}

impl SiteLangs {
    /// `listed`, the languages of `.with_lang(vec![…])`. When it is empty,
    /// `{lang}` takes the ones of the project's `locales/` folder, or every
    /// loaded one without a folder. `own`, the application's, always counts.
    pub(crate) fn new(
        own: Lang,
        listed: Vec<Lang>,
        project: &[Lang],
        home: Option<String>,
    ) -> Self {
        let is_listed = !listed.is_empty();
        let accepted = if is_listed {
            listed
        } else if project.is_empty() {
            Lang::available()
        } else {
            project.to_vec()
        };
        let mut langs = vec![own];
        for lang in accepted {
            if !langs.contains(&lang) {
                langs.push(lang);
            }
        }
        Self {
            langs,
            listed: is_listed,
            home,
        }
    }

    /// The language written `code`, when `{lang}` takes it.
    pub(crate) fn find(&self, code: &str) -> Option<Lang> {
        self.langs.iter().copied().find(|lang| lang.code() == code)
    }

    /// Whether `/` leads to the home page in the visitor's language.
    pub(crate) fn has_home(&self) -> bool {
        self.home.is_some()
    }

    /// The language a `{lang}` address is written in: the one being answered,
    /// or the application's own when `{lang}` doesn't take it.
    pub(crate) fn address_lang(&self) -> Lang {
        let current = current_lang();
        if self.langs.contains(&current) {
            current
        } else {
            self.langs.first().copied().unwrap_or(current)
        }
    }
}
