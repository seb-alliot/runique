use std::sync::Arc;

use super::{DeclaredAdminRoute, paths_overlap};
use crate::{
    admin::{AdminStaging, router::AdminView},
    config::lang::SiteLangs,
    translation::Lang,
};

/// A site in French and English.
fn french_english() -> SiteLangs {
    SiteLangs::new(Lang::Fr, vec![Lang::En], &[], None)
}

#[test]
fn a_lang_segment_only_takes_the_languages_of_the_site() {
    let langs = french_english();
    for (a, b) in [
        ("/{lang}", "/fr"),
        ("/en/x", "/{lang}/x"),
        ("/{lang}/x", "/{page}/x"),
        ("/{lang}/{id}", "/fr/42"),
    ] {
        assert!(paths_overlap(a, b, Some(&langs)), "{a} / {b}");
    }
    for (a, b) in [("/{lang}", "/stats"), ("/de/x", "/{lang}/x")] {
        assert!(!paths_overlap(a, b, Some(&langs)), "{a} / {b}");
        assert!(paths_overlap(a, b, None), "one language: {a} / {b}");
    }
    assert!(paths_overlap("/{page}", "/stats", Some(&langs)));
}

#[test]
fn overlapping_paths() {
    for (a, b) in [
        ("/a/b", "/a/b"),
        ("/a/{id}", "/a/42"),
        ("/a/42", "/a/{id}"),
        ("/a/{x}", "/a/{id}"),
        ("/a/{*rest}", "/a/b/c"),
        ("/a/b/c", "/a/{*rest}"),
        ("a/b/", "/a/b"),
    ] {
        assert!(paths_overlap(a, b, None), "{a} / {b}");
    }
    for (a, b) in [
        ("/a/b", "/a/c"),
        ("/a/b", "/a/b/c"),
        ("/a/b/c", "/a/b"),
        ("/a/{id", "/a/42"),
        ("/a/42", "/a/id}"),
    ] {
        assert!(!paths_overlap(a, b, None), "{a} / {b}");
    }
}

/// The accounts admin (`users`) is always registered.
fn staging(routes: &[(&str, &str, AdminView)], public: &[&str]) -> AdminStaging {
    let mut s = AdminStaging::new();
    s.enabled = true;
    s.public_route_paths = public.iter().map(|p| p.to_string()).collect();
    s.declared_routes = routes
        .iter()
        .map(|(path, name, overrides)| DeclaredAdminRoute {
            path: path.to_string(),
            name: name.to_string(),
            model_key: "users".to_string(),
            handler: axum::routing::get(|| async { "" }),
            overrides: *overrides,
        })
        .collect();
    s
}

fn errors(routes: &[(&str, &str, AdminView)], public: &[&str]) -> String {
    staging(routes, public)
        .validate()
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default()
}

use AdminView::{Detail, Standalone};

#[test]
fn valid_declarations_pass() {
    assert_eq!(
        errors(
            &[
                ("/accounts/{id}", "a", Detail),
                ("/report", "b", Standalone),
                ("/stats", "c", Standalone),
                ("/administrator", "d", Standalone),
            ],
            &["/other"],
        ),
        ""
    );
}

#[test]
fn a_path_must_be_absolute_without_trailing_slash() {
    for path in ["report", "/report/"] {
        assert!(
            errors(&[(path, "a", Standalone)], &[]).contains("must be an absolute path"),
            "{path}"
        );
    }
}

#[test]
fn a_detail_override_needs_exactly_one_id() {
    for path in [
        "/accounts",
        "/accounts/{id}/{id}",
        "/accounts/{id}/tab/{tab}",
        "/accounts/{x}",
    ] {
        assert!(
            errors(&[(path, "a", Detail)], &[]).contains("exactly one `{id}`"),
            "{path}"
        );
    }
}

fn errors_by_language(routes: &[(&str, &str, AdminView)], public: &[&str]) -> String {
    let mut s = staging(routes, public);
    s.site.site_langs = Some(Arc::new(french_english()));
    s.validate()
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default()
}

#[test]
fn a_home_page_by_language_leaves_the_admin_routes_free() {
    let stats = [("/stats", "a", Standalone)];
    assert_eq!(errors_by_language(&stats, &["/{lang}"]), "");
    let french = [("/fr", "a", Standalone)];
    assert!(errors_by_language(&french, &["/{lang}"]).contains("overlaps a public route"));
}

#[test]
fn a_detail_override_takes_a_lang_on_a_site_of_several_languages() {
    let by_language = [("/{lang}/accounts/{id}", "a", Detail)];
    assert_eq!(errors_by_language(&by_language, &[]), "");
    assert!(errors(&by_language, &[]).contains("exactly one `{id}`"));
    for path in [
        "/{lang}/accounts",
        "/{lang}/{lang}/{id}",
        "/{lang}/{tab}/{id}",
    ] {
        assert!(
            errors_by_language(&[(path, "a", Detail)], &[]).contains("exactly one `{id}`"),
            "{path}"
        );
    }
}

#[test]
fn a_parameter_in_the_admin_address_is_refused() {
    for (mount, path) in [
        ("{lang}", "/admin"),
        ("", "/{lang}/admin"),
        ("{x}", "/admin"),
    ] {
        let mut s = AdminStaging::new().enable().path(path).prefix(mount);
        s.site.site_langs = Some(Arc::new(french_english()));
        let error = s
            .validate()
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert!(
            error.contains("must be a fixed address"),
            "{mount} {path}: {error}"
        );
    }
}

#[test]
fn a_public_route_on_the_same_path_is_refused() {
    assert!(
        errors(&[("/report/{id}", "a", Standalone)], &["/report/{x}"])
            .contains("overlaps a public route")
    );
}

#[test]
fn the_admin_namespace_is_refused() {
    for path in ["/admin", "/admin/report"] {
        assert!(
            errors(&[(path, "a", Standalone)], &[]).contains("admin URL namespace"),
            "{path}"
        );
    }
}

#[test]
fn the_same_path_twice_is_refused() {
    assert!(
        errors(
            &[("/report", "a", Standalone), ("/report", "b", Standalone)],
            &[]
        )
        .contains("declared more than once")
    );
}

#[test]
fn a_view_overridden_twice_is_refused() {
    assert!(
        errors(
            &[
                ("/accounts/{id}", "a", Detail),
                ("/people/{id}", "b", Detail)
            ],
            &[]
        )
        .contains("overridden more than once")
    );
}

#[test]
fn declared_routes_need_the_admin_enabled() {
    let mut s = staging(&[("/report", "a", Standalone)], &[]);
    s.enabled = false;
    let error = s
        .validate()
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(error.contains("the admin is disabled"), "{error}");

    let mut s = staging(&[], &[]);
    s.enabled = false;
    assert!(s.validate().is_ok(), "nothing declared, nothing to refuse");
}

#[test]
fn the_same_name_twice_is_refused() {
    assert!(
        errors(
            &[("/report", "a", Standalone), ("/stats", "a", Standalone)],
            &[]
        )
        .contains("admin route name `a` is declared more than once")
    );
}
