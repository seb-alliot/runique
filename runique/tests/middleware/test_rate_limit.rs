use std::sync::Arc;

use axum::{Router, routing::get};
use runique::security::abuse::rate_limit::{RateLimiter, rate_limit_middleware};

use crate::helpers::{assert::assert_status, request};

#[test]
fn test_new_allows_first_request() {
    let limiter = RateLimiter::new().max_requests(5).retry_after(60);
    assert!(limiter.is_allowed("127.0.0.1"));
}

#[test]
fn test_allows_up_to_max() {
    let limiter = RateLimiter::new().max_requests(3).retry_after(60);
    assert!(limiter.is_allowed("ip1"));
    assert!(limiter.is_allowed("ip1"));
    assert!(limiter.is_allowed("ip1"));
    // 4e requête dépasse la limite
    assert!(!limiter.is_allowed("ip1"));
}

#[test]
fn test_different_keys_independent() {
    let limiter = RateLimiter::new().max_requests(1).retry_after(60);
    assert!(limiter.is_allowed("ip-a"));
    assert!(limiter.is_allowed("ip-b")); // clé différente → indépendante
    assert!(!limiter.is_allowed("ip-a")); // ip-a est épuisée
}

#[test]
fn test_window_reset() {
    // Fenêtre de 0 secondes : chaque appel repart d'une nouvelle fenêtre
    let limiter = RateLimiter::new().max_requests(1).retry_after(0);
    assert!(limiter.is_allowed("ip"));
    // La fenêtre est expirée dès le prochain appel
    std::thread::sleep(std::time::Duration::from_millis(10));
    assert!(limiter.is_allowed("ip")); // nouvelle fenêtre → autorisé
}

#[test]
fn test_clone_shares_state() {
    let limiter = RateLimiter::new().max_requests(2).retry_after(60);
    let clone = limiter.clone();
    assert!(limiter.is_allowed("ip"));
    assert!(clone.is_allowed("ip")); // le clone partage le store (Arc)
    // 3e appel sur l'original doit être refusé
    assert!(!limiter.is_allowed("ip"));
}

#[test]
fn test_max_requests_field() {
    let limiter = RateLimiter::new().max_requests(42).retry_after(30);
    assert_eq!(limiter.max_requests, 42);
    assert_eq!(limiter.window.as_secs(), 30);
}

#[test]
fn test_default_values() {
    let limiter = RateLimiter::new();
    assert_eq!(limiter.max_requests, 60);
    assert_eq!(limiter.window.as_secs(), 60);
}

#[test]
fn test_retry_after_zero_when_unknown_key() {
    let limiter = RateLimiter::new().max_requests(5).retry_after(60);
    assert_eq!(limiter.retry_after_secs("unknown"), 0);
}

#[test]
fn test_retry_after_nonzero_after_limit_exceeded() {
    let limiter = RateLimiter::new().max_requests(1).retry_after(60);
    let _ = limiter.is_allowed("ip");
    let _ = limiter.is_allowed("ip"); // dépasse la limite
    assert!(limiter.retry_after_secs("ip") > 0);
}

// ── rate_limit_middleware — intégration HTTP ──────────────────────────────────

fn rate_app(max: u32, retry_after: u64) -> Router {
    let limiter = Arc::new(
        RateLimiter::new()
            .max_requests(max)
            .retry_after(retry_after),
    );
    Router::new()
        .route("/", get(|| async { "ok" }))
        .layer(axum::middleware::from_fn_with_state(
            limiter,
            rate_limit_middleware,
        ))
}

#[tokio::test]
async fn test_middleware_allows_under_limit() {
    let app = rate_app(5, 60);
    let resp = request::get(app, "/").await;
    assert_status(&resp, 200);
}

#[tokio::test]
async fn test_middleware_blocks_over_limit() {
    let limiter = Arc::new(RateLimiter::new().max_requests(2).retry_after(60));
    let app = Router::new().route("/", get(|| async { "ok" })).layer(
        axum::middleware::from_fn_with_state(limiter.clone(), rate_limit_middleware),
    );

    // Épuise la limite
    let _ = limiter.is_allowed("unknown");
    let _ = limiter.is_allowed("unknown");

    let resp = request::get(app, "/").await;
    assert_status(&resp, 429);
}

