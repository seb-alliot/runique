// Tests pour error_handler_middleware

use std::{collections::HashMap, sync::Arc};

use axum::{Extension, Router, http::StatusCode, middleware, routing::get};
use http_body_util::BodyExt;
use runique::{
    config::app::RuniqueConfig,
    errors::{AppError, ErrorContext, RequestSnapshot, RuniqueError},
    middleware::errors::error_pages::error_handler_middleware,
};

use crate::helpers::{
    request,
    server::{build_engine, build_engine_with},
};

// ═══════════════════════════════════════════════════════════════
// Builders locaux
// ═══════════════════════════════════════════════════════════════

/// Router minimal avec error_handler_middleware en mode production (debug=false).
async fn build_error_app() -> Router {
    let engine = build_engine().await; // debug=false par défaut

    Router::new()
        .route("/ok", get(|| async { "ok" }))
        .route(
            "/error500",
            get(|| async { StatusCode::INTERNAL_SERVER_ERROR }),
        )
        .layer(middleware::from_fn(error_handler_middleware))
        .layer(Extension(engine))
}

/// Même router mais avec debug=true.
async fn build_debug_error_app() -> Router {
    let engine = build_engine_with(|e| Arc::make_mut(&mut e.config).debug = true).await;

    Router::new()
        .route("/ok", get(|| async { "ok" }))
        .route(
            "/error500",
            get(|| async { StatusCode::INTERNAL_SERVER_ERROR }),
        )
        .layer(middleware::from_fn(error_handler_middleware))
        .layer(Extension(engine))
}

async fn bad_query() -> Box<AppError> {
    Box::new(AppError::new(ErrorContext::bad_request(
        "page: invalid digit",
    )))
}

// ═══════════════════════════════════════════════════════════════
// Tests struct
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_request_info_helper_struct() {
    let mut headers = HashMap::new();
    headers.insert("x-test-header".to_string(), "valeur".to_string());
    let helper = RequestSnapshot {
        method: "GET".to_string(),
        path: "/".to_string(),
        query: Some("a=1".to_string()),
        headers: headers.clone(),
    };
    assert_eq!(helper.method, "GET");
    assert_eq!(helper.path, "/");
    assert_eq!(helper.query, Some("a=1".to_string()));
    assert_eq!(helper.headers.get("x-test-header").unwrap(), "valeur");
}

#[test]
fn test_request_info_helper_sans_query() {
    let helper = RequestSnapshot {
        method: "POST".to_string(),
        path: "/submit".to_string(),
        query: None,
        headers: HashMap::new(),
    };
    assert_eq!(helper.method, "POST");
    assert!(helper.query.is_none());
    assert!(helper.headers.is_empty());
}

#[test]
fn test_runique_config_debug_false_par_defaut() {
    let config = RuniqueConfig::default();
    assert!(!config.debug, "debug doit être false par défaut");
}

// ═══════════════════════════════════════════════════════════════
// Tests d'intégration — mode production (debug=false)
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_200_passe_sans_modification() {
    let resp = request::get(build_error_app().await, "/ok").await;
    assert_eq!(resp.status(), 200);
}

#[tokio::test]
async fn test_404_retourne_404() {
    let resp = request::get(build_error_app().await, "/route_inexistante").await;
    assert_eq!(resp.status(), 404);
}

#[tokio::test]
async fn test_404_retourne_html() {
    let resp = request::get(build_error_app().await, "/introuvable").await;
    assert_eq!(resp.status(), 404);
    let ct = resp
        .headers()
        .get("content-type")
        .expect("Content-Type absent")
        .to_str()
        .unwrap();
    assert!(ct.contains("text/html"), "attendu text/html, obtenu: {ct}");
}

#[tokio::test]
async fn test_404_body_contient_404() {
    let resp = request::get(build_error_app().await, "/introuvable").await;
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8_lossy(&body);
    assert!(html.contains("404"), "Le body devrait contenir '404'");
}

#[tokio::test]
async fn test_500_retourne_500() {
    let resp = request::get(build_error_app().await, "/error500").await;
    assert_eq!(resp.status(), 500);
}

