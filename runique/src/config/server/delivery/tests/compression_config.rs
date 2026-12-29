use axum::{
    Router,
    body::Body,
    http::{Request, header},
    routing::get,
};
use tower::ServiceExt;
use tower_http::CompressionLevel;

use super::CompressionConfig;

#[test]
fn the_defaults_are_on_32_bytes_and_the_default_level() {
    let config = CompressionConfig::default();
    assert!(config.enabled);
    assert_eq!(config.min_size, 32);
    assert_eq!(config.level, CompressionLevel::Default);
}

#[test]
fn enabled_sets_the_flag_whichever_way() {
    let off = CompressionConfig::default().enabled(false);
    assert!(!off.enabled);
    assert!(off.enabled(true).enabled);
}

#[test]
fn min_size_sets_the_threshold_and_keeps_the_rest() {
    let config = CompressionConfig::default().min_size(1024);
    assert_eq!(config.min_size, 1024);
    assert!(config.enabled);
    assert_eq!(config.level, CompressionLevel::Default);
    assert_eq!(CompressionConfig::default().min_size(0).min_size, 0);
}

#[test]
fn level_sets_the_level_and_keeps_the_rest() {
    let fastest = CompressionConfig::default().level(CompressionLevel::Fastest);
    assert_eq!(fastest.level, CompressionLevel::Fastest);
    assert!(fastest.enabled);
    assert_eq!(fastest.min_size, 32);
    assert_eq!(
        CompressionConfig::default()
            .level(CompressionLevel::Best)
            .level,
        CompressionLevel::Best
    );
}

#[test]
fn a_disabled_configuration_has_no_layer_and_an_enabled_one_has() {
    assert!(CompressionConfig::default().layer().is_some());
    assert!(
        CompressionConfig::default()
            .enabled(false)
            .layer()
            .is_none()
    );
    assert!(
        CompressionConfig::default()
            .enabled(false)
            .enabled(true)
            .layer()
            .is_some()
    );
}

/// The `Content-Encoding` of a 500-byte page behind the layer, for a client
/// that accepts gzip.
async fn encoding_of_a_500_byte_page(config: CompressionConfig) -> Option<String> {
    let app = Router::new()
        .route("/", get(|| async { "a".repeat(500) }))
        .layer(config.layer().expect("compression is on"));
    let req = Request::builder()
        .uri("/")
        .header(header::ACCEPT_ENCODING, "gzip")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    resp.headers()
        .get(header::CONTENT_ENCODING)
        .map(|v| v.to_str().unwrap().to_string())
}

#[tokio::test]
async fn a_response_above_the_configured_size_is_compressed() {
    let encoding = encoding_of_a_500_byte_page(CompressionConfig::default().min_size(100)).await;
    assert_eq!(encoding.as_deref(), Some("gzip"));
}

#[tokio::test]
async fn a_response_below_the_configured_size_is_left_alone() {
    let encoding = encoding_of_a_500_byte_page(CompressionConfig::default().min_size(1000)).await;
    assert_eq!(encoding, None);
}
