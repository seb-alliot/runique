//! `.share_session_between()`: the hosts it links share one session cookie,
//! may send forms to one another and call one another; a neighbour that isn't
//! listed gets none of it.
use axum::{
    Extension, Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
    routing::get,
};
use runique::{
    app::{RuniqueApp, staging::MiddlewareStaging},
    config::RuniqueConfig,
    security::csrf::CsrfToken,
};
use sea_orm::Database;
use serial_test::serial;
use tower::ServiceExt;

const HOSTS: [&str; 2] = ["site.test", "app.site.test"];

/// Hands the visitor its token, which opens its session.
async fn page(Extension(token): Extension<CsrfToken>) -> String {
    token.masked().unwrap().as_str().to_string()
}

async fn build(
    dev: bool,
    settings: impl FnOnce(MiddlewareStaging) -> MiddlewareStaging,
) -> Result<Router, String> {
    let mut config = RuniqueConfig::from_env();
    config.dev = dev;
    config.server.security.secret_key =
        "a-long-enough-test-secret-key-for-production-0123456789".into();
    RuniqueApp::builder(config)
        .with_database(Database::connect("sqlite::memory:").await.unwrap())
        .routes(Router::new().route("/", get(page).post(|| async { "received" })))
        .static_files(|s| s.enabled(false))
        .middleware(settings)
        .build()
        .await
        .map(|app| app.router)
        .map_err(|e| e.to_string())
}

async fn linked_app() -> Router {
    build(false, |m| m.share_session_between(HOSTS.to_vec()))
        .await
        .unwrap()
}

