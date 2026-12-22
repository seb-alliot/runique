//! `runique::subprocess` end to end: the CSRF and session middlewares in front, a
//! real Node process behind, started by `Upstream::spawn`. Skipped (with a
//! message) where `node` isn't installed.
use std::{process::Stdio, sync::Arc, time::Duration};

use axum::{
    Extension, Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    middleware,
    response::Response,
    routing::any,
};
use runique::{
    engine::RuniqueEngine,
    middleware::security::csrf::csrf_middleware,
    subprocess::{SECRET_HEADER, Upstream},
    tokio::process::Command,
};
use tower::ServiceExt;
use tower_sessions::{MemoryStore, SessionManagerLayer};

use crate::helpers::server::build_engine;

/// Answers every request with what it received; checks the secret in
/// constant time; exits when its stdin closes (Runique gone).
const SERVER: &str = r#"
import { createServer } from 'node:http';
import { timingSafeEqual } from 'node:crypto';

const secret = Buffer.from(process.env.RUNIQUE_SUBPROCESS_SECRET ?? '');
const fromRunique = (req) => {
  const sent = Buffer.from(String(req.headers['x-runique-subprocess-secret'] ?? ''));
  return sent.length === secret.length && timingSafeEqual(sent, secret);
};

createServer((req, res) => {
  let body = '';
  req.on('data', (chunk) => { body += chunk; });
  req.on('end', () => {
    if (req.url === '/api/page') {
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
      res.end('<!doctype html><title>page</title>');
      return;
    }
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({
      fromRunique: fromRunique(req),
      method: req.method,
      url: req.url,
      body,
      cookie: req.headers.cookie ?? null,
      sawSecretKey: process.env.SECRET_KEY !== undefined,
    }));
  });
}).listen(Number(process.env.RUNIQUE_SUBPROCESS_PORT), '127.0.0.1');

process.stdin.on('close', () => process.exit(0));
process.stdin.resume();
"#;

fn node_installed() -> bool {
    std::process::Command::new("node")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

fn app(engine: Arc<RuniqueEngine>, api: Upstream) -> Router {
    Router::new()
        .route(
            "/api/{*path}",
            any(move |req: Request<Body>| {
                let api = api.clone();
                async move { api.forward(req).await }
            }),
        )
        .layer(middleware::from_fn_with_state(
            engine.clone(),
            csrf_middleware,
        ))
        .layer(Extension(engine))
        .layer(SessionManagerLayer::new(MemoryStore::default()))
}

async fn json(res: Response) -> serde_json::Value {
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

/// Until Node listens (it takes a few hundred ms to start).
async fn wait_ready(app: &Router) {
    for _ in 0..100 {
        let res = app.clone().oneshot(get("/api/ready")).await.unwrap();
        if res.status() == StatusCode::OK {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("node never answered");
}

#[tokio::test]
async fn node_behind_runique_gets_only_checked_requests() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    let dir = std::env::temp_dir().join(format!("runique-subprocess-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let script = dir.join("server.mjs");
    std::fs::write(&script, SERVER).unwrap();

    let mut node = Command::new("node");
    node.arg(&script).env("SECRET_KEY", "explicit-is-kept");

    let port = free_port();
    let api = Upstream::local(port)
        .timeout(Duration::from_secs(5))
        .spawn(node)
        .expect("node starts");
    let engine = build_engine().await;
    let app = app(engine, api.clone());
    wait_ready(&app).await;

    // An API answer to a visitor without a session opens none: no cookie,
    // no token.
    let res = app.clone().oneshot(get("/api/items")).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(!res.headers().contains_key(header::SET_COOKIE));
    assert!(!res.headers().contains_key("x-csrf-token"));

    // A page of the upstream opens the session its scripts will write with.
    let page = app.clone().oneshot(get("/api/page")).await.unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let session = page
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .expect("session cookie")
        .to_string();

    // A GET: forwarded, with the proof it comes from Runique. With the
    // session, its answer carries the token.
    let api_get = Request::get("/api/items?page=2")
        .header(header::COOKIE, &session)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(api_get).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let token = res.headers()["x-csrf-token"].to_str().unwrap().to_string();
    let seen = json(res).await;
    assert_eq!(seen["fromRunique"], true);
    assert_eq!(seen["url"], "/api/items?page=2");
    assert_eq!(seen["sawSecretKey"], true, "set explicitly on the command");

    // A form without X-CSRF-Token: the CSRF middleware lets it through,
    // counting on `request.form()`; `forward` refuses it.
    let form = Request::post("/api/items")
        .header(header::COOKIE, &session)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("name=x"))
        .unwrap();
    let res = app.clone().oneshot(form).await.unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);

    // JSON with a wrong token: refused by the middleware.
    let forged = Request::post("/api/items")
        .header(header::COOKIE, &session)
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-csrf-token", "forged")
        .body(Body::from("{}"))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(forged).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );

    // JSON with the session's token: forwarded, the session cookie withheld.
    let ok = Request::post("/api/items")
        .header(header::COOKIE, format!("{session}; theme=dark"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-csrf-token", &token)
        .body(Body::from(r#"{"name":"x"}"#))
        .unwrap();
    let res = app.clone().oneshot(ok).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let seen = json(res).await;
    assert_eq!(seen["method"], "POST");
    assert_eq!(seen["body"], r#"{"name":"x"}"#);
    assert_eq!(seen["cookie"], "theme=dark");
    assert_eq!(seen["fromRunique"], true);

    // Straight to Node's port, without Runique: no valid secret.
    let direct = reqwest::Client::new()
        .get(format!("http://127.0.0.1:{port}/api/items"))
        .header(SECRET_HEADER, "guess")
        .send()
        .await
        .unwrap();
    let seen: serde_json::Value = direct.json().await.unwrap();
    assert_eq!(seen["fromRunique"], false);

    // Dropping the last `Upstream` stops Node: the port closes.
    drop(app);
    drop(api);
    let mut closed = false;
    for _ in 0..50 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
            closed = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(
        closed,
        "node still listening after the upstream was dropped"
    );
    let _ = std::fs::remove_dir_all(dir);
}
