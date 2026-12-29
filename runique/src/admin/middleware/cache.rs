//! The `Cache-Control` of the admin pages.
use std::sync::Arc;

use axum::{
    extract::{Request as AxumRequest, State},
    http::{HeaderValue, header::CACHE_CONTROL},
    middleware::Next,
    response::Response,
};

use crate::config::lang::{LANG_SEGMENT, SiteLangs};

#[derive(Clone)]
pub(crate) struct AdminCachePolicy {
    admin_prefix: String,
    declared_paths: Vec<String>,
    site_langs: Option<Arc<SiteLangs>>,
}

impl AdminCachePolicy {
    pub(crate) fn new(
        admin_prefix: String,
        declared_paths: Vec<String>,
        site_langs: Option<Arc<SiteLangs>>,
    ) -> Self {
        Self {
            admin_prefix: admin_prefix.trim_end_matches('/').to_string(),
            declared_paths,
            site_langs,
        }
    }

    fn protects(&self, path: &str) -> bool {
        (!self.admin_prefix.is_empty()
            && (path == self.admin_prefix || path.starts_with(&format!("{}/", self.admin_prefix))))
            || self
                .declared_paths
                .iter()
                .any(|pattern| route_pattern_matches(pattern, path, self.site_langs.as_deref()))
    }
}

/// Whether `path` is one of `pattern`'s. On a site of several languages,
/// `{lang}` only takes its languages: `/about/x` is not a `/{lang}/x`.
fn route_pattern_matches(pattern: &str, path: &str, langs: Option<&SiteLangs>) -> bool {
    let pattern_segments = pattern.split('/').filter(|segment| !segment.is_empty());
    let path_segments = path.split('/').filter(|segment| !segment.is_empty());
    let mut path_segments = path_segments;

    for segment in pattern_segments {
        if segment.starts_with("{*") && segment.ends_with('}') {
            return true;
        }
        let Some(path_segment) = path_segments.next() else {
            return false;
        };
        if segment == LANG_SEGMENT
            && let Some(langs) = langs
        {
            if langs.find(path_segment).is_none() {
                return false;
            }
            continue;
        }
        if !(segment.starts_with('{') && segment.ends_with('}') || segment == path_segment) {
            return false;
        }
    }

    path_segments.next().is_none()
}

pub(crate) async fn admin_no_store(
    State(policy): State<AdminCachePolicy>,
    request: AxumRequest,
    next: Next,
) -> Response {
    let protect = policy.protects(request.uri().path());
    let mut response = next.run(request).await;
    if protect {
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    response
}

#[cfg(test)]
#[path = "tests/cache.rs"]
mod cache_policy_tests;
