//! `DeliveryConfig`: how responses are sent.
use serde::{Deserialize, Serialize};

use super::CompressionConfig;

/// Compression, browser cache and error pages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliveryConfig {
    /// Which answers are compressed and how, set with `.with_compression()`.
    pub compression: CompressionConfig,
    /// Whether the browser may keep the pages, set with `.with_cache()`.
    /// `None` follows the mode: yes in production, no in development.
    pub browser_cache: Option<bool>,
    /// Shows an error page for a 4xx or a 5xx (default: `true`), set with
    /// `.with_debug_errors()`. `DEBUG` decides what the page says.
    pub error_pages: bool,
}

impl Default for DeliveryConfig {
    fn default() -> Self {
        Self {
            compression: CompressionConfig::default(),
            browser_cache: None,
            error_pages: true,
        }
    }
}

impl DeliveryConfig {
    /// Whether the browser may keep the pages in this mode.
    #[must_use]
    pub fn lets_browser_cache(&self, dev: bool) -> bool {
        self.browser_cache.unwrap_or(!dev)
    }
}