async fn visit(app: &Router, host: &str) -> Response {
    let request = Request::get("/").header(header::HOST, host);
    app.clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

fn cookie_set(response: &Response) -> String {
    let cookie = &response.headers()[header::SET_COOKIE];
    cookie.to_str().unwrap().to_string()
}

/// A form sent to `site.test` by a page of `origin`, as a browser announces it.
async fn form_from(app: &Router, origin: &str) -> StatusCode {
    let request = Request::post("/")
        .header(header::HOST, "site.test")
        .header(header::ORIGIN, origin)
        .header("sec-fetch-site", "same-site")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
    app.clone()
        .oneshot(request.body(Body::from("title=x")).unwrap())
        .await
        .unwrap()
        .status()
}

async fn preflight(app: &Router, origin: &str) -> Response {
    let request = Request::builder()
        .method(Method::OPTIONS)
        .uri("/")
        .header(header::HOST, "site.test")
        .header(header::ORIGIN, origin)
        .header("access-control-request-method", "POST")
        .header("access-control-request-headers", "x-csrf-token");
    app.clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

/// The origin and the credentials a preflight allows.
fn allowed(response: &Response) -> (Option<&str>, bool) {
    let read = |name| response.headers().get(name).map(|v| v.to_str().unwrap());
    (
        read("access-control-allow-origin"),
        read("access-control-allow-credentials") == Some("true"),
    )
}

#[tokio::test]
#[serial]
async fn the_cookie_reaches_every_linked_host_and_opens_one_session() {
    let app = linked_app().await;
    let first = visit(&app, "app.site.test").await;
    let cookie = cookie_set(&first);
    assert!(cookie.starts_with("shared_id="), "{cookie}");
    assert!(cookie.contains("Domain=site.test"), "{cookie}");
    assert!(cookie.contains("SameSite=Strict"), "{cookie}");
    assert!(cookie.contains("HttpOnly"), "{cookie}");
    assert!(cookie.contains("Secure"), "{cookie}");

    // The token received on one host is good on the other, with the cookie.
    let token = axum::body::to_bytes(first.into_body(), 1000).await.unwrap();
    let request = |token: &[u8]| {
        Request::post("/")
            .header(header::HOST, "site.test")
            .header(header::COOKIE, cookie.split(';').next().unwrap())
            .header(header::ORIGIN, "https://app.site.test")
            .header("sec-fetch-site", "same-site")
            .header(header::CONTENT_TYPE, "application/json")
            .header("X-CSRF-Token", token)
            .body(Body::from("{}"))
            .unwrap()
    };
    let answer = app.clone().oneshot(request(&token)).await.unwrap();
    assert_eq!(answer.status(), StatusCode::OK);
    let answer = app.oneshot(request(b"not-the-token")).await.unwrap();
    assert_eq!(answer.status(), StatusCode::FORBIDDEN, "still checked");
}

#[tokio::test]
#[serial]
async fn without_linked_hosts_the_cookie_stays_on_its_host() {
    let app = build(false, |m| m).await.unwrap();
    let cookie = cookie_set(&visit(&app, "site.test").await);
    assert!(cookie.starts_with("id="), "{cookie}");
    assert!(!cookie.contains("Domain"), "{cookie}");
    assert_eq!(
        form_from(&app, "https://app.site.test").await,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
#[serial]
async fn in_development_each_host_keeps_its_own_cookie() {
    let app = build(true, |m| m.share_session_between(HOSTS.to_vec()))
        .await
        .unwrap();
    let cookie = cookie_set(&visit(&app, "localhost:3000").await);
    assert!(!cookie.contains("Domain"), "{cookie}");
}

#[tokio::test]
#[serial]
async fn a_store_plugged_in_gets_the_same_cookie() {
    let app = build(false, |m| {
        m.with_session_store(tower_sessions::MemoryStore::default())
            .share_session_between(HOSTS.to_vec())
    })
    .await
    .unwrap();
    let cookie = cookie_set(&visit(&app, "site.test").await);
    assert!(cookie.starts_with("shared_id="), "{cookie}");
    assert!(cookie.contains("Domain=site.test"), "{cookie}");
}

#[tokio::test]
#[serial]
async fn a_form_is_accepted_from_a_linked_page_and_no_other() {
    let app = linked_app().await;
    assert_eq!(
        form_from(&app, "https://app.site.test").await,
        StatusCode::OK
    );
    for origin in [
        "https://blog.site.test",
        "http://app.site.test",
        "https://app.site.test.evil.com",
        "null",
    ] {
        assert_eq!(
            form_from(&app, origin).await,
            StatusCode::FORBIDDEN,
            "{origin}"
        );
    }
}

#[tokio::test]
#[serial]
async fn cors_answers_linked_hosts_and_gives_listed_origins_nothing_more() {
    let app = build(false, |m| {
        m.share_session_between(HOSTS.to_vec())
            .with_cors(|c| c.origin("https://partner.test"))
    })
    .await
    .unwrap();
    let linked = preflight(&app, "https://app.site.test").await;
    assert_eq!(allowed(&linked), (Some("https://app.site.test"), true));
    let listed = preflight(&app, "https://partner.test").await;
    assert_eq!(allowed(&listed), (Some("https://partner.test"), false));
    let neighbour = preflight(&app, "https://blog.site.test").await;
    assert_eq!(allowed(&neighbour), (None, false));
}

#[tokio::test]
#[serial]
async fn cors_open_to_all_gives_credentials_to_linked_hosts_only() {
    let app = build(false, |m| {
        m.share_session_between(HOSTS.to_vec())
            .with_cors(|c| c.any_origin())
    })
    .await
    .unwrap();
    let linked = preflight(&app, "https://app.site.test").await;
    assert_eq!(allowed(&linked), (Some("https://app.site.test"), true));
    let anyone = preflight(&app, "https://anyone.test").await;
    assert_eq!(allowed(&anyone), (Some("https://anyone.test"), false));
}

#[tokio::test]
#[serial]
async fn a_linked_host_is_accepted_beside_the_listed_ones() {
    let app = build(false, |m| {
        m.share_session_between(HOSTS.to_vec())
            .with_allowed_hosts(|h| h.host("other.test"))
    })
    .await
    .unwrap();
    for (host, status) in [
        ("app.site.test", StatusCode::OK),
        ("site.test", StatusCode::OK),
        ("other.test", StatusCode::OK),
        ("blog.site.test", StatusCode::BAD_REQUEST),
    ] {
        assert_eq!(visit(&app, host).await.status(), status, "{host}");
    }
}

#[tokio::test]
#[serial]
async fn hosts_no_cookie_can_join_stop_the_start() {
    let refusal = build(false, |m| {
        m.share_session_between(vec!["app.site.test", "blog.site.test"])
    })
    .await
    .unwrap_err();
    assert!(
        refusal.contains("app.site.test, blog.site.test"),
        "{refusal}"
    );
}
