//! The routes written with `{lang}`: the address picks the language, `/` leads
//! to the home page in the visitor's, `{% link %}` and `{% hreflang %}` write
//! the addresses.
use axum::{
    Router,
    body::Body,
    http::{Method, Request as HttpRequest, StatusCode, header},
    response::Response,
};
use http_body_util::BodyExt;
use runique::{app::RuniqueApp, config::RuniqueConfig, prelude::*, translation::current_lang};
use sea_orm::Database;
use serial_test::serial;
use tower::ServiceExt;

const PAGE: &str = r#"[{{ lang }}]
home={% link "lr_home" %}
pricing={% link "lr_pricing" %}
english={% link "lr_pricing" lang="en" %}
query={% link "lr_pricing" query="a=1" %}
plain={% link "lr_plain" %}
{% if hreflang is defined %}{% hreflang %}{% endif %}"#;

async fn page(mut request: Request) -> AppResult<Response> {
    request.render("lang_page.html")
}

fn lang_routes() -> Routes {
    urlpatterns! {
        "/{lang}" => view! { page }, name = "lr_home",
        "/{lang}/pricing" => view! { page }, name = "lr_pricing",
        "/plain" => view! { page }, name = "lr_plain",
    }
}

/// A site in French answering in `langs`, or the refusal when it doesn't build.
async fn site(routes: Routes, langs: Vec<&'static str>, dev: bool) -> Result<Router, String> {
    site_with_statics(routes, langs, dev, false).await
}

