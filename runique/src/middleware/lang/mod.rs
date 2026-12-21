//! The language of each visitor, for the time of the request: the one its
//! address names on a `{lang}` route, else the one it chose (the `lang` cookie),
//! else the one of its `Accept-Language` header.
mod routes;

#[cfg(feature = "admin")]
pub(crate) use routes::LANG_SEGMENT;
#[doc(hidden)]
pub use routes::SiteLangs;
pub use routes::{Alternate, LangRoute};
pub(crate) use routes::{lang_position, lang_route_middleware};

use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Request, State},
    http::{HeaderValue, header},
    middleware::Next,
    response::Response,
};

use crate::{
    errors::build::BuildError,
    translation::{Lang, keys::framework::build::error::LANG_UNKNOWN, tf, with_lang},
};

/// Answers the request in the language its browser asks for, when Runique or
/// the project has it; in the application's own otherwise.
///
/// The header only ever picks a loaded language: its text is never written
/// back. Every answer says `Vary: Accept-Language`, so that a cache between
/// the visitor and the application never serves a page to someone who asked
/// for another language.
pub async fn lang_middleware(req: Request<Body>, next: Next) -> Response {
    let asked = req
        .headers()
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok())
        .and_then(Lang::from_accept_language);
    answer_in(asked, req, next).await
}

/// [`lang_middleware`] for a site built with `.with_lang(vec![…])`: on a
/// `{lang}` route, the address decides; elsewhere the `lang` cookie comes
/// before the browser. Only the languages of the site are given. An answer
/// that read the cookie says `Vary: Cookie` too.
pub(crate) async fn site_lang_middleware(
    State(site): State<Arc<SiteLangs>>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    if let Some(route) = LangRoute::of(&req, &site) {
        let lang = route.lang;
        // For `{% hreflang %}`.
        req.extensions_mut().insert(route);
        return answer_in(Some(lang), req, next).await;
    }
    let asked = site.of_visitor(&req);
    let mut response = answer_in(asked, req, next).await;
    response
        .headers_mut()
        .append(header::VARY, HeaderValue::from_static("cookie"));
    response
}

/// The loaded language that answers to `code`. An error naming the loaded ones
/// otherwise: a typo doesn't go unnoticed.
pub(crate) fn find_lang(code: &str) -> Result<Lang, BuildError> {
    Lang::find(code).ok_or_else(|| {
        let loaded: Vec<&str> = Lang::available().iter().map(Lang::code).collect();
        BuildError::validation(tf(LANG_UNKNOWN, &[code.to_string(), loaded.join(", ")]))
    })
}

async fn answer_in(asked: Option<Lang>, req: Request<Body>, next: Next) -> Response {
    let mut response = match asked {
        Some(lang) => with_lang(lang, next.run(req)).await,
        None => next.run(req).await,
    };
    // Added, never set: compression has its own `Vary: Accept-Encoding`.
    response
        .headers_mut()
        .append(header::VARY, HeaderValue::from_static("accept-language"));
    response
}
