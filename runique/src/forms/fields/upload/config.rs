//! What a field accepts and where it puts it: extensions, size, path.
use std::{path::Path, sync::Arc};

use serde::Serialize;

use super::size::{DEFAULT_MAX_SIZE, FileSize};

/// Extension whitelist applied during file validation.
/// SVG is always rejected for images regardless of the list (XSS risk).
#[derive(Debug, Clone, Serialize)]
pub struct AllowedExtensions {
    pub extensions: Vec<String>,
}

impl AllowedExtensions {
    /// Custom extension list (lowercase, without dot: `vec!["jpg", "png"]`).
    pub fn new(extensions: Vec<&str>) -> Self {
        Self {
            extensions: extensions.iter().map(|s| s.to_string()).collect(),
        }
    }

    /// Preset for web images: jpg, jpeg, png, gif, webp, avif.
    pub fn images() -> Self {
        Self::new(vec!["jpg", "jpeg", "png", "gif", "webp", "avif"])
    }

    /// Preset for audio: mp3, ogg, oga, wav, m4a, flac, aac.
    pub fn audio() -> Self {
        Self::new(vec!["mp3", "ogg", "oga", "wav", "m4a", "flac", "aac"])
    }

    /// Preset for video: mp4, webm, mov, ogv.
    pub fn video() -> Self {
        Self::new(vec!["mp4", "webm", "mov", "ogv"])
    }

    /// Preset for documents: pdf, doc, docx, txt, odt.
    pub fn documents() -> Self {
        Self::new(vec!["pdf", "doc", "docx", "txt", "odt"])
    }

    /// No extension filter. Every extension is accepted except those a browser
    /// runs as a page (`.svg`, `.html`, `.js`…, see [`is_allowed`](Self::is_allowed)).
    /// The content is not inspected: that check belongs to the caller.
    pub fn any() -> Self {
        Self { extensions: vec![] }
    }

    /// Returns whether `filename`'s extension passes this whitelist.
    /// Always rejects what a browser runs as a page of the site once served
    /// from the media root ([`ACTIVE_CONTENT`]), whatever the list; an empty
    /// list allows any other extension.
    pub fn is_allowed(&self, filename: &str) -> bool {
        let ext = Path::new(filename)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase);
        if ext
            .as_deref()
            .is_some_and(|ext| ACTIVE_CONTENT.contains(&ext))
        {
            return false;
        }
        if self.extensions.is_empty() {
            return true;
        }
        ext.is_some_and(|ext| {
            self.extensions
                .iter()
                .any(|allowed| allowed.to_lowercase() == ext)
        })
    }
}

/// Extensions a browser opens as a document of the site's origin (scripts,
/// forms, redirects): never accepted by a file field, whatever its list says.
pub const ACTIVE_CONTENT: [&str; 10] = [
    "svg", "svgz", "html", "htm", "xhtml", "xht", "shtml", "xml", "js", "mjs",
];

impl AllowedExtensions {}

pub type UploadPathFn = Option<Arc<dyn Fn(&str) -> String + Send + Sync>>;

/// File upload configuration
#[derive(Clone, Serialize)]
pub struct FileUploadConfig {
    #[serde(skip_serializing)]
    pub upload_to: UploadPathFn,
    pub max_size: Option<u64>,
}

impl Default for FileUploadConfig {
    fn default() -> Self {
        Self {
            upload_to: None,
            max_size: Some(DEFAULT_MAX_SIZE),
        }
    }
}

impl std::fmt::Debug for FileUploadConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileUploadConfig")
            .field("upload_to", &self.upload_to.as_ref().map(|_| "Fn(...)"))
            .field("max_size", &self.max_size)
            .finish()
    }
}

impl FileUploadConfig {
    /// Creates a config with no upload path set and the default 10 MB max size.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets a fixed upload destination path, overriding the field-name-derived default.
    pub fn upload_to(mut self, path: String) -> Self {
        let f = Arc::new(move |_field_name: &str| path.clone());
        self.upload_to = Some(f);
        self
    }

    /// Sets the maximum accepted upload size.
    pub fn max_size(mut self, size: FileSize) -> Self {
        self.max_size = Some(size.as_bytes());
        self
    }
}
