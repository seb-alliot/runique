//! `with_subprocess` end to end: a whole app built by the builder, a real
//! Node process behind its prefix. Skipped (with a message) without `node`.
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    response::Response,
};
use runique::{
    app::{RuniqueApp, staging::SubProcessStaging},
    config::RuniqueConfig,
    errors::BuildError,
};
use sea_orm::Database;
use serial_test::serial;
use tower::ServiceExt;

/// Echoes what it got; `/api/crash` makes it exit (to be started again).
const SERVER: &str = r#"
import { createServer } from 'node:http';
import { timingSafeEqual } from 'node:crypto';

const secret = Buffer.from(process.env.RUNIQUE_SUBPROCESS_SECRET ?? '');
const fromRunique = (req) => {
  const sent = Buffer.from(String(req.headers['x-runique-subprocess-secret'] ?? ''));
  return secret.length > 0 && sent.length === secret.length && timingSafeEqual(sent, secret);
};

createServer((req, res) => {
  if (req.url === '/api/crash') process.exit(1);
  if (req.url === '/api/page') {
    res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
    res.end('<!doctype html><title>page</title>');
    return;
  }
  res.writeHead(200, { 'Content-Type': 'application/json' });
  res.end(JSON.stringify({ fromRunique: fromRunique(req), url: req.url, pid: process.pid, headers: req.headers }));
}).listen(Number(process.env.RUNIQUE_SUBPROCESS_PORT), '127.0.0.1');

process.stdin.on('close', () => process.exit(0));
process.stdin.resume();
"#;

fn node_installed() -> bool {
    std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
}

/// A script in its own temporary folder.
fn script(name: &str, body: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("runique-ts-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("main.mjs");
    std::fs::write(&path, body).unwrap();
    path
}

async fn build(
    prefix: &str,
    ts: impl FnOnce(SubProcessStaging) -> SubProcessStaging,
) -> Result<RuniqueApp, BuildError> {
    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    config.server.security.secret_key =
        "a-long-enough-test-secret-key-for-production-0123456789".into();
    RuniqueApp::builder(config)
        .with_database(Database::connect("sqlite::memory:").await.unwrap())
        .with_subprocess(prefix, ts)
        .build()
        .await
}

async fn get(app: &Router, uri: &str) -> Response {
    app.clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn json(res: Response) -> serde_json::Value {
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
#[serial]
async fn the_prefix_is_served_by_node_behind_every_middleware() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    let entry = script("serve", SERVER);
    let app = build("/api", |ts| ts.entry(&entry))
        .await
        .expect("app builds")
        .router;

    // The prefix alone and a path under it, with the query.
    for (uri, seen) in [("/api", "/api"), ("/api/users/7?x=1", "/api/users/7?x=1")] {
        let res = get(&app, uri).await;
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        // Set by Runique's middlewares, not by Node.
        assert!(
            res.headers().contains_key("x-content-type-options"),
            "{uri}"
        );
        // An API answer opens no session for a visitor who has none.
        assert!(!res.headers().contains_key("x-csrf-token"), "{uri}");
        assert!(!res.headers().contains_key("set-cookie"), "{uri}");
        let body = json(res).await;
        assert_eq!(body["url"], seen);
        assert_eq!(body["fromRunique"], true);
    }

    // A page of Node's opens the session, and with it comes the token.
    let page = get(&app, "/api/page").await;
    assert_eq!(page.status(), StatusCode::OK);
    assert!(page.headers().contains_key("set-cookie"));
    assert!(page.headers().contains_key("x-csrf-token"));

    // A form posted without token: `forward` refuses it.
    let form = Request::post("/api/items")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("a=1"))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(form).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
#[serial]
async fn node_gets_the_declared_header_and_no_other() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    let entry = script("headers", SERVER);
    let app = build("/api", |ts| ts.entry(&entry).accept_header("X-Api-Version"))
        .await
        .expect("app builds")
        .router;
    let req = Request::get("/api")
        .header("x-api-version", "2")
        .header("x-user-id", "1")
        .body(Body::empty())
        .unwrap();
    let seen = json(app.oneshot(req).await.unwrap()).await;
    assert_eq!(seen["headers"]["x-api-version"], "2");
    assert!(seen["headers"].get("x-user-id").is_none());
}

#[tokio::test]
#[serial]
async fn node_that_crashes_is_started_again() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    let entry = script("restart", SERVER);
    let app = build("/api", |ts| ts.entry(&entry))
        .await
        .expect("app builds")
        .router;
    let first = json(get(&app, "/api/ping").await).await["pid"].clone();

    // Node exits on this one: no answer to forward.
    let _ = get(&app, "/api/crash").await;

    // Back after the first wait (1 s), with another process.
    let deadline = Instant::now() + Duration::from_secs(15);
    let again = loop {
        let res = get(&app, "/api/ping").await;
        if res.status() == StatusCode::OK {
            break json(res).await["pid"].clone();
        }
        assert!(Instant::now() < deadline, "node never came back");
        tokio::time::sleep(Duration::from_millis(200)).await;
    };
    assert_ne!(first, again, "a new process answers");
}

#[tokio::test]
#[serial]
async fn the_build_fails_when_node_cannot_listen() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    // Exits at once, every time: given up after its restart, well before
    // the 30 s allowed to listen.
    let entry = script("dies", "process.exit(1);");
    let start = Instant::now();
    let built = build("/api", |ts| {
        ts.entry(&entry)
            .max_restarts(1)
            .ready_timeout(Duration::from_secs(30))
    })
    .await;
    assert!(built.is_err());
    assert!(
        start.elapsed() < Duration::from_secs(15),
        "{:?}",
        start.elapsed()
    );
}

#[tokio::test]
#[serial]
async fn the_build_fails_on_a_missing_program_or_a_taken_prefix() {
    let missing = build("/api", |ts| ts.program("runique-no-such-program-0f3a")).await;
    assert!(missing.is_err());

    let on_statics = build("/static", |ts| ts.program("runique-no-such-program-0f3a")).await;
    assert!(on_statics.is_err());

    let forged = build("/api", |ts| ts.accept_header("X-Forwarded-For")).await;
    assert!(forged.is_err());

    let root = build("/", |ts| ts).await;
    assert!(root.is_err());
}
