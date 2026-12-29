//! HTTP error handling: middleware that renders 404/429/500 error pages via Tera.
pub mod error_pages;
pub(crate) mod fallback;
pub(crate) mod render;
pub use error_pages::*;
