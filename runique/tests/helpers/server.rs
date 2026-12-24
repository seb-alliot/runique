//! Shared test server builder for integration tests.
//!
//! Starts a real axum server once (via OnceLock + dedicated thread) and
//! returns its SocketAddr to any test that calls `test_server_addr()`.
//!
//! Usage:
//! ```rust
//! use crate::helpers::server::test_server_addr;
//!
//! #[tokio::test]
//! async fn my_test() {
//!     let addr = test_server_addr();
//!     let resp = reqwest::get(format!("http://{}/", addr)).await.unwrap();
//!     assert_eq!(resp.status(), 200);
//! }
//! ```

use std::{
    net::SocketAddr,
    sync::{Arc, OnceLock},
};

use axum::{
    Extension, Router, middleware,
    routing::{delete, get, post},
};
use runique::{
    config::app::RuniqueConfig,
    engine::{RuniqueEngine, SecurityPolicies, SessionStores},
    middleware::{
        config::MiddlewareConfig,
        security::{allowed_hosts::HostPolicy, csrf::csrf_middleware},
    },
    security::csrf::CsrfToken,
};
use sea_orm::Database;
use tera::Tera;
use tower_sessions::{MemoryStore, SessionManagerLayer};

// ── Constants ─────────────────────────────────────────────────────────────────

/// SQLite in-memory connection URL used across all test helpers.
pub const SQLITE_URL: &str = "sqlite::memory:";

/// Secret key used by the test server (deterministic for reproducible tokens).
pub const TEST_SECRET: &str = "runique_test_secret_key_for_integration";

// ── Shared server ─────────────────────────────────────────────────────────────

static SERVER_ADDR: OnceLock<SocketAddr> = OnceLock::new();

/// Returns the address of the shared test server, starting it on first call.
///
/// The server runs in its own thread + runtime so it is independent of the
/// tokio runtime created by each `#[tokio::test]`.
pub fn test_server_addr() -> SocketAddr {
    *SERVER_ADDR.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel();

        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().expect("test runtime");
            rt.block_on(async {
                let engine = build_engine().await;
                let app = build_default_router(engine);

                let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                    .await
                    .expect("bind test server");
                let addr = listener.local_addr().expect("local addr");

                tx.send(addr).expect("send addr");
                axum::serve(listener, app).await.expect("serve");
            });
        });

        rx.recv().expect("recv addr")
    })
}

// ── Engine builder ─────────────────────────────────────────────────────────────

/// Builds a `RuniqueEngine` with SQLite in-memory and default middleware config.
/// Reuse this in tests that need `oneshot()` rather than a persistent server.
pub async fn build_engine() -> Arc<RuniqueEngine> {
    build_engine_cfg(false, false).await
}

/// Test engine in development (`config.dev = true`).
pub async fn build_engine_dev() -> Arc<RuniqueEngine> {
    build_engine_cfg(false, true).await
}

/// Engine de test avec `enforce_https = true` (Runique = edge HTTPS → HSTS émis).
pub async fn build_engine_https() -> Arc<RuniqueEngine> {
    build_engine_cfg(true, false).await
}

/// The default test engine, changed by `edit` before it is shared: a test that
/// needs another config, Tera or security policy starts from here.
///
/// ```rust
/// let engine = build_engine_with(|e| e.tera = Arc::new(tera)).await;
/// let engine = build_engine_with(|e| Arc::make_mut(&mut e.config).debug = true).await;
/// ```
pub async fn build_engine_with(edit: impl FnOnce(&mut RuniqueEngine)) -> Arc<RuniqueEngine> {
    let mut engine = build_engine().await;
    edit(Arc::get_mut(&mut engine).expect("fresh engine"));
    engine
}

async fn build_engine_cfg(enforce_https: bool, dev: bool) -> Arc<RuniqueEngine> {
    let db = Database::connect(SQLITE_URL)
        .await
        .expect("sqlite::memory: connect");

    let mut config = RuniqueConfig::default();
    config.server.secret_key = TEST_SECRET.to_string();
    config.security.enforce_https = enforce_https;
    config.dev = dev;

    Arc::new(RuniqueEngine {
        config: Arc::new(config),
        tera: Arc::new(Tera::default()),
        db: runique::db::ADb::from_connection(db),
        url_registry: Arc::new(std::sync::RwLock::new(std::collections::HashMap::new())),
        features: MiddlewareConfig::default(),
        security: SecurityPolicies {
            hosts: Arc::new(HostPolicy::new(vec![], true)),
            ..SecurityPolicies::default()
        },
        sessions: SessionStores::default(),
        extensions: std::collections::HashMap::new(),
        page_defaults: Default::default(),
    })
}

// ── Default router ─────────────────────────────────────────────────────────────

/// Builds the default test Router: CSRF middleware + session layer.
///
/// Routes:
///   GET  /         → 200 "ok", hands the visitor its CSRF token (opens its session)
///   GET  /plain    → 200 "ok", hands nothing out
///   POST /submit   → 200 "submitted"
///   DELETE /delete → 200 "deleted"
pub fn build_default_router(engine: Arc<RuniqueEngine>) -> Router {
    let session_layer = SessionManagerLayer::new(MemoryStore::default());

    Router::new()
        .route("/", get(page_with_token))
        .route("/plain", get(|| async { "ok" }))
        .route("/submit", post(|| async { "submitted" }))
        .route("/delete", delete(|| async { "deleted" }))
        .layer(middleware::from_fn_with_state(engine, csrf_middleware))
        .layer(session_layer)
}

/// A page handing the visitor its token, as one with a form does: a visitor
/// without a session gets one here.
async fn page_with_token(Extension(token): Extension<CsrfToken>) -> &'static str {
    let _ = token.masked();
    "ok"
}

/// Builds a `reqwest::Client` pre-configured for the test server.
pub fn test_client() -> reqwest::Client {
    reqwest::Client::builder()
        .cookie_store(true) // preserve session cookies across requests
        .build()
        .expect("reqwest client")
}

/// Extrait la valeur d'un header d'une réponse `reqwest` (panics si absent).
///
/// # Exemple
/// ```rust
/// let token = server::extract_header(&get_resp, "x-csrf-token");
/// ```
pub fn extract_header(resp: &reqwest::Response, key: &str) -> String {
    resp.headers()
        .get(key)
        .unwrap_or_else(|| panic!("Header '{key}' absent de la réponse"))
        .to_str()
        .unwrap_or_else(|_| panic!("Header '{key}' : valeur non-UTF8"))
        .to_string()
}
