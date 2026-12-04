//! "Forgot password" by account state — a link for a pending account (its lost
//! activation email) and for an active one, nothing for a blocked one, and the
//! same answer on the page whatever the address.

use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use axum::{Router, routing::get};
use runique::{
    app::RuniqueApp,
    auth::{ExtraContextFn, PasswordResetConfig},
    config::RuniqueConfig,
    db::ADb,
    sea_orm::{ConnectionTrait, DatabaseConnection},
    security::reset_token,
};
use serial_test::serial;

use crate::helpers::{
    db,
    framework_tables::{RESET_TOKENS_DDL, USERS_DDL},
    pk::{pk, pk_sql_literal},
};

async fn spawn() -> (String, DatabaseConnection) {
    // Several requests in a row from one address: above the default rate limit.
    spawn_with(|mut pr| {
        pr.max_requests = 100;
        pr
    })
    .await
}

async fn spawn_with(
    reset: impl FnOnce(PasswordResetConfig) -> PasswordResetConfig,
) -> (String, DatabaseConnection) {
    let dbc = db::fresh_db().await;
    db::exec(&dbc, USERS_DDL).await;
    db::exec(&dbc, RESET_TOKENS_DDL).await;
    for (n, name, active, activated) in [
        (1, "pending", 0, "NULL"),
        (2, "active", 1, "'2026-01-01 00:00:00'"),
        (3, "blocked", 0, "'2026-01-01 00:00:00'"),
    ] {
        db::exec(
            &dbc,
            &format!(
                "INSERT INTO eihwaz_users (id, username, email, password, is_active, is_superuser, activated_at) \
                 VALUES ({}, '{name}', '{name}@example.com', 'h', {active}, 0, {activated})",
                pk_sql_literal(n)
            ),
        )
        .await;
    }

    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    let app = RuniqueApp::builder(config)
        .with_database(dbc.clone())
        .routes(Router::new().route("/", get(|| async { "ok" })))
        .with_password_reset(reset)
        .static_files(|s| s.enabled(false))
        .build()
        .await
        .expect("app");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app.router).await.unwrap() });
    (format!("http://{addr}"), dbc)
}

async fn tokens(db: &DatabaseConnection) -> i64 {
    db.query_one_raw(runique::sea_orm::Statement::from_string(
        db.get_database_backend(),
        "SELECT COUNT(*) AS n FROM eihwaz_reset_tokens".to_string(),
    ))
    .await
    .unwrap()
    .unwrap()
    .try_get("", "n")
    .unwrap()
}

/// Asks for a link for `email`; returns the response status and target.
async fn forgot(base: &str, email: &str) -> (u16, String) {
    let client = reqwest::Client::builder()
        .cookie_store(true)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let url = format!("{base}/forgot-password");
    let page = client.get(&url).send().await.unwrap();
    let token = page.headers()["x-csrf-token"].to_str().unwrap().to_string();
    let resp = client
        .post(&url)
        .form(&[
            ("email", email),
            ("csrf_token", token.as_str()),
            ("runique_form", "forgot_password"),
        ])
        .send()
        .await
        .unwrap();
    let location = resp
        .headers()
        .get("location")
        .map_or(String::new(), |l| l.to_str().unwrap().to_string());
    (resp.status().as_u16(), location)
}