#[tokio::test]
async fn test_middleware_extract_ip_x_forwarded_for() {
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    let app = rate_app(100, 60);
    let req = Request::builder()
        .uri("/")
        .header("x-forwarded-for", "1.2.3.4, 5.6.7.8")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), 200);
}

#[tokio::test]
async fn test_middleware_extract_ip_x_real_ip() {
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    let app = rate_app(100, 60);
    let req = Request::builder()
        .uri("/")
        .header("x-real-ip", "9.9.9.9")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), 200);
}

#[tokio::test]
async fn test_middleware_no_ip_header_uses_unknown() {
    let app = rate_app(100, 60);
    let resp = request::get(app, "/").await;
    assert_status(&resp, 200);
}

#[tokio::test]
async fn test_middleware_429_has_retry_after_header() {
    let limiter = Arc::new(RateLimiter::new().max_requests(1).retry_after(60));
    let app = Router::new().route("/", get(|| async { "ok" })).layer(
        axum::middleware::from_fn_with_state(limiter.clone(), rate_limit_middleware),
    );

    let _ = limiter.is_allowed("unknown");
    let _ = limiter.is_allowed("unknown");

    let resp = request::get(app, "/").await;
    assert_status(&resp, 429);
    assert!(resp.headers().contains_key("retry-after"));
}

#[tokio::test]
async fn test_spawn_cleanup_does_not_corrupt_concurrent_limiting() {
    // spawn_cleanup et is_allowed() se disputent le même mutex interne. Un
    // intervalle de tick court qui chevauche des appels réels vérifie l'absence
    // de deadlock/race entre les deux — pas juste que le spawn seul ne panique pas.
    let limiter = RateLimiter::new().max_requests(3).retry_after(60);
    limiter.spawn_cleanup(tokio::time::Duration::from_millis(15));

    for _ in 0..3 {
        assert!(limiter.is_allowed("race-key"));
        tokio::time::sleep(tokio::time::Duration::from_millis(20)).await;
    }
    assert!(
        !limiter.is_allowed("race-key"),
        "la limite doit rester correcte malgré les ticks de cleanup concurrents"
    );
}

// ── route_layer — pattern utilisé dans url.rs ─────────────────────────────────

/// Vérifie que route_layer avec rate_limit_middleware bloque après N requêtes.
/// Reproduit exactement le câblage de url.rs pour /upload-image.
#[tokio::test]
async fn test_route_layer_blocks_after_limit() {
    let limiter = Arc::new(RateLimiter::new().max_requests(5).retry_after(60));

    let app = Router::new()
        .route("/upload-image", get(|| async { "ok" }))
        .route_layer(axum::middleware::from_fn_with_state(
            limiter,
            rate_limit_middleware,
        ));

    // Les 5 premières requêtes passent
    for _ in 0..5 {
        let resp = request::get(app.clone(), "/upload-image").await;
        assert_status(&resp, 200);
    }

    // La 6e est bloquée
    let resp = request::get(app.clone(), "/upload-image").await;
    assert_status(&resp, 429);
    assert!(resp.headers().contains_key("retry-after"));
}

/// Vérifie que route_layer n'affecte pas les autres routes du même routeur.
#[tokio::test]
async fn test_route_layer_does_not_affect_other_routes() {
    let limiter = Arc::new(RateLimiter::new().max_requests(1).retry_after(60));

    let app = Router::new()
        .route("/upload-image", get(|| async { "upload" }))
        .route_layer(axum::middleware::from_fn_with_state(
            limiter,
            rate_limit_middleware,
        ))
        .route("/autre", get(|| async { "autre" }));

    // Épuise la limite sur /upload-image
    request::get(app.clone(), "/upload-image").await;
    let bloque = request::get(app.clone(), "/upload-image").await;
    assert_status(&bloque, 429);

    // /autre n'est pas affecté
    let autre = request::get(app.clone(), "/autre").await;
    assert_status(&autre, 200);
}

// ── client_ip : la clé du limiteur vient de ClientIp, sinon du pair ───────────

mod client_key {
    use std::{net::SocketAddr, sync::Arc};

    use axum::{
        Router,
        body::Body,
        extract::ConnectInfo,
        http::{Request, StatusCode},
        routing::get,
    };
    use http_body_util::BodyExt;
    use runique::security::{ClientIp, RateLimiter, rate_limit_middleware};
    use tower::ServiceExt;

