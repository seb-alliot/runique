use std::sync::Arc;

use super::AdminCachePolicy;
use crate::{config::lang::SiteLangs, translation::Lang};

#[test]
fn protects_admin_prefix_and_declared_route_patterns() {
    let policy = AdminCachePolicy::new(
        "/secret/admin".to_string(),
        vec![
            "/view-user".to_string(),
            "/reports/{id}/detail".to_string(),
            "/literal/{id".to_string(),
        ],
        None,
    );

    for path in [
        "/secret/admin",
        "/secret/admin/users/list",
        "/view-user",
        "/reports/42/detail",
    ] {
        assert!(policy.protects(path), "{path}");
    }

    for path in [
        "/secret/administrator",
        "/public",
        "/view-user/extra",
        "/reports/42/detail/extra",
        "/literal/42",
    ] {
        assert!(!policy.protects(path), "{path}");
    }
}

#[test]
fn a_route_by_language_only_protects_the_languages_of_the_site() {
    let langs = SiteLangs::new(Lang::Fr, vec![Lang::En], &[], None);
    let policy = AdminCachePolicy::new(
        "/admin".to_string(),
        vec!["/{lang}/stats".to_string()],
        Some(Arc::new(langs)),
    );
    for path in ["/fr/stats", "/en/stats"] {
        assert!(policy.protects(path), "{path}");
    }
    assert!(!policy.protects("/about/stats"));
}
