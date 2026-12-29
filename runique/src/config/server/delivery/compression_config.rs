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
#[path = "tests/compression_config.rs"]
mod tests;
