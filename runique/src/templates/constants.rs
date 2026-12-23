//! The constants of the template engine: the templates Runique ships
//! (errors, base, CSRF, admin…) and the regex that find its tags in a source
//! (`{% static %}`, `{% media %}`, `{% link %}`).
use std::sync::LazyLock;

use regex::Regex;

use crate::tpls;

/// Built-in templates with no dependency on other internal templates,
/// `(tera_name, embedded_content)` pairs, content embedded at compile time via
/// `include_str!` (see the `tpls!` macro). Registered into Tera by
/// `TemplateLoader::internal_templates`.
pub const SIMPLE_TEMPLATES: &[(&str, &str)] = tpls![
    ("base_index.html", "runique_index/base_index.html"),
    ("message.html", "message/message.html"),
    // One page for every status: the names stay apart so a project can
    // replace one status's page with its own `404.html`.
    ("400.html", "errors/status.html"),
    ("404.html", "errors/status.html"),
    ("413.html", "errors/status.html"),
    ("429.html", "errors/status.html"),
    ("500.html", "errors/status.html"),
    ("503.html", "errors/status.html"),
    ("debug.html", "errors/debug_error.html"),
    ("csrf.html", "csrf/csrf.html"),
    ("csrf_js.html", "csrf/csrf_js.html"),
    ("csp.html", "csp/csp.html"),
    ("hreflang.html", "hreflang/hreflang.html"),
    ("js_files.html", "asset/js.html"),
];

/// Partials composing the built-in error page body (`errors/corps-error/`),
/// `(tera_name, embedded_content)` pairs; see [`SIMPLE_TEMPLATES`].
pub const ERROR_CORPS: &[(&str, &str)] = tpls![
    ("header-error.html", "errors/corps-error/header-error.html"),
    (
        "template-info.html",
        "errors/corps-error/template-info.html"
    ),
    (
        "trace-error.html",
        "errors/corps-error/stack-trace-error.html"
    ),
    ("request-info.html", "errors/corps-error/request-info.html"),
    ("zone-info.html", "errors/corps-error/zone-info.html"),
    ("footer-error.html", "errors/corps-error/footer-error.html"),
];

/// Built-in authentication pages (forgot/reset password), `(tera_name,
/// embedded_content)` pairs; see [`SIMPLE_TEMPLATES`].
pub const AUTH_TEMPLATES: &[(&str, &str)] = tpls![
    ("auth/forgot_password.html", "auth/forgot_password.html"),
    ("auth/reset_password.html", "auth/reset_password.html"),
];

/// Built-in admin panel templates (login, dashboard, CRUD views, history,
/// notification emails…), `(tera_name, embedded_content)` pairs; see
/// [`SIMPLE_TEMPLATES`].
pub const ADMIN_TEMPLATES: &[(&str, &str)] = tpls![
    // Layout: the page frame every admin page extends.
    (
        "admin/admin_template.html",
        "admin/layout/admin_template.html"
    ),
    ("admin_base.html", "admin/layout/admin_base.html"),
    // Pages: what a route renders, made of the blocks of `component::admin`.
    ("admin/login.html", "admin/pages/login.html"),
    ("admin/dashboard.html", "admin/pages/dashboard.html"),
    ("admin/list.html", "admin/pages/list.html"),
    ("admin/create.html", "admin/pages/create.html"),
    ("admin/edit.html", "admin/pages/edit.html"),
    ("admin/detail.html", "admin/pages/detail.html"),
    ("admin/history.html", "admin/pages/history.html"),
    ("admin/history_diff.html", "admin/pages/history_diff.html"),
    ("admin/rights.html", "admin/pages/rights.html"),
    ("admin/transfer.html", "admin/pages/transfer.html"),
    // What an htmx request for the list gets, included by its page.
    ("admin/list_partial.html", "admin/pages/list_partial.html"),
    // Emails sent by the admin.
    (
        "admin/reset_password_email.html",
        "admin/emails/reset_password_email.html"
    ),
    (
        "admin/user_created_email.html",
        "admin/emails/user_created_email.html"
    ),
];

/// [`ADMIN_TEMPLATES`] when the admin is compiled, none otherwise: they call
/// components that only exist with it.
pub(crate) const LOADED_ADMIN_TEMPLATES: &[(&str, &str)] = if cfg!(feature = "admin") {
    ADMIN_TEMPLATES
} else {
    &[]
};

/// The extensions of the template files the loader reads from the template
/// folders, and the ones Tera escapes.
pub const TEMPLATE_EXTENSIONS: [&str; 2] = ["html", "xml"];

// ── Regex for the tags of a template source ──

pub static BALISE_LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?P<q>["'])\{%\s*(?P<tag>static|media|runique_static)\s*"(?P<link>[^"]+)"\s*%\}["']"#,
    )
    .unwrap()
});

/// Handles `{% media var %}` / `{% static var %}` with a Tera variable (no quotes).
pub static BALISE_LINK_VAR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\{%\s*(?P<tag>static|media)\s+(?P<var>[a-zA-Z_][a-zA-Z0-9_.\[\]]*)\s*%}"#)
        .unwrap()
});

pub static LINK_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\{%\s*link\s*['"](?P<name>[^'"]+)['"]\s*(?:,\s*)?(?P<params>[^%]*?)\s*%}"#)
        .unwrap()
});

pub static FORM_FIELD_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{%\s*form\.([a-zA-Z0-9_]+)\.([a-zA-Z0-9_]+)\s*%}").unwrap());

pub static FORM_FULL_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{%\s*form\.([a-zA-Z0-9_]+)\s*%}").unwrap());

/// Matches `{{ form_fields.html }}`: Runique-generated HTML, never user input.
/// Rewrites to `{{ form_fields.html | safe }}` during template preprocessing.
pub static ADMIN_FORM_HTML_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{\{\s*form_fields\.html\s*\}\}").unwrap());