#[tokio::test]
async fn test_500_retourne_html() {
    let resp = request::get(build_error_app().await, "/error500").await;
    let ct = resp
        .headers()
        .get("content-type")
        .expect("Content-Type absent")
        .to_str()
        .unwrap();
    assert!(ct.contains("text/html"), "attendu text/html, obtenu: {ct}");
}

#[tokio::test]
async fn test_500_body_contient_500() {
    let resp = request::get(build_error_app().await, "/error500").await;
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8_lossy(&body);
    assert!(html.contains("500"), "Le body devrait contenir '500'");
}

// ═══════════════════════════════════════════════════════════════
// Tests d'intégration — mode debug (debug=true)
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_debug_200_passe_sans_modification() {
    let resp = request::get(build_debug_error_app().await, "/ok").await;
    assert_eq!(resp.status(), 200);
}

#[tokio::test]
async fn test_debug_404_retourne_html() {
    // En mode debug, Tera::default() n'a pas de template "debug" →
    // critical_error_html() est appelé → retourne HTML
    let resp = request::get(build_debug_error_app().await, "/introuvable").await;
    let ct = resp
        .headers()
        .get("content-type")
        .expect("Content-Type absent")
        .to_str()
        .unwrap();
    assert!(ct.contains("text/html"), "attendu text/html en mode debug");
}

#[tokio::test]
async fn test_debug_500_retourne_html() {
    let resp = request::get(build_debug_error_app().await, "/error500").await;
    let ct = resp
        .headers()
        .get("content-type")
        .expect("Content-Type absent")
        .to_str()
        .unwrap();
    assert!(ct.contains("text/html"), "attendu text/html en mode debug");
}

#[tokio::test]
async fn test_debug_body_contient_info_erreur() {
    // Sans template "debug" dans Tera::default(), critical_error_html est appelé
    let resp = request::get(build_debug_error_app().await, "/error500").await;
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8_lossy(&body);
    assert!(
        html.contains("CRITICAL") || html.contains("Tera") || html.contains("Error"),
        "Le body debug devrait contenir une info d'erreur de rendu"
    );
}

// ═══════════════════════════════════════════════════════════════
// 400 — seulement ceux construits par Runique (`ErrorType::BadRequest`)
// ═══════════════════════════════════════════════════════════════

/// The framework's embedded templates, as `load_internal_templates` registers
/// them: filters first, then `SIMPLE_TEMPLATES` + `ERROR_CORPS` in one batch
/// (`debug.html` includes the `ERROR_CORPS` partials).
fn internal_tera() -> tera::Tera {
    use runique::templates::constants::{ERROR_CORPS, SIMPLE_TEMPLATES};
    let mut tera = tera::Tera::default();
    tera.autoescape_on(vec!["html", "xml"]);
    runique::templates::filters::assets::register_asset_filters(
        &mut tera,
        "/static".to_string(),
        "/media".to_string(),
        "/static".to_string(),
        "/media".to_string(),
        Arc::new(std::sync::RwLock::new(HashMap::new())),
    );
    let templates: Vec<(&str, String)> = SIMPLE_TEMPLATES
        .iter()
        .chain(ERROR_CORPS.iter())
        .map(|(name, content)| (*name, runique::templates::preprocess::preprocess(content)))
        .collect();
    tera.add_raw_templates(templates)
        .expect("internal templates");
    tera
}

/// Router with the framework's real templates (400.html, debug.html).
async fn build_templated_error_app(debug: bool) -> Router {
    let engine = build_engine_with(|e| {
        Arc::make_mut(&mut e.config).debug = debug;
        e.tera = Arc::new(internal_tera());
    })
    .await;
    Router::new()
        .route("/bad_query", get(bad_query))
        .route(
            "/reset/{token}",
            get(|| async {
                tracing::info!("reset error test handler");
                StatusCode::INTERNAL_SERVER_ERROR
            }),
        )
        .route(
            "/api_400",
            get(|| async { (StatusCode::BAD_REQUEST, "{\"error\":\"api\"}") }),
        )
        .route(
            "/api_413",
            get(|| async { (StatusCode::PAYLOAD_TOO_LARGE, "{\"error\":\"big\"}") }),
        )
        .layer(middleware::from_fn(error_handler_middleware))
        .layer(Extension(engine))
}

