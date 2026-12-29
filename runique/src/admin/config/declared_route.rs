//! A route the project declares in the admin's constraint, and what it may overlap.
use axum::routing::MethodRouter;

use crate::{
    admin::router::AdminView,
    config::lang::{LANG_SEGMENT, SiteLangs},
};

/// An admin route declaration retained from `urlpatterns!` until build.
pub(crate) struct DeclaredAdminRoute {
    pub(crate) path: String,
    pub(crate) name: String,
    pub(crate) model_key: String,
    pub(crate) handler: MethodRouter,
    pub(crate) overrides: AdminView,
}

/// Whether one address may belong to both routes. On a site of several
/// languages (`langs`), `{lang}` only takes its languages: `/{lang}` leaves
/// `/stats` free, not `/fr`.
pub(in crate::admin) fn paths_overlap(left: &str, right: &str, langs: Option<&SiteLangs>) -> bool {
    let left: Vec<_> = left
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    let right: Vec<_> = right
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    for (a, b) in left.iter().zip(right.iter()) {
        if a.starts_with("{*") || b.starts_with("{*") {
            return true;
        }
        if !segments_meet(a, b, langs) {
            return false;
        }
    }
    left.len() == right.len()
}

fn segments_meet(a: &str, b: &str, langs: Option<&SiteLangs>) -> bool {
    let is_param = |segment: &str| segment.starts_with('{') && segment.ends_with('}');
    match (is_param(a), is_param(b)) {
        (true, true) => true,
        (false, false) => a == b,
        (true, false) => param_takes(a, b, langs),
        (false, true) => param_takes(b, a, langs),
    }
}

fn param_takes(param: &str, value: &str, langs: Option<&SiteLangs>) -> bool {
    match langs {
        Some(langs) if param == LANG_SEGMENT => langs.find(value).is_some(),
        _ => true,
    }
}

/// Whether the parameters of a route replacing Detail are the ones a row's
/// link fills: `{id}`, and `{lang}` at most once on a site of several languages.
pub(in crate::admin) fn detail_params_are_filled(path: &str, langs: Option<&SiteLangs>) -> bool {
    let (lang, others): (Vec<&str>, Vec<&str>) = path
        .split('/')
        .filter(|part| part.starts_with('{'))
        .partition(|part| langs.is_some() && *part == LANG_SEGMENT);
    others == ["{id}"] && lang.len() <= 1
}

#[cfg(test)]
#[path = "tests/declared_route_tests.rs"]
mod declared_route_tests;
