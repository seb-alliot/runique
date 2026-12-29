//! HTML sanitization via ammonia: pre-configured builder for rich-text, whitelist of tags/attributes.
use std::{collections::HashSet, sync::LazyLock};

use ammonia::Builder;

/// Pre-configured ammonia builder, initialized once, reused for each request.
use super::allowed_html::{ALLOWED_ATTRS, ALLOWED_TAGS, RICH_CONTENT_FIELDS};

/// Pre-configured ammonia builder, initialized once, reused for each request.
static RICH_BUILDER: LazyLock<Builder<'static>> = LazyLock::new(|| {
    let mut builder = Builder::new();

    // Allowed tags and attributes (whitelist)
    builder.tags(ALLOWED_TAGS.clone());
    builder.tag_attributes(ALLOWED_ATTRS.clone());

    // Strict URL schemes
    builder.url_schemes(HashSet::from(["http", "https"]));

    // Disallow relative URLs (open redirect prevention)
    builder.url_relative(ammonia::UrlRelative::Deny);

    // Force rel="noopener noreferrer" on all links
    builder.link_rel(Some("noopener noreferrer"));

    // Allow target="_blank" only (blocks _top, _parent, etc.)
    builder.add_tag_attributes("a", &["target"]);
    builder.add_tag_attribute_values("a", "target", &["_blank"]);

    // Strip HTML comments
    builder.strip_comments(true);

    builder
});

/// Ammonia builder for Markdown output. Same tag/attribute whitelist as rich
/// text, but allows same-origin relative URLs (common in Markdown links/images).
/// Schemes stay restricted to http/https/mailto, so `javascript:`/`data:` links
/// and any embedded raw HTML are stripped.
static MARKDOWN_BUILDER: LazyLock<Builder<'static>> = LazyLock::new(|| {
    let mut builder = Builder::new();
    builder.tags(ALLOWED_TAGS.clone());
    builder.tag_attributes(ALLOWED_ATTRS.clone());
    builder.url_schemes(HashSet::from(["http", "https", "mailto"]));
    // A relative URL carries no scheme, so it cannot smuggle `javascript:`.
    builder.url_relative(ammonia::UrlRelative::PassThrough);
    builder.link_rel(Some("noopener noreferrer"));
    builder.strip_comments(true);
    builder
});

// =============================
// STRICT MODE — TEXT ONLY
// =============================

#[doc = include_str!("../../../doc-tests/sanitizer/sanitizer_strict.md")]
#[must_use]
pub fn sanitize_strict(input: &str) -> String {
    if input.is_empty() {
        return String::new();
    }

    // Strip all HTML tags — ammonia encodes `&` → `&amp;` as a side effect,
    // so we decode entities afterwards to store plain text.
    //
    // Words like `javascript:` or `data:` are left where the visitor typed
    // them: as text they are harmless, and removing them was no protection for
    // a value placed in an `href` (`java<TAB>script:` got through, a browser
    // drops the tab). A link's value comes from a URL field, which checks the
    // scheme (`TextField::url`).
    let stripped = Builder::new().tags(HashSet::new()).clean(input).to_string();
    let decoded = html_escape::decode_html_entities(&stripped);
    decoded.trim().to_string()
}

// =============================
// RICH MODE — CONTROLLED HTML
// =============================

#[doc = include_str!("../../../doc-tests/sanitizer/sanitizer_rich.md")]
#[must_use]
pub fn sanitize_rich(input: &str) -> String {
    if input.is_empty() {
        return String::new();
    }

    RICH_BUILDER.clean(input).to_string().trim().to_string()
}

/// Sanitizes HTML produced by the Markdown renderer. Defends against XSS in
/// user-authored Markdown: raw `<script>`, `onerror=` handlers, and
/// `javascript:`/`data:` link or image URLs.
#[must_use]
pub fn sanitize_markdown(html: &str) -> String {
    if html.is_empty() {
        return String::new();
    }
    MARKDOWN_BUILDER.clean(html).to_string()
}

// =============================
// SINGLE ENTRY POINT
// =============================

#[doc = include_str!("../../../doc-tests/sanitizer/sanitizer.md")]
#[must_use]
pub fn sanitize(field: &str, input: &str) -> String {
    if RICH_CONTENT_FIELDS.contains(field) {
        sanitize_rich(input)
    } else {
        sanitize_strict(input)
    }
}

/// =============================
/// XSS TESTS (OWASP + extras)
/// =============================
#[cfg(test)]
#[path = "tests/sanitizer.rs"]
mod tests;
