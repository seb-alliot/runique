//! Admin and core staging builders keep what they're given — written from
//! cargo-mutants survivors (2026-10-02): each could return a default staging,
//! dropping the rest of the configuration, without a test failing.
use axum::{Router, routing::get};
#[cfg(feature = "admin")]
use runique::app::staging::AdminStaging;
#[cfg(feature = "admin")]
use runique::auth::LoginGuard;
use runique::{
    app::{RuniqueApp, staging::CoreStaging},
    config::RuniqueConfig,
};
use sea_orm::Database;
use serial_test::serial;

#[cfg(feature = "admin")]
#[test]
fn admin_staging_builders_keep_every_setting() {
    let a = AdminStaging::new()
        .site_title("Back-office")
        .no_robots_txt()
        .sitemap("https://site.example/sitemap.xml")
        .page_size(7)
        .view_site_url("https://site.example")
        .resource_order(["users", "posts"])
        .with_login_guard(LoginGuard::new().max_attempts(3))
        .templates(|t| t.with_list("theme/list.html"));

    assert_eq!(
        a.config.site_title, "Back-office",
        "earlier settings survive"
    );
    assert!(!a.robots_txt);
    assert_eq!(
        a.sitemap_url.as_deref(),
        Some("https://site.example/sitemap.xml")
    );
    assert_eq!(a.config.page_size, 7);
    assert_eq!(a.config.view_site_href(), "https://site.example");
    assert_eq!(a.config.resource_order, ["users", "posts"]);
    assert_eq!(
        a.config.login_guard.as_ref().map(|g| g.max_attempts),
        Some(3)
    );
    assert_eq!(a.config.templates.list.resolve(), "theme/list.html");
}

/// `filter_size` and `search_max_len` return the staging they were called on,
/// with what was set before and after, and the value given.
#[cfg(feature = "admin")]
#[test]
fn filter_size_and_search_max_len_keep_every_setting() {
    let default = AdminStaging::new();
    let a = AdminStaging::new()
        .site_title("Back-office")
        .page_size(7)
        .filter_size(4)
        .search_max_len(40)
        .no_robots_txt();

    assert_eq!(a.config.filter_size, 4);
    assert_eq!(a.config.search_max_len, 40);
    assert_ne!(
        default.config.filter_size, 4,
        "the default is another value"
    );
    assert_ne!(default.config.search_max_len, 40);
    assert_eq!(a.config.site_title, "Back-office");
    assert_eq!(a.config.page_size, 7);
    assert!(!a.robots_txt);

    // Each on its own, right after another setting.
    let only_filter = AdminStaging::new().site_title("Back-office").filter_size(4);
    assert_eq!(only_filter.config.site_title, "Back-office");
    assert_eq!(only_filter.config.filter_size, 4);
    let only_search = AdminStaging::new()
        .site_title("Back-office")
        .search_max_len(40);
    assert_eq!(only_search.config.site_title, "Back-office");
    assert_eq!(only_search.config.search_max_len, 40);

    // The config's own floor of one still applies through the staging.
    assert_eq!(AdminStaging::new().filter_size(0).config.filter_size, 1);
    assert_eq!(
        AdminStaging::new().search_max_len(0).config.search_max_len,
        1
    );
}

#[derive(Debug, PartialEq)]
struct SearchClient(u8);

#[tokio::test]
#[serial]
async fn an_extra_db_is_reachable_from_the_engine() {
    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    let app = RuniqueApp::builder(config)
        .with_database(Database::connect("sqlite::memory:").await.unwrap())
        .core(|c| c.with_extra_db(SearchClient(7)))
        .routes(Router::new().route("/", get(|| async { "ok" })))
        .static_files(|s| s.enabled(false))
        .build()
        .await
        .unwrap();
    assert_eq!(
        app.engine.extension::<SearchClient>().as_deref(),
        Some(&SearchClient(7))
    );
    // `custom_db` is the older name of `extension`: same answer, both sides.
    assert_eq!(
        app.engine.custom_db::<SearchClient>().as_deref(),
        Some(&SearchClient(7))
    );
    assert!(app.engine.custom_db::<String>().is_none());
}

#[test]
fn a_database_config_makes_the_core_ready() {
    assert!(CoreStaging::new().validate().is_err(), "no database at all");
    let db = runique::db::DatabaseConfig::from_url("sqlite://unused.db")
        .unwrap()
        .build();
    let core = CoreStaging::new().with_database_config(db);
    assert!(core.validate().is_ok());
    assert!(core.is_ready());
}
