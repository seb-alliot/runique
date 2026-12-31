//! The captcha's routes and field, through a whole application.
use axum::{
    Router,
    body::Body,
    http::{Request as HttpRequest, StatusCode, header},
    response::{IntoResponse, Response},
};
use runique::{
    app::RuniqueApp, config::RuniqueConfig, forms::constants::FORM_NAME_KEY, prelude::*,
};
use serde::Serialize;
use serial_test::serial;
use tower::ServiceExt;

use crate::helpers::db;

#[derive(Serialize, Debug, Clone)]
#[serde(transparent)]
struct ContactForm {
    form: Forms,
}

impl FormAccess for ContactForm {
    fn register_fields(form: &mut Forms) {
        form.field(&TextField::email("email").required());
        form.field(&CaptchaField::slide("captcha"));
    }
    impl_form_access!();
}

impl RuniqueForm for ContactForm {}

async fn contact(mut request: Request) -> AppResult<Response> {
    let form: ContactForm = request.form("contact");
    let form = match ValidationForm::try_form(form, &request).await {
        Ok(_) => return Ok("sent".into_response()),
        Err(form) => form,
    };
    context_update!(request => { "contact" => &form });
    request.render("contact.html")
}

async fn site() -> Router {
    let dir = std::env::temp_dir().join(format!("rq_captcha_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("contact.html"),
        r#"<form method="post">{% form.contact %}</form>"#,
    )
    .unwrap();
    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    config.debug = false;
    config.server.security.secret_key =
        "a-long-enough-test-secret-key-for-production-0123456789".into();
    config.static_files.templates_dir = vec![dir.to_string_lossy().into_owned()];
    RuniqueApp::builder(config)
        .with_public_url("https://site.test")
        .with_database(db::fresh_db().await)
        .routes(urlpatterns! { "/contact" => view! { contact }, name = "captcha_contact" })
        .static_files(|s| s.enabled(false))
        .middleware(|m| {
            m.with_session_store(tower_sessions::MemoryStore::default())
                .with_allowed_hosts(|h| h.enabled(false))
                .with_captcha()
        })
        .build()
        .await
        .expect("app")
        .router
}

async fn text(response: Response) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// A visitor who opened the form: the page, its cookie and its token.
struct Visitor {
    app: Router,
    cookie: String,
    token: String,
    page: String,
}

impl Visitor {
    async fn open() -> Self {
        let app = site().await;
        let request = HttpRequest::get("/contact").body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let header = |name: &str| response.headers()[name].to_str().unwrap().to_string();
        let cookie = header("set-cookie").split(';').next().unwrap().to_string();
        let token = header("x-csrf-token");
        let page = text(response).await;
        Self {
            app,
            cookie,
            token,
            page,
        }
    }

    async fn json(&self, uri: &str, body: serde_json::Value) -> Response {
        let request = HttpRequest::post(uri)
            .header(header::COOKIE, &self.cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-csrf-token", &self.token)
            .body(Body::from(body.to_string()))
            .unwrap();
        self.app.clone().oneshot(request).await.unwrap()
    }

    async fn new_puzzle(&self) -> serde_json::Value {
        let response = self
            .json("/runique/captcha", serde_json::json!({ "kind": "slide" }))
            .await;
        assert_eq!(response.status(), StatusCode::OK);
        serde_json::from_str(&text(response).await).unwrap()
    }

    /// Opens puzzles until one position happens to be right: the solution is
    /// never sent, so a test can only guess like anyone else.
    async fn solved(&self) -> Option<String> {
        for _ in 0..30 {
            let puzzle = self.new_puzzle().await;
            let id = puzzle["id"].as_str().unwrap().to_string();
            let answer = serde_json::json!({ "id": id, "x": 160, "y": 0 });
            let verdict = self.json("/runique/captcha/answer", answer).await;
            let verdict: serde_json::Value = serde_json::from_str(&text(verdict).await).unwrap();
            if verdict["solved"] == true {
                return Some(id);
            }
        }
        None
    }

    async fn send(&self, email: &str, captcha: &str) -> String {
        let body = serde_urlencoded::to_string([
            (FORM_NAME_KEY, "contact"),
            ("csrf_token", self.token.as_str()),
            ("email", email),
            ("captcha", captcha),
        ])
        .unwrap();
        let request = HttpRequest::post("/contact")
            .header(header::COOKIE, &self.cookie)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(body))
            .unwrap();
        text(self.app.clone().oneshot(request).await.unwrap()).await
    }
}

#[tokio::test]
#[serial]
async fn the_page_shows_the_captcha_and_the_puzzle_hides_its_solution() {
    let visitor = Visitor::open().await;
    assert!(
        visitor.page.contains(r#"data-captcha="slide""#),
        "{}",
        visitor.page
    );
    let puzzle = visitor.new_puzzle().await;
    let mut keys: Vec<&String> = puzzle.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "height",
            "id",
            "image",
            "piece",
            "piece_size",
            "start",
            "width"
        ]
    );
    assert_eq!(puzzle["start"]["x"], 0.0);
}

#[tokio::test]
#[serial]
async fn a_form_without_a_solved_puzzle_is_refused() {
    let visitor = Visitor::open().await;
    let unsolved = visitor.new_puzzle().await["id"]
        .as_str()
        .unwrap()
        .to_string();
    for captcha in ["", "made-up", unsolved.as_str()] {
        let answer = visitor.send("a@example.com", captcha).await;
        assert_ne!(answer, "sent", "{captcha}");
        assert!(answer.contains("field-error-message"), "{answer}");
    }
}

/// Another field refused leaves the puzzle solved; the form accepted uses it up.
#[tokio::test]
#[serial]
async fn a_solved_puzzle_lets_one_form_through() {
    let mut solved = None;
    // Each visitor is a new application, with a rate limit of its own.
    for _ in 0..20 {
        let visitor = Visitor::open().await;
        if let Some(id) = visitor.solved().await {
            solved = Some((visitor, id));
            break;
        }
    }
    let (visitor, id) = solved.expect("600 guesses of about 1 in 15");
    let refused = visitor.send("not an address", &id).await;
    assert!(refused.contains("is-solved"), "{refused}");
    assert_eq!(visitor.send("a@example.com", &id).await, "sent");
    assert_ne!(visitor.send("a@example.com", &id).await, "sent");
}

#[tokio::test]
#[serial]
async fn the_sound_comes_without_its_code_and_a_wrong_one_is_refused() {
    let visitor = Visitor::open().await;
    let sound = visitor
        .json(
            "/runique/captcha/sound",
            serde_json::json!({ "kind": "slide" }),
        )
        .await;
    assert_eq!(sound.status(), StatusCode::OK);
    let sound: serde_json::Value = serde_json::from_str(&text(sound).await).unwrap();
    let mut keys: Vec<&String> = sound.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["id", "sound"]);
    // No series has nine beeps.
    let answer = serde_json::json!({ "id": sound["id"], "code": "9999" });
    let verdict = visitor.json("/runique/captcha/answer", answer).await;
    assert_eq!(text(verdict).await, r#"{"solved":false}"#);
}