async fn get_page(debug: bool, path: &str) -> (StatusCode, String) {
    let resp = request::get(build_templated_error_app(debug).await, path).await;
    let status = resp.status();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test]
async fn test_bad_request_renders_the_400_template() {
    let (status, html) = get_page(false, "/bad_query").await;
    assert_eq!(status, 400);
    assert!(
        html.contains("<h1 id=\"number-error\""),
        "the 400.html template, not the fallback: {html}"
    );
    assert!(
        !html.contains("invalid digit"),
        "the reason stays off the production page"
    );
}

#[tokio::test]
async fn test_debug_bad_request_shows_the_reason() {
    let (status, html) = get_page(true, "/bad_query").await;
    assert_eq!(status, 400, "{html}");
    assert!(html.contains("invalid digit"));
}

#[tokio::test]
async fn test_debug_error_page_redacts_password_reset_token_from_path() {
    let token = "reset-bearer-secret-123";
    let (status, html) = get_page(true, &format!("/reset/{token}")).await;

    assert_eq!(status, 500);
    assert!(
        !html.contains(token),
        "debug output must not disclose a bearer reset token from the URL path"
    );
}

/// Without a `400.html` template, the built-in page still answers 400 with the
/// translated text, and the reason stays off it. Written from cargo-mutants
/// survivors (2026-10-08): error.rs:429 fallback_400_html.
#[tokio::test]
async fn test_bad_request_without_template_uses_the_fallback_page() {
    let engine = build_engine_with(|e| Arc::make_mut(&mut e.config).debug = false).await;
    let app = Router::new()
        .route("/bad_query", get(bad_query))
        .layer(middleware::from_fn(error_handler_middleware))
        .layer(Extension(engine));
    let resp = request::get(app, "/bad_query").await;
    assert_eq!(resp.status(), 400);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8_lossy(&body);
    assert!(html.contains("<h1>400</h1>"), "{html}");
    assert!(!html.contains("invalid digit"), "{html}");
}

