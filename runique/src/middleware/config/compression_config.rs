use serde::{Deserialize, Serialize};
use tower_http::{
    CompressionLevel,
    compression::{
        CompressionLayer,
        predicate::{And, NotForContentType, Predicate, SizeAbove},
    },
};

/// tower-http's default predicate, with the configured size in place of its own.
type CompressWhen =
    And<And<And<SizeAbove, NotForContentType>, NotForContentType>, NotForContentType>;

/// The same for the static files, where fonts and sounds are found too.
type CompressFilesWhen =
    And<And<And<CompressWhen, NotForContentType>, NotForContentType>, NotForContentType>;

/// Response compression passed via closure to `.with_compression(|c| { ... })`.
///
/// On by default, with tower-http's own defaults (32 bytes, `CompressionLevel::Default`).
/// Images, Server-Sent Events and gRPC responses are never compressed. The static
/// files follow the same settings, except fonts, sounds and videos, already
/// compressed by their own format. The media are sent as they were uploaded.
///
/// # Example: bigger threshold, cheaper level
/// ```rust,ignore
/// use runique::tower_http::CompressionLevel;
///
/// .middleware(|m| {
///     m.with_compression(|c| c.min_size(1024).level(CompressionLevel::Fastest))
/// })
/// ```
///
/// # Example: a reverse proxy already compresses
/// ```rust,ignore
/// m.with_compression(|c| c.enabled(false))
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressionConfig {
    pub(crate) enabled: bool,
    pub(crate) min_size: u64,
    /// Not serialized: tower-http's level can't be. Read back at its default.
    #[serde(skip)]
    pub(crate) level: CompressionLevel,
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            min_size: 32,
            level: CompressionLevel::Default,
        }
    }
}

impl CompressionConfig {
    /// Turns response compression on or off.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Smallest response, in bytes, that gets compressed. A response whose
    /// size is unknown (a stream) is compressed whatever this value.
    #[must_use]
    pub fn min_size(mut self, bytes: u64) -> Self {
        self.min_size = bytes;
        self
    }

    /// Compression level, the one of tower-http (`Fastest`, `Default`, `Best`, `Precise(n)`).
    #[must_use]
    pub fn level(mut self, level: CompressionLevel) -> Self {
        self.level = level;
        self
    }

    /// The tower-http layer this configuration describes; `None` when
    /// compression is turned off.
    pub(crate) fn layer(&self) -> Option<CompressionLayer<CompressWhen>> {
        self.layer_when(self.predicate())
    }

    /// The layer of the static files, served outside the middleware stack.
    pub(crate) fn files_layer(&self) -> Option<CompressionLayer<CompressFilesWhen>> {
        self.layer_when(
            self.predicate()
                .and(NotForContentType::const_new("font/"))
                .and(NotForContentType::const_new("audio/"))
                .and(NotForContentType::const_new("video/")),
        )
    }

    fn predicate(&self) -> CompressWhen {
        SizeAbove::new(self.min_size)
            .and(NotForContentType::GRPC)
            .and(NotForContentType::IMAGES)
            .and(NotForContentType::SSE)
    }

    fn layer_when<P: Predicate>(&self, predicate: P) -> Option<CompressionLayer<P>> {
        self.enabled.then(|| {
            CompressionLayer::new()
                .quality(self.level)
                .compress_when(predicate)
        })
    }
}

#[cfg(test)]
mod tests {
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
        let encoding =
            encoding_of_a_500_byte_page(CompressionConfig::default().min_size(100)).await;
        assert_eq!(encoding.as_deref(), Some("gzip"));
    }

    #[tokio::test]
    async fn a_response_below_the_configured_size_is_left_alone() {
        let encoding =
            encoding_of_a_500_byte_page(CompressionConfig::default().min_size(1000)).await;
        assert_eq!(encoding, None);
    }
}
