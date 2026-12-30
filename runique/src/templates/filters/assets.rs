//! Global registration of Tera filters/functions: `register_asset_filters` and `| markdown` filter.
use std::sync::Arc;

use tera::{Kwargs, State, Tera};

use super::{
    csrf_field::CsrfFieldFilter,
    dates::{display_time_filter, format_date_filter},
    text::{MarkdownFilter, SanitizeFilter, humanize_filter, mask_filter, plaintext_filter},
};
use crate::{
    aliases::{ARlockmap, StrMap},
    config::{StaticConfig, asset_token::css_token, lang::SiteLangs},
    security::csrf::CsrfTokenFunction,
    templates::{
        filters::{contrib::register_contrib, form::FormFilter},
        url::LinkFunction,
    },
};

// Internal generic function to avoid repetition.
// A non-string input no longer needs a hand-written error: Tera rejects it on the
// `&str` argument and reports the offending value itself.
/// The URL of `file` under `base_url`, with the cache-busting `version`
/// when there is one: what `{% static %}` and its siblings write.
pub(crate) fn asset_url(base_url: &str, file: &str, version: &str) -> String {
    let full_url = format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        file.trim_start_matches('/')
    );
    if version.is_empty() {
        full_url
    } else {
        format!(r#"{}?v={}"#, full_url, version)
    }
}

pub(in crate::templates) fn register_filter(
    base_url: String,
    version: String,
) -> impl Fn(&str, Kwargs, &State) -> String {
    move |file: &str, _: Kwargs, _: &State| asset_url(&base_url, file, &version)
}

fn integrity_filter(hashes: StrMap) -> impl Fn(&str, Kwargs, &State) -> String {
    move |file: &str, _: Kwargs, _: &State| hashes.get(file).cloned().unwrap_or_default()
}

/// Registers `static_integrity`: the SRI hash of a project's static file, empty
/// when it has none. For a path only known at render time, which `{% static %}`
/// can't hash as it does a literal one. Registering again replaces the hashes.
pub fn register_integrity_filter(tera: &mut Tera, hashes: StrMap) {
    tera.register_filter("static_integrity", integrity_filter(hashes));
}

/// Registers `link` for a site of several languages: a `{lang}` route is
/// written in the one being answered. Replaces the `link` registered before.
pub(crate) fn register_lang_link(tera: &mut Tera, url_registry: ARlockmap, site: Arc<SiteLangs>) {
    tera.register_function("link", LinkFunction::new(url_registry).for_site(Some(site)));
}

/// Registers Runique's built-in Tera filters and functions on `tera`, with the
/// URLs of `files` (`static_url`, `media_url` and Runique's own two): contrib
/// builtins (urlencode, slug, date…), `static`/`media`/`runique_static`/`runique_media`
/// URL filters (versioned via a CSS cache-busting token), `form`, `csrf_field`,
/// `markdown`, `sanitize`, `plaintext`, `format_date`, `display_time`, `humanize`, and the
/// `csrf_token`/`link` functions.
pub fn register_asset_filters(tera: &mut Tera, files: &StaticConfig, url_registry: ARlockmap) {
    let version = css_token();

    // Filters inherited from Tera 1's `builtins` feature (urlencode, slug, date…),
    // moved to `tera-contrib` in 2.0. Registered first: the internal templates
    // rely on them.
    register_contrib(tera);

    tera.register_filter("mask", mask_filter);
    tera.register_filter(
        "static",
        register_filter(files.static_url.clone(), version.clone()),
    );
    // Tera refuses a template naming an unknown filter: `js.html` needs this one
    // to load. The template loader replaces it once the files are hashed.
    register_integrity_filter(tera, StrMap::new());
    tera.register_filter(
        "media",
        register_filter(files.media_url.clone(), String::new()),
    );
    tera.register_filter(
        "runique_static",
        register_filter(files.static_runique_url.clone(), version),
    );
    tera.register_filter(
        "runique_media",
        register_filter(files.media_runique.clone(), String::new()),
    );
    // Filters declaring `is_safe()` — their output is HTML that Runique built and
    // sanitized, and it is emitted unescaped without any `| safe` in the template.
    tera.register_filter("form", FormFilter);
    tera.register_filter("csrf_field", CsrfFieldFilter);
    tera.register_filter("markdown", MarkdownFilter);
    tera.register_filter("sanitize", SanitizeFilter);
    // Auto-escaped like any plain value.
    tera.register_filter("plaintext", plaintext_filter);
    tera.register_filter("format_date", format_date_filter);
    tera.register_filter("display_time", display_time_filter(None));
    tera.register_filter("humanize", humanize_filter);
    tera.register_function("csrf_token", CsrfTokenFunction);
    tera.register_function("link", LinkFunction::new(url_registry));
}
