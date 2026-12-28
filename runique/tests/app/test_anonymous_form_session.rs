//! A visitor without a cookie and a page with a form, end to end: real HTTP
//! requests, in `oneshot`, against an application built by
//! `RuniqueAppBuilder` with its whole middleware stack and its real template
//! loader.
//!
//! The session is opened by the page that carries the token, and only by it:
//! a Runique form rendered by `request.render`, `{% csrf %}`, the
//! `csrf_field` filter and the `csrf_token` function are each followed from
//! the first GET to the submission. A page without a form opens nothing.

use axum::{
    Router,
    body::Body,
    http::{HeaderValue, Request as HttpRequest, StatusCode, header},
    response::{IntoResponse, Response},
};
use runique::{app::RuniqueApp, config::RuniqueConfig, prelude::*, security::csrf::CsrfToken};
use serde::Serialize;
use serial_test::serial;
use tower::ServiceExt;

use crate::helpers::db;

// ── The pages of the test site ─────────────────────────────────────────────

const PLAIN_PAGE: &str = "<html><body><p>nothing to send</p></body></html>";
const FORM_PAGE: &str = r#"<html><body><form method="post">{% form.note %}</form></body></html>"#;
const TAG_PAGE: &str =
    r#"<html><body><form method="post">{% csrf %}<input name="title"></form></body></html>"#;
const FILTER_PAGE: &str = r#"<html><body><form method="post">{{ csrf_token | csrf_field }}<input name="title"></form></body></html>"#;
const FUNCTION_PAGE: &str = r#"<html><body><form method="post">{{ csrf_token(csrf_token=csrf_token) }}<input name="title"></form></body></html>"#;

#[derive(Serialize, Debug, Clone)]
#[serde(transparent)]
struct NoteForm {
    form: Forms,
}

impl FormAccess for NoteForm {
    fn register_fields(form: &mut Forms) {
        form.field(&TextField::text("title").label("Title").required());
    }
    impl_form_access!();
}

impl RuniqueForm for NoteForm {}

async fn plain_page(mut request: Request) -> AppResult<Response> {
    request.render("plain_page.html")
}

/// A Runique form: displayed on GET, validated on POST, displayed again with
/// its errors when refused.
async fn note_page(mut request: Request) -> AppResult<Response> {
    let form: NoteForm = request.form("note");
    match ValidationForm::try_form(form, &request).await {
        Ok(_) => Ok("saved".into_response()),
        Err(form) => {
            context_update!(request => { "note" => &form });
            request.render("form_page.html")
        }
    }
}

/// A form written by hand in the template: the view reads no Runique form, so
/// it checks the token itself and refuses without displaying anything.
fn written_page(request: &mut Request, template: &str) -> AppResult<Response> {
    if request.method.is_safe() {
        return request.render(template);
    }
    if !request.prisme.csrf_valid {
        return Ok(StatusCode::FORBIDDEN.into_response());
    }
    Ok("saved".into_response())
}

async fn tag_page(mut request: Request) -> AppResult<Response> {
    written_page(&mut request, "tag_page.html")
}

async fn filter_page(mut request: Request) -> AppResult<Response> {
    written_page(&mut request, "filter_page.html")
}

async fn function_page(mut request: Request) -> AppResult<Response> {
    written_page(&mut request, "function_page.html")
}

fn site_routes() -> Routes {
    urlpatterns! {
        "/plain" => view! { plain_page }, name = "afs_plain",
        "/note" => view! { note_page }, name = "afs_note",
        "/tag" => view! { tag_page }, name = "afs_tag",
        "/filter" => view! { filter_page }, name = "afs_filter",
        "/function" => view! { function_page }, name = "afs_function",
    }
}

