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

use crate::{
    config::lang::{LANG_SEGMENT, SiteLangs, lang_position},
    translation::Lang,
};

/// The cookie holding the language a visitor chose, by its code (`lang=en`).
/// The project writes it; Runique only reads it.
const LANG_COOKIE: &str = "lang";

impl SiteLangs {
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
