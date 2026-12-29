use axum::routing::get;

use super::*;

fn page() -> MethodRouter {
    get(|| async {})
}

#[test]
fn the_root_is_free_until_a_route_takes_it() {
    assert!(Routes::new().root_is_free());
    assert!(Routes::new().route("/about", page()).root_is_free());
    assert!(!Routes::new().route("/", page()).root_is_free());
}

#[test]
fn the_home_page_in_each_language_is_the_lang_segment_alone() {
    let home = |path: &str| Routes::new().route(path, page()).lang_home();
    assert_eq!(home("/{lang}").as_deref(), Some("/{lang}"));
    assert_eq!(home("/{lang}/").as_deref(), Some("/{lang}/"));
    assert_eq!(home("/{lang}/pricing"), None);
    assert_eq!(home("/{slug}"), None);
    assert_eq!(home("/"), None);
}

// The paths of a plain Axum router can't be read back: `/` may be one.
#[test]
fn the_root_is_not_surely_free_once_a_plain_router_is_part_of_the_set() {
    assert!(!Routes::from(Router::new()).root_is_free());
    assert!(!Routes::new().merge(Router::new()).root_is_free());
}

#[cfg(feature = "admin")]
#[test]
fn an_admin_route_takes_the_root_only_when_it_is_declared_there() {
    let declared_at = |path: &str| {
        let mut routes = Routes::new();
        routes.add_admin_route::<crate::auth::user::Entity>(
            path,
            "page",
            page(),
            AdminView::Standalone,
        );
        routes.root_is_free()
    };
    assert!(declared_at("/gated/page"), "the root is left free");
    assert!(!declared_at("/"));
    assert!(!declared_at(""), "an empty path is the root");
}