/// The test site, with or without the anti-bot field in its forms.
async fn site(anti_bot: bool) -> Router {
    let dir = std::env::temp_dir().join(format!("rq_afs_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, page) in [
        ("plain_page.html", PLAIN_PAGE),
        ("form_page.html", FORM_PAGE),
        ("tag_page.html", TAG_PAGE),
        ("filter_page.html", FILTER_PAGE),
        ("function_page.html", FUNCTION_PAGE),
    ] {
        std::fs::write(dir.join(name), page).unwrap();
    }
    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    config.debug = false;
    config.server.security.secret_key =
        "a-long-enough-test-secret-key-for-production-0123456789".into();
    config.static_files.templates_dir = vec![dir.to_string_lossy().into_owned()];
    RuniqueApp::builder(config)
        .with_public_url("https://site.test")
        .with_database(db::fresh_db().await)
        .routes(site_routes())
        .static_files(|s| s.enabled(false))
        .middleware(move |m| {
            let m = m
                .with_session_store(tower_sessions::MemoryStore::default())
                .with_allowed_hosts(|h| h.enabled(false));
            if anti_bot { m.with_anti_bot() } else { m }
        })
        .build()
        .await
        .expect("app")
        .router
}

// ── A browser keeping its session cookie across oneshot requests ───────────

struct Browser {
    app: Router,
    cookie: Option<String>,
}

impl Browser {
    fn new(app: &Router) -> Self {
        Self {
            app: app.clone(),
            cookie: None,
        }
    }

    /// Sends the request with the cookie held, and holds the one the answer sets.
    async fn send(&mut self, mut request: HttpRequest<Body>) -> Response {
        if let Some(cookie) = &self.cookie {
            request
                .headers_mut()
                .insert(header::COOKIE, HeaderValue::from_str(cookie).unwrap());
        }
        let resp = self.app.clone().oneshot(request).await.unwrap();
        if let Some(cookie) = session_cookie(&resp) {
            self.cookie = Some(cookie);
        }
        resp
    }

    async fn get(&mut self, uri: &str) -> Response {
        self.send(HttpRequest::get(uri).body(Body::empty()).unwrap())
            .await
    }

    async fn post(&mut self, uri: &str, fields: &[(&str, &str)]) -> Response {
        let body = serde_urlencoded::to_string(fields).unwrap();
        self.send(
            HttpRequest::post(uri)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
    }
}

/// The `id=value` session cookie the answer sets, if it opens or renews one.
fn session_cookie(resp: &Response) -> Option<String> {
    resp.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|set| set.to_str().ok())
        .filter(|set| set.starts_with("id=") && !set.contains("Max-Age=0"))
        .filter_map(|set| set.split(';').next())
        .map(str::to_string)
        .next()
}

fn response_token(resp: &Response) -> Option<String> {
    resp.headers()
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

async fn body(resp: Response) -> String {
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The value of the hidden `csrf_token` field of a page.
fn page_token(html: &str) -> String {
    let field = html
        .find(r#"name="csrf_token""#)
        .unwrap_or_else(|| panic!("no CSRF field in the page:\n{html}"));
    let after = &html[field..];
    let start = after.find(r#"value=""#).expect("a value on the CSRF field") + r#"value=""#.len();
    let end = after[start..].find('"').expect("a closed value");
    after[start..start + end].to_string()
}

/// The session's own token, under the mask of one hand-out.
fn raw(masked: &str) -> String {
    CsrfToken::unmasked(masked)
        .unwrap_or_else(|_| panic!("`{masked}` is not a masked token"))
        .as_str()
        .to_string()
}

/// A masked token no session of `app` holds: the one of another visitor.
async fn token_of_another_visitor(app: &Router) -> String {
    let mut other = Browser::new(app);
    page_token(&body(other.get("/tag").await).await)
}

// ══════════════════════════════════════════════════════════════════════════
// A page without a form
// ══════════════════════════════════════════════════════════════════════════

#[tokio::test]
#[serial]
async fn a_page_without_a_form_opens_no_session() {
    for anti_bot in [false, true] {
        let app = site(anti_bot).await;
        let mut browser = Browser::new(&app);

        for _ in 0..2 {
            let resp = browser.get("/plain").await;
            assert_eq!(resp.status(), StatusCode::OK);
            assert!(
                session_cookie(&resp).is_none(),
                "anti_bot={anti_bot}: a page without a form must not set the session cookie"
            );
            assert!(
                response_token(&resp).is_none(),
                "anti_bot={anti_bot}: no token without a session"
            );
            assert!(!body(resp).await.contains("csrf_token"));
        }
        assert!(browser.cookie.is_none());
    }
}

// ══════════════════════════════════════════════════════════════════════════
// A Runique form rendered by `request.render`
// ══════════════════════════════════════════════════════════════════════════

#[tokio::test]
#[serial]
async fn a_runique_form_opens_the_session_its_token_belongs_to() {
    for anti_bot in [false, true] {
        let app = site(anti_bot).await;
        let mut browser = Browser::new(&app);

        // First GET, no cookie: the session is opened and the page carries its token.
        let resp = browser.get("/note").await;
        assert_eq!(resp.status(), StatusCode::OK);
        let cookie = session_cookie(&resp).expect("the form page sets the session cookie");
        let header_token = response_token(&resp).expect("the answer carries the token");
        let html = body(resp).await;
        let token = page_token(&html);
        assert!(html.contains(r#"name="runique_form""#), "{html}");
        assert_eq!(
            raw(&token),
            raw(&header_token),
            "anti_bot={anti_bot}: the page and the header carry the same token"
        );

        // The token stays in the same session on a page without a form.
        let plain = browser.get("/plain").await;
        assert!(
            session_cookie(&plain).is_none_or(|refreshed| refreshed == cookie),
            "the same session is kept"
        );
        assert_eq!(
            raw(&response_token(&plain).expect("the session holds a token")),
            raw(&token)
        );

        // Second GET of the form: same session, same token.
        let again = browser.get("/note").await;
        assert!(
            session_cookie(&again).is_none_or(|refreshed| refreshed == cookie),
            "no new session"
        );
        assert_eq!(browser.cookie.as_deref(), Some(cookie.as_str()));
        assert_eq!(raw(&page_token(&body(again).await)), raw(&token));

        // The cookie with a wrong token: refused, the form comes back.
        let wrong = token_of_another_visitor(&app).await;
        let refused = browser
            .post(
                "/note",
                &[
                    ("csrf_token", &wrong),
                    ("runique_form", "note"),
                    ("title", "hello"),
                ],
            )
            .await;
        let refused = body(refused).await;
        assert_ne!(
            refused, "saved",
            "anti_bot={anti_bot}: a wrong token must be refused"
        );
        assert_eq!(
            raw(&page_token(&refused)),
            raw(&token),
            "the refused form comes back with the session's token"
        );

        // The cookie without any token: refused too.
        let missing = browser
            .post("/note", &[("runique_form", "note"), ("title", "hello")])
            .await;
        assert_ne!(body(missing).await, "saved");

        // The cookie and its token: accepted.
        let accepted = browser
            .post(
                "/note",
                &[
                    ("csrf_token", &token),
                    ("runique_form", "note"),
                    ("title", "hello"),
                ],
            )
            .await;
        assert_eq!(accepted.status(), StatusCode::OK);
        assert_eq!(body(accepted).await, "saved", "anti_bot={anti_bot}");
        assert_eq!(browser.cookie.as_deref(), Some(cookie.as_str()));
    }
}

/// A submission without a cookie is refused whatever token it carries. The
/// form it gets back is a page with a form: that one opens a session, and its
/// token then works.
#[tokio::test]
#[serial]
async fn a_runique_form_sent_without_a_cookie_is_refused() {
    let app = site(false).await;
    let stolen = token_of_another_visitor(&app).await;
    let mut browser = Browser::new(&app);

    let resp = browser
        .post(
            "/note",
            &[
                ("csrf_token", &stolen),
                ("runique_form", "note"),
                ("title", "hello"),
            ],
        )
        .await;
    let cookie = session_cookie(&resp);
    let html = body(resp).await;
    assert_ne!(html, "saved", "no session: no token can be the right one");

    // The form displayed again carries a token, so its session exists.
    let token = page_token(&html);
    assert!(
        cookie.is_some(),
        "the form displayed again opens its session"
    );
    assert_ne!(raw(&token), raw(&stolen));

    let accepted = browser
        .post(
            "/note",
            &[
                ("csrf_token", &token),
                ("runique_form", "note"),
                ("title", "hello"),
            ],
        )
        .await;
    assert_eq!(body(accepted).await, "saved");
}

// ══════════════════════════════════════════════════════════════════════════
// A form written in the template: `{% csrf %}`, `csrf_field`, `csrf_token()`
// ══════════════════════════════════════════════════════════════════════════

#[tokio::test]
#[serial]
async fn a_form_written_in_the_template_opens_the_session_its_token_belongs_to() {
    for uri in ["/tag", "/filter", "/function"] {
        let app = site(false).await;
        let mut browser = Browser::new(&app);

        // First GET, no cookie: session, cookie, token in the page.
        let resp = browser.get(uri).await;
        assert_eq!(resp.status(), StatusCode::OK, "{uri}");
        let cookie =
            session_cookie(&resp).unwrap_or_else(|| panic!("{uri}: no session cookie set"));
        let header_token =
            response_token(&resp).unwrap_or_else(|| panic!("{uri}: no token in the answer"));
        let token = page_token(&body(resp).await);
        assert_eq!(raw(&token), raw(&header_token), "{uri}");

        // Second GET with the cookie: same session, token kept.
        let again = browser.get(uri).await;
        assert!(
            session_cookie(&again).is_none_or(|refreshed| refreshed == cookie),
            "{uri}: no new session"
        );
        assert_eq!(raw(&page_token(&body(again).await)), raw(&token), "{uri}");

        // The cookie with a wrong token, then without any: refused.
        let wrong = token_of_another_visitor(&app).await;
        let refused = browser
            .post(uri, &[("csrf_token", &wrong), ("title", "hello")])
            .await;
        assert_eq!(refused.status(), StatusCode::FORBIDDEN, "{uri}");
        let missing = browser.post(uri, &[("title", "hello")]).await;
        assert_eq!(missing.status(), StatusCode::FORBIDDEN, "{uri}");

        // The cookie and its token: accepted, the session unchanged.
        let accepted = browser
            .post(uri, &[("csrf_token", &token), ("title", "hello")])
            .await;
        assert_eq!(accepted.status(), StatusCode::OK, "{uri}");
        assert_eq!(body(accepted).await, "saved", "{uri}");
        assert_eq!(browser.cookie.as_deref(), Some(cookie.as_str()), "{uri}");
    }
}

#[tokio::test]
#[serial]
async fn a_form_sent_without_a_cookie_is_refused_and_opens_no_session() {
    let app = site(false).await;
    let stolen = token_of_another_visitor(&app).await;

    for uri in ["/tag", "/filter", "/function"] {
        let mut browser = Browser::new(&app);

        // The token of another visitor, then none at all.
        for fields in [
            vec![("csrf_token", stolen.as_str()), ("title", "hello")],
            vec![("title", "hello")],
        ] {
            let resp = browser.post(uri, &fields).await;
            assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{uri}");
            assert!(
                session_cookie(&resp).is_none(),
                "{uri}: a refused submission must not open a session"
            );
            assert!(response_token(&resp).is_none(), "{uri}");
        }
        assert!(browser.cookie.is_none(), "{uri}");

        // Still a visitor without a session on a page without a form.
        let plain = browser.get("/plain").await;
        assert!(session_cookie(&plain).is_none(), "{uri}");
    }
}
