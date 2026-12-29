use axum::http::{HeaderMap, HeaderValue, header};

use super::came_from_admin;

fn headers(referer: &'static str) -> HeaderMap {
    let mut h = HeaderMap::new();
    h.insert(header::REFERER, HeaderValue::from_static(referer));
    h
}

#[test]
fn an_admin_page_is_recognised() {
    for referer in [
        "https://site.test/secret/admin",
        "https://site.test/secret/admin/",
        "https://site.test/secret/admin/users/list?page=2",
        "http://site.test:8000/secret/admin#top",
    ] {
        assert!(
            came_from_admin(&headers(referer), "/secret/admin"),
            "{referer}"
        );
    }
}

#[test]
fn anything_else_is_not() {
    assert!(!came_from_admin(&HeaderMap::new(), "/secret/admin"));
    for referer in [
        "https://site.test/secret/administrator",
        "https://site.test/secret",
        "https://site.test/",
        "https://site.test",
        "https://site.test/x/secret/admin",
        "https://site.test/?next=/secret/admin",
        "/secret/admin",
    ] {
        assert!(
            !came_from_admin(&headers(referer), "/secret/admin"),
            "{referer}"
        );
    }
}

#[test]
fn an_empty_prefix_never_matches() {
    assert!(!came_from_admin(&headers("https://site.test/"), ""));
}