/// The links go out in the background: waits until `n` tokens exist.
async fn tokens_reach(db: &DatabaseConnection, n: i64) -> i64 {
    for _ in 0..50 {
        let count = tokens(db).await;
        if count >= n {
            return count;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    tokens(db).await
}

#[tokio::test]
#[serial]
async fn only_pending_and_active_accounts_get_a_link_and_the_page_never_tells() {
    // No mailer, no link: a token nobody could receive is never made.
    runique::mailer::mailer_init(runique::mailer::MailerConfig {
        backend: runique::mailer::MailerBackend::Console,
        from: "test@runique.rs".to_string(),
        host: String::new(),
        port: 0,
        username: String::new(),
        password: String::new(),
        starttls: false,
    });
    let (base, db) = spawn().await;
    let mut answers = Vec::new();

    answers.push(forgot(&base, "blocked@example.com").await);
    answers.push(forgot(&base, "nobody@example.com").await);
    answers.push(forgot(&base, "pending@example.com").await);
    assert_eq!(
        tokens_reach(&db, 1).await,
        1,
        "a lost activation email can be asked again; blocked and unknown get none"
    );
    answers.push(forgot(&base, "active@example.com").await);
    assert_eq!(tokens_reach(&db, 2).await, 2);
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert_eq!(
        tokens(&db).await,
        2,
        "nothing more, ever, for blocked and unknown"
    );

    assert!(
        answers.windows(2).all(|w| w[0] == w[1]),
        "same answer for every address: {answers:?}"
    );
}

/// The page is styled by a file, never inline: the default CSP refuses inline
/// styles, which would leave it bare. The reset page shows its messages once.
#[tokio::test]
#[serial]
async fn the_reset_pages_are_styled_without_inline_css() {
    let (base, _db) = spawn().await;
    let page = reqwest::get(format!("{base}/forgot-password"))
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(page.contains("css/auth.css"), "{page}");
    assert!(
        !page.contains("<style") && !page.contains("style=\""),
        "{page}"
    );
    let reset = include_str!("../../templates/auth/reset_password.html");
    assert!(!reset.contains("<style") && !reset.contains("style=\""));
    assert_eq!(reset.matches("{% messages %}").count(), 1);
}

/// A link for the active account, as its email carries it.
async fn link_token(db: &DatabaseConnection) -> String {
    reset_token::generate(
        &ADb::from_connection(db.clone()),
        pk(2),
        Duration::from_secs(600),
    )
    .await
    .unwrap()
}

/// The forgot page and the reset page count against one limit, the project's:
/// past it the address is refused on both, and told to wait for its window.
#[tokio::test]
#[serial]
async fn the_reset_pages_refuse_an_address_past_the_limit_the_project_set() {
    let (base, _db) = spawn_with(|mut pr| {
        pr.max_requests = 3;
        pr.retry_after = 120;
        pr
    })
    .await;
    let client = reqwest::Client::new();
    let forgot = format!("{base}/forgot-password");
    for n in 1..=3 {
        let page = client.get(&forgot).send().await.unwrap();
        assert_eq!(page.status().as_u16(), 200, "request {n}");
    }
    for url in [forgot, format!("{base}/reset-password/any")] {
        let refused = client.get(&url).send().await.unwrap();
        assert_eq!(refused.status().as_u16(), 429, "{url}");
        let wait: u64 = refused.headers()["retry-after"]
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert!(
            (61..=120).contains(&wait),
            "the project's window, not the default minute: {wait}"
        );
    }
}

/// The project's hook runs before each of the two pages is rendered.
#[tokio::test]
#[serial]
async fn the_extra_context_hook_runs_for_the_forgot_page_and_for_the_reset_page() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let hook: ExtraContextFn = Arc::new(move |_req| {
        let counted = counted.clone();
        Box::pin(async move {
            counted.fetch_add(1, Ordering::SeqCst);
        })
    });
    let (base, db) = spawn_with(|pr| pr.extra_context(hook)).await;

    let forgot = reqwest::get(format!("{base}/forgot-password"))
        .await
        .unwrap();
    assert_eq!(forgot.status().as_u16(), 200);
    assert_eq!(calls.load(Ordering::SeqCst), 1, "the forgot page");

    let token = link_token(&db).await;
    let reset = reqwest::get(format!("{base}/reset-password/{token}"))
        .await
        .unwrap();
    assert_eq!(reset.status().as_u16(), 200);
    assert_eq!(calls.load(Ordering::SeqCst), 2, "the reset page");
}

/// The page a link opens carries the link's token in its form.
#[tokio::test]
#[serial]
async fn the_reset_page_a_link_opens_carries_its_token_in_the_form() {
    let (base, db) = spawn().await;
    let token = link_token(&db).await;
    let page = reqwest::get(format!("{base}/reset-password/{token}"))
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        page.contains(&format!("name=\"token\" value=\"{token}\"")),
        "{page}"
    );
}