    fn app(max: u32) -> Router {
        let limiter = Arc::new(RateLimiter::new().max_requests(max).retry_after(60));
        Router::new().route("/", get(|| async { "ok" })).layer(
            axum::middleware::from_fn_with_state(limiter, rate_limit_middleware),
        )
    }

    async fn hit(
        app: &Router,
        peer: Option<&str>,
        client: Option<&str>,
        xff: Option<&str>,
    ) -> axum::response::Response {
        let mut req = Request::builder().uri("/");
        if let Some(v) = xff {
            req = req.header("x-forwarded-for", v);
        }
        let mut req = req.body(Body::empty()).unwrap();
        if let Some(p) = peer {
            let addr: SocketAddr = format!("{p}:5000").parse().unwrap();
            req.extensions_mut().insert(ConnectInfo(addr));
        }
        if let Some(c) = client {
            req.extensions_mut().insert(ClientIp(c.parse().unwrap()));
        }
        app.clone().oneshot(req).await.unwrap()
    }

    #[tokio::test]
    async fn each_peer_has_its_own_quota() {
        let app = app(1);
        assert_eq!(
            hit(&app, Some("203.0.113.1"), None, None).await.status(),
            StatusCode::OK
        );
        let refused = hit(&app, Some("203.0.113.1"), None, None).await;
        assert_eq!(refused.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(refused.headers().contains_key("retry-after"));
        let body = refused.into_body().collect().await.unwrap().to_bytes();
        assert!(!body.is_empty());
        // Un autre pair n'est pas touché : sans client_ip, tous partageraient "unknown".
        assert_eq!(
            hit(&app, Some("203.0.113.2"), None, None).await.status(),
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn without_any_address_every_request_shares_the_unknown_key() {
        let app = app(1);
        assert_eq!(hit(&app, None, None, None).await.status(), StatusCode::OK);
        assert_eq!(
            hit(&app, None, None, None).await.status(),
            StatusCode::TOO_MANY_REQUESTS
        );
    }

    #[tokio::test]
    async fn the_resolved_client_ip_wins_over_the_peer() {
        let app = app(1);
        // Même client résolu derrière deux pairs différents : une seule clé.
        assert_eq!(
            hit(&app, Some("10.0.0.1"), Some("198.51.100.7"), None)
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            hit(&app, Some("10.0.0.2"), Some("198.51.100.7"), None)
                .await
                .status(),
            StatusCode::TOO_MANY_REQUESTS
        );
        // Un autre client résolu derrière le même pair : autre clé.
        assert_eq!(
            hit(&app, Some("10.0.0.1"), Some("198.51.100.8"), None)
                .await
                .status(),
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn a_forged_forwarded_header_does_not_change_the_key() {
        let app = app(1);
        assert_eq!(
            hit(&app, Some("203.0.113.9"), None, Some("1.1.1.1"))
                .await
                .status(),
            StatusCode::OK
        );
        // Le pair n'est pas un proxy de confiance (pas de ClientIp) : changer
        // l'en-tête ne remet pas le quota à zéro.
        assert_eq!(
            hit(&app, Some("203.0.113.9"), None, Some("2.2.2.2"))
                .await
                .status(),
            StatusCode::TOO_MANY_REQUESTS
        );
    }

    #[tokio::test]
    async fn an_ipv6_client_shares_one_quota_over_its_64() {
        let app = app(1);
        let v6 = |a: &str| {
            let app = app.clone();
            let a = a.to_string();
            async move {
                let mut req = Request::builder().uri("/").body(Body::empty()).unwrap();
                req.extensions_mut().insert(ClientIp(a.parse().unwrap()));
                app.oneshot(req).await.unwrap().status()
            }
        };
        assert_eq!(v6("2001:db8:1:2::1").await, StatusCode::OK);
        assert_eq!(v6("2001:db8:1:2::2").await, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(v6("2001:db8:1:3::1").await, StatusCode::OK);
    }
}

#[test]
fn debug_shows_the_settings_of_the_limiter() {
    let limiter = RateLimiter::new()
        .max_requests(42)
        .retry_after(30)
        .only_methods(vec![axum::http::Method::POST]);
    let shown = format!("{limiter:?}");
    assert!(shown.starts_with("RateLimiter"), "{shown}");
    assert!(shown.contains("max_requests: 42"), "{shown}");
    assert!(shown.contains("30s"), "{shown}");
    assert!(shown.contains("POST"), "{shown}");
}