/// Only a 413 Runique built gets the `413.html` page: a handler's own 413
/// (an API's limit) keeps its body, in production as in debug.
#[tokio::test]
async fn test_an_api_413_body_is_left_untouched() {
    for debug in [false, true] {
        let (status, body) = get_page(debug, "/api_413").await;
        assert_eq!(status, 413);
        assert_eq!(body, r#"{"error":"big"}"#);
    }
}

#[tokio::test]
async fn test_an_api_400_body_is_left_untouched() {
    for debug in [false, true] {
        let (status, body) = get_page(debug, "/api_400").await;
        assert_eq!(status, 400);
        assert_eq!(body, r#"{"error":"api"}"#);
    }
}

// ═══════════════════════════════════════════════════════════════
// 429 / 503 et en-têtes de sécurité — survivants cargo-mutants (2026-10-07)
// ═══════════════════════════════════════════════════════════════

/// Production app, empty Tera: every page goes through its built-in fallback.
async fn build_status_app() -> Router {
    let engine = build_engine().await;
    Router::new()
        .route("/r429", get(|| async { StatusCode::TOO_MANY_REQUESTS }))
        .route("/r503", get(|| async { StatusCode::SERVICE_UNAVAILABLE }))
        .layer(middleware::from_fn(error_handler_middleware))
        .layer(Extension(engine))
}

#[tokio::test]
async fn test_429_page_keeps_the_retry_after_it_replaced() {
    let engine = build_engine().await;
    let app = Router::new()
        .route(
            "/r429_wait",
            get(|| async {
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    [(axum::http::header::RETRY_AFTER, "12")],
                    "slow",
                )
            }),
        )
        .layer(middleware::from_fn(error_handler_middleware))
        .layer(Extension(engine));
    let resp = request::get(app, "/r429_wait").await;
    assert_eq!(resp.status(), 429);
    assert_eq!(
        resp.headers().get("retry-after").map(|v| v.as_bytes()),
        Some(&b"12"[..])
    );
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8_lossy(&body);
    assert!(html.contains("429"), "{html}");
    assert!(!html.contains("slow"), "{html}");
}

#[tokio::test]
async fn test_429_and_503_render_their_own_page() {
    for (path, code) in [("/r429", 429u16), ("/r503", 503u16)] {
        let resp = request::get(build_status_app().await, path).await;
        assert_eq!(resp.status(), code);
        let body = resp.into_body().collect().await.unwrap().to_bytes();
        assert!(
            String::from_utf8_lossy(&body).contains(&code.to_string()),
            "{path}"
        );
    }
}

#[tokio::test]
async fn test_error_pages_carry_security_headers() {
    for path in ["/introuvable", "/error500"] {
        let resp = request::get(build_error_app().await, path).await;
        let h = resp.headers();
        assert_eq!(
            h.get("x-content-type-options").map(|v| v.to_str().unwrap()),
            Some("nosniff"),
            "{path}"
        );
        assert_eq!(
            h.get("x-frame-options").map(|v| v.to_str().unwrap()),
            Some("DENY"),
            "{path}"
        );
        assert!(h.get("content-security-policy").is_some(), "{path}");
    }
}

// ═══════════════════════════════════════════════════════════════
// Source du template en erreur : debug seulement
// ═══════════════════════════════════════════════════════════════

/// Ne figure que sur la première ligne du template : le rapport de Tera ne
/// cite que la ligne en faute, le marqueur n'arrive donc sur la page que par
/// le bloc « source ».
const SOURCE_MARKER: &str = "SOURCE_MARKER_7f3a";

fn page_source() -> String {
    format!("{SOURCE_MARKER}\n{{{{ missing.field }}}}")
}

/// `page.html` (`page_source`) rendered: the Tera that holds it, and the error.
fn render_failing_page() -> (tera::Tera, tera::Error) {
    let mut tera = tera::Tera::default();
    tera.add_raw_template("page.html", &page_source()).unwrap();
    let err = tera.render("page.html", &tera::Context::new()).unwrap_err();
    (tera, err)
}

/// GET `/page` on `routes` behind the error middleware, with the framework's
/// templates and `templates_dir` as the project's template folders.
async fn get_error_page(
    debug: bool,
    templates_dir: Vec<String>,
    routes: Router,
) -> (StatusCode, String) {
    let engine = build_engine_with(|e| {
        let config = Arc::make_mut(&mut e.config);
        config.debug = debug;
        config.static_files.templates_dir = templates_dir;
        e.tera = Arc::new(internal_tera());
    })
    .await;
    let app = routes
        .layer(middleware::from_fn(error_handler_middleware))
        .layer(Extension(engine));
    let resp = request::get(app, "/page").await;
    let status = resp.status();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

/// A handler's render failing through `AppError::map_tera` (what `render` does).
async fn get_template_error_page(debug: bool) -> (StatusCode, String) {
    let dir = crate::helpers::temp::TempDir::new("rq_debug_source");
    std::fs::write(dir.join("page.html"), page_source()).unwrap();
    let dirs = vec![dir.path().to_string_lossy().into_owned()];
    let routes = Router::new().route(
        "/page",
        get({
            let dirs = dirs.clone();
            move || async move {
                let (tera, err) = render_failing_page();
                AppError::map_tera(err, "page.html", &tera, &dirs)
            }
        }),
    );
    get_error_page(debug, dirs, routes).await
}

/// A handler returning a `RuniqueError::Template`: the middleware builds the
/// context itself, reading the source from the configured template folders.
async fn get_runique_template_error_page(debug: bool) -> (StatusCode, String) {
    let dir = crate::helpers::temp::TempDir::new("rq_debug_runique_source");
    std::fs::write(dir.join("page.html"), page_source()).unwrap();
    let routes = Router::new().route(
        "/page",
        get(|| async { RuniqueError::template(&render_failing_page().1) }),
    );
    get_error_page(
        debug,
        vec![dir.path().to_string_lossy().into_owned()],
        routes,
    )
    .await
}

#[tokio::test]
async fn test_debug_page_shows_the_failing_template_source() {
    let (status, html) = get_template_error_page(true).await;
    assert_eq!(status, 500);
    assert!(html.contains(SOURCE_MARKER), "{html}");
}

#[tokio::test]
async fn test_production_page_hides_the_failing_template_source() {
    let (status, html) = get_template_error_page(false).await;
    assert_eq!(status, 500);
    assert!(!html.contains(SOURCE_MARKER), "{html}");
    assert!(!html.contains("missing.field"), "{html}");
}

#[tokio::test]
async fn test_debug_runique_error_shows_the_failing_template_source() {
    let (status, html) = get_runique_template_error_page(true).await;
    assert_eq!(status, 500);
    assert!(html.contains(SOURCE_MARKER), "{html}");
}

#[tokio::test]
async fn test_production_runique_error_hides_the_failing_template_source() {
    let (status, html) = get_runique_template_error_page(false).await;
    assert_eq!(status, 500);
    assert!(!html.contains(SOURCE_MARKER), "{html}");
    assert!(!html.contains("page.html"), "{html}");
}

/// A template name outside the template folder, set by the handler: the
/// debug page names it but never reads the file.
#[tokio::test]
async fn test_debug_runique_error_never_reads_outside_the_template_folder() {
    const SECRET_MARKER: &str = "SECRET_MARKER_91c2";
    let root = crate::helpers::temp::TempDir::new("rq_debug_outside");
    std::fs::create_dir_all(root.join("tpl")).unwrap();
    std::fs::write(root.join("secret.html"), SECRET_MARKER).unwrap();
    let routes = Router::new().route(
        "/page",
        get(|| async {
            RuniqueError::Template {
                message: "boom".to_string(),
                line: None,
                template: Some("../secret.html".to_string()),
            }
        }),
    );
    let (status, html) = get_error_page(
        true,
        vec![root.join("tpl").to_string_lossy().into_owned()],
        routes,
    )
    .await;
    assert_eq!(status, 500);
    assert!(html.contains("../secret.html"), "{html}");
    assert!(!html.contains(SECRET_MARKER), "{html}");
}

// ═══════════════════════════════════════════════════════════════
// Une API garde ses propres erreurs
// ═══════════════════════════════════════════════════════════════

async fn json_error(code: u16, content_type: &'static str, debug: bool) -> (StatusCode, String) {
    let engine = build_engine_with(|e| Arc::make_mut(&mut e.config).debug = debug).await;
    let status = StatusCode::from_u16(code).unwrap();
    let app = Router::new()
        .route(
            "/api",
            get(move || async move {
                (
                    status,
                    [(axum::http::header::CONTENT_TYPE, content_type)],
                    r#"{"error":"not here"}"#,
                )
            }),
        )
        .layer(middleware::from_fn(error_handler_middleware))
        .layer(Extension(engine));
    let resp = request::get(app, "/api").await;
    let status = resp.status();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test]
async fn a_json_error_is_sent_as_the_handler_wrote_it() {
    for debug in [false, true] {
        for code in [404, 429, 500, 503] {
            for content_type in [
                "application/json",
                "Application/JSON; charset=utf-8",
                "application/problem+json",
            ] {
                let (status, body) = json_error(code, content_type, debug).await;
                assert_eq!(status.as_u16(), code, "{content_type}");
                assert_eq!(body, r#"{"error":"not here"}"#, "{code} {content_type}");
            }
        }
    }
}

#[tokio::test]
async fn an_error_in_another_format_still_gets_the_page() {
    for content_type in ["text/plain", "application/jsonp", "text/html"] {
        let (status, body) = json_error(404, content_type, false).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(!body.contains("not here"), "{content_type}: {body}");
    }
}
