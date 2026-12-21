//! The routes written with a `{lang}` segment (`/{lang}/blog/{slug}`): their
//! address names the language of the page, and `{% hreflang %}` links the
//! same page in each of the others.
use std::sync::Arc;

use axum::{
    body::Body,
    extract::{MatchedPath, Request, State},
    http::{Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use serde::Serialize;

use crate::translation::{Lang, current_lang};

/// The segment of a route that names the language.
pub(crate) const LANG_SEGMENT: &str = "{lang}";

/// The cookie holding the language a visitor chose, by its code (`lang=en`).
/// The project writes it; Runique only reads it.
const LANG_COOKIE: &str = "lang";

/// Where `route` has its `{lang}` among its segments.
pub(crate) fn lang_position(route: &str) -> Option<usize> {
    route.split('/').position(|s| s == LANG_SEGMENT)
}

/// The languages an application answers in.
#[doc(hidden)]
#[derive(Debug)]
pub struct SiteLangs {
    /// The application's own first: `x-default` names it.
    langs: Vec<Lang>,
    /// Listed in `.with_lang(vec![…])`: a browser gets no other.
    listed: bool,
    /// The home page's route when it is written with `{lang}`: `/` leads there.
    home: Option<String>,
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

    /// The home page in the visitor's language, for a `/` no route serves.
    fn home_of(&self, req: &Request<Body>) -> Option<String> {
        let home = self.home.as_deref()?;
        let unserved = req.uri().path() == "/" && req.extensions().get::<MatchedPath>().is_none();
        if !unserved || !matches!(*req.method(), Method::GET | Method::HEAD) {
            return None;
        }
        let path = home.replace(LANG_SEGMENT, self.address_lang().code());
        Some(match req.uri().query() {
            Some(query) => format!("{path}?{query}"),
            None => path,
        })
    }

    /// The language of the visitor when the address names none: the one it
    /// chose, else the one of its browser.
    pub(super) fn of_visitor(&self, req: &Request<Body>) -> Option<Lang> {
        self.chosen(req).or_else(|| self.of_browser(req))
    }

    /// The language of the `lang` cookie, when the site has it. The cookie is
    /// the visitor's to write: it only picks among the site's languages.
    fn chosen(&self, req: &Request<Body>) -> Option<Lang> {
        let code = req
            .headers()
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find_map(|(name, value)| (name == LANG_COOKIE).then_some(value))?;
        self.find(code)
    }

    /// The language the browser asks for, among the ones it may get.
    fn of_browser(&self, req: &Request<Body>) -> Option<Lang> {
        let header = req.headers().get(header::ACCEPT_LANGUAGE)?.to_str().ok()?;
        if self.listed {
            Lang::from_accept_language_among(header, &self.langs)
        } else {
            Lang::from_accept_language(header)
        }
    }
}

/// What a `{lang}` route gives the request: its language, and what it takes
/// to write its address in the others.
#[derive(Clone, Debug)]
pub struct LangRoute {
    pub lang: Lang,
    path: String,
    /// Where the language is among the segments of `path`.
    lang_at: usize,
    site: Arc<SiteLangs>,
}

/// One `<link rel="alternate">` of `{% hreflang %}`.
#[derive(Debug, Serialize)]
pub struct Alternate {
    pub hreflang: &'static str,
    pub href: String,
}

/// Where the route axum picked for the request has its `{lang}`.
fn lang_segment(req: &Request<Body>) -> Option<usize> {
    lang_position(req.extensions().get::<MatchedPath>()?.as_str())
}

impl LangRoute {
    /// `None` outside the `{lang}` routes, and for a language the site
    /// doesn't have. Only a language's own code counts: an alias (`fr-FR`)
    /// would give the same page a second address.
    pub(super) fn of(req: &Request<Body>, site: &Arc<SiteLangs>) -> Option<Self> {
        let lang_at = lang_segment(req)?;
        let path = req.uri().path();
        let written = path.split('/').nth(lang_at)?;
        let lang = site.find(written)?;
        Some(Self {
            lang,
            path: path.to_string(),
            lang_at,
            site: Arc::clone(site),
        })
    }

    fn path_in(&self, lang: Lang) -> String {
        let segments: Vec<&str> = self
            .path
            .split('/')
            .enumerate()
            .map(|(at, s)| if at == self.lang_at { lang.code() } else { s })
            .collect();
        segments.join("/")
    }

    /// The same page in each language of the site, then `x-default` in the
    /// application's own; absolute when `public_url` is known.
    #[must_use]
    pub fn alternates(&self, public_url: Option<&str>) -> Vec<Alternate> {
        let base = public_url.unwrap_or("").trim_end_matches('/');
        let link = |hreflang: &'static str, lang: Lang| Alternate {
            hreflang,
            href: format!("{base}{}", self.path_in(lang)),
        };
        let own = self.site.langs.first().copied().unwrap_or(self.lang);
        self.site
            .langs
            .iter()
            .map(|lang| link(lang.code(), *lang))
            .chain([link("x-default", own)])
            .collect()
    }
}

/// 404 for a `{lang}` route asked in a language the site doesn't have: its
/// handler would take any text there. Inside the error handler, which writes
/// the page.
///
/// And `/` sent to the home page in the visitor's language, when the home
/// page is written with `{lang}`. Temporary: the target depends on the visitor.
pub(crate) async fn lang_route_middleware(
    State(site): State<Arc<SiteLangs>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    if let Some(home) = site.home_of(&req) {
        return Redirect::temporary(&home).into_response();
    }
    if lang_segment(&req).is_some() && req.extensions().get::<LangRoute>().is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    next.run(req).await
}