/// [`site`], which serves its static files and media or not.
async fn site_with_statics(
    routes: Routes,
    langs: Vec<&'static str>,
    dev: bool,
    statics: bool,
) -> Result<Router, String> {
    let dir = std::env::temp_dir().join(format!("rq_lang_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("lang_page.html"), PAGE).unwrap();
    let mut config = RuniqueConfig::from_env();
    config.dev = dev;
    config.debug = false;
    config.server.security.secret_key =
        "a-long-enough-test-secret-key-for-production-0123456789".into();
    config.static_files.templates_dir = vec![dir.to_string_lossy().into_owned()];
    config.static_files.media_root = dir.join("media").to_string_lossy().into_owned();
    RuniqueApp::builder(config)
        .with_lang("fr")
        .with_public_url("https://mysite.com")
        .with_database(Database::connect("sqlite::memory:").await.unwrap())
        .routes(routes)
        .static_files(move |s| s.enabled(statics))
        .middleware(move |m| {
            m.with_session_store(tower_sessions::MemoryStore::default())
                .with_allowed_hosts(|h| h.enabled(false))
                .with_lang(langs)
        })
        .build()
        .await
        .map(|app| app.router)
        .map_err(|e| e.to_string())
}

/// Building a site sets the language of the process: the former one back after.
struct Before(runique::translation::Lang);

impl Before {
    fn keep() -> Self {
        Self(current_lang())
    }
}

impl Drop for Before {
    fn drop(&mut self) {
        runique_i18n::set_lang(self.0);
    }
}

async fn ask(app: &Router, method: Method, uri: &str, browser: &str) -> Response {
    let request = HttpRequest::builder()
        .method(method)
        .uri(uri)
        .header(header::ACCEPT_LANGUAGE, browser)
        .body(Body::empty())
        .unwrap();
    app.clone().oneshot(request).await.unwrap()
}

async fn text(resp: Response) -> String {
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8_lossy(&body).into_owned()
}

fn location(resp: &Response) -> Option<&str> {
    resp.headers().get(header::LOCATION)?.to_str().ok()
}

#[tokio::test]
#[serial]
async fn the_address_comes_before_the_browser() {
    let _before = Before::keep();
    let app = site(lang_routes(), vec!["fr", "en"], false).await.unwrap();
    let shown = text(ask(&app, Method::GET, "/en/pricing", "fr").await).await;
    assert!(shown.contains("[en]"), "{shown}");
}

#[tokio::test]
#[serial]
async fn a_language_the_site_does_not_have_is_not_found() {
    let _before = Before::keep();
    let app = site(lang_routes(), vec!["fr", "en"], false).await.unwrap();
    for path in ["/xx/pricing", "/de/pricing", "/fr-FR/pricing", "/de"] {
        let resp = ask(&app, Method::GET, path, "fr").await;
        assert_eq!(resp.status(), StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
#[serial]
async fn the_browser_only_gets_the_languages_listed() {
    let _before = Before::keep();
    let app = site(lang_routes(), vec!["fr", "en"], false).await.unwrap();
    for (browser, code) in [("de, en;q=0.5", "en"), ("de", "fr")] {
        let shown = text(ask(&app, Method::GET, "/plain", browser).await).await;
        assert!(shown.contains(&format!("[{code}]")), "{browser}: {shown}");
    }
}

#[tokio::test]
#[serial]
async fn an_unknown_language_listed_stops_the_start() {
    let _before = Before::keep();
    let refusal = site(lang_routes(), vec!["fr", "xx"], false)
        .await
        .expect_err("xx is no language");
    assert!(refusal.contains("\"xx\""), "{refusal}");
}

// In production from the engine's Tera, in development from the one loaded
// again for each page.
#[tokio::test]
#[serial]
async fn a_link_is_written_in_the_language_shown_unless_it_names_one() {
    let _before = Before::keep();
    for dev in [false, true] {
        let app = site(lang_routes(), vec!["fr", "en", "de"], dev)
            .await
            .unwrap();
        let shown = text(ask(&app, Method::GET, "/de/pricing", "fr").await).await;
        for line in [
            "home=/de\n",
            "pricing=/de/pricing\n",
            "english=/en/pricing\n",
            "query=/de/pricing?a=1\n",
            "plain=/plain\n",
        ] {
            assert!(shown.contains(line), "dev={dev} {line}: {shown}");
        }
        let shown = text(ask(&app, Method::GET, "/plain", "en").await).await;
        assert!(shown.contains("pricing=/en/pricing\n"), "{shown}");
        assert!(!shown.contains("hreflang="), "{shown}");
    }
}

#[tokio::test]
#[serial]
async fn hreflang_links_every_language_and_the_sites_own() {
    let _before = Before::keep();
    let app = site(lang_routes(), vec!["en"], false).await.unwrap();
    let shown = text(ask(&app, Method::GET, "/en/pricing", "en").await).await;
    for (code, path) in [("fr", "fr"), ("en", "en"), ("x-default", "fr")] {
        let link = format!(r#"hreflang="{code}" href="https://mysite.com/{path}/pricing""#);
        assert!(shown.contains(&link), "{link}: {shown}");
    }
}

// In development too, where Runique's welcome page takes a free `/`.
#[tokio::test]
#[serial]
async fn the_root_leads_to_the_home_page_in_the_visitors_language() {
    let _before = Before::keep();
    for dev in [false, true] {
        let app = site(lang_routes(), vec!["fr", "en"], dev).await.unwrap();
        for (uri, browser, target) in [
            ("/", "en", "/en"),
            ("/", "de", "/fr"),
            ("/?a=1&b=2", "en", "/en?a=1&b=2"),
        ] {
            let resp = ask(&app, Method::GET, uri, browser).await;
            assert_eq!(resp.status(), StatusCode::TEMPORARY_REDIRECT, "dev={dev}");
            assert_eq!(location(&resp), Some(target), "{uri} {browser}");
            let varies = resp
                .headers()
                .get_all(header::VARY)
                .iter()
                .any(|v| v == "accept-language");
            assert!(varies, "{uri} {browser}");
        }
        let resp = ask(&app, Method::POST, "/", "en").await;
        assert_eq!(location(&resp), None);
    }
}

// The static files are added after the middlewares: an address no route serves
// must still go through them.
#[tokio::test]
#[serial]
async fn the_static_files_leave_unserved_addresses_to_the_middlewares() {
    let _before = Before::keep();
    let app = site_with_statics(lang_routes(), vec!["fr", "en"], false, true)
        .await
        .unwrap();
    let resp = ask(&app, Method::GET, "/", "en").await;
    assert_eq!(resp.status(), StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(location(&resp), Some("/en"));

    let resp = ask(&app, Method::GET, "/fr/nowhere", "fr").await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    assert!(resp.headers().contains_key(header::CONTENT_SECURITY_POLICY));
    assert!(!text(resp).await.is_empty());
}

#[tokio::test]
#[serial]
async fn a_root_of_the_project_is_kept() {
    let _before = Before::keep();
    let routes = lang_routes().route("/", view! { page });
    let app = site(routes, vec!["fr", "en"], false).await.unwrap();
    let resp = ask(&app, Method::GET, "/", "en").await;
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
#[serial]
async fn without_a_home_page_by_language_the_root_stays_not_found() {
    let _before = Before::keep();
    let routes = urlpatterns! {
        "/{lang}/pricing" => view! { page }, name = "lr_pricing",
    };
    let app = site(routes, vec!["fr", "en"], false).await.unwrap();
    let resp = ask(&app, Method::GET, "/", "en").await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

async fn ask_with_cookie(app: &Router, uri: &str, browser: &str, cookie: &str) -> Response {
    let request = HttpRequest::builder()
        .uri(uri)
        .header(header::ACCEPT_LANGUAGE, browser)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    app.clone().oneshot(request).await.unwrap()
}

fn varies_with_cookie(resp: &Response) -> bool {
    resp.headers()
        .get_all(header::VARY)
        .iter()
        .any(|v| v == "cookie")
}

#[tokio::test]
#[serial]
async fn the_language_chosen_comes_before_the_browser() {
    let _before = Before::keep();
    let app = site(lang_routes(), vec!["fr", "en"], false).await.unwrap();

    let resp = ask_with_cookie(&app, "/", "fr", "a=b; lang=en").await;
    assert_eq!(location(&resp), Some("/en"));
    assert!(varies_with_cookie(&resp));

    let resp = ask_with_cookie(&app, "/plain", "fr", "lang=en").await;
    assert!(varies_with_cookie(&resp));
    let shown = text(resp).await;
    assert!(shown.contains("[en]"), "{shown}");
    assert!(shown.contains("home=/en\n"), "{shown}");
}

#[tokio::test]
#[serial]
async fn the_address_comes_before_the_language_chosen() {
    let _before = Before::keep();
    let app = site(lang_routes(), vec!["fr", "en"], false).await.unwrap();
    let resp = ask_with_cookie(&app, "/fr/pricing", "fr", "lang=en").await;
    assert!(!varies_with_cookie(&resp));
    let shown = text(resp).await;
    assert!(shown.contains("[fr]"), "{shown}");
}

#[tokio::test]
#[serial]
async fn a_cookie_naming_no_language_of_the_site_is_ignored() {
    let _before = Before::keep();
    let app = site(lang_routes(), vec!["fr", "en"], false).await.unwrap();
    for cookie in ["lang=de", "lang=<script>", "lang=", "xlang=fr", "lang"] {
        let shown = text(ask_with_cookie(&app, "/plain", "en", cookie).await).await;
        assert!(shown.contains("[en]"), "{cookie}: {shown}");
    }
}
