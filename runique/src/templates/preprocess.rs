//! Runique's tags rewritten into Tera before a template is loaded.
use regex::Captures;

use super::{
    constants::*,
    loader::{Integrity, TemplateLoader},
};
use crate::templates::same_line_count::same_line_count;

/// `content` rewritten as Runique loads its templates (`{% csrf %}`,
/// `{% static %}`, `{% runique_static %}`, `{% link %}`…), without the SRI
/// hashes: for a test that builds its own Tera from Runique's templates.
#[doc(hidden)]
pub fn preprocess(content: &str) -> String {
    TemplateLoader::process_content(content.to_string(), &Integrity::default())
}

impl TemplateLoader {
    /// Applies all Runique transformations on a template content
    pub(super) fn process_content(mut content: String, integrity_map: &Integrity) -> String {
        // Simple replacements (Runique DSL)
        content = content.replace("{% csrf %}", r#"{% include "csrf.html" %}"#);
        content = content.replace("{% messages %}", r#"{% include "message.html" %}"#);
        content = content.replace("{% csp %}", r#"{% include "csp.html" %}"#);
        content = content.replace("{% hreflang %}", r#"{% include "hreflang.html" %}"#);

        // Form processing (Isolated fields)
        // No `| safe` is appended: the `form` filter declares `is_safe()`, so the
        // HTML it returns is emitted unescaped on its own authority. Same for
        // `| markdown` and `| sanitize`, which no longer need a rewrite at all.
        content = FORM_FIELD_REGEX
            .replace_all(&content, |caps: &Captures| {
                same_line_count(
                    &caps[0],
                    format!(r"{{{{ {} | form(field='{}') }}}}", &caps[1], &caps[2]),
                )
            })
            .to_string();

        // Form processing (Full form)
        content = FORM_FULL_REGEX
            .replace_all(&content, |caps: &Captures| {
                same_line_count(&caps[0], format!("{{{{ {} | form }}}}", &caps[1]))
            })
            .to_string();

        // Named link processing (link)
        content = LINK_REGEX
            .replace_all(&content, |caps: &Captures| {
                let name = &caps["name"];
                let params = caps
                    .name("params")
                    .map(|m| m.as_str().trim())
                    .filter(|s| !s.is_empty());
                let written = match params {
                    Some(p) => format!(r"{{{{ link(link='{}', {}) }}}}", name, p),
                    None => format!(r"{{{{ link(link='{}') }}}}", name),
                };
                same_line_count(&caps[0], written)
            })
            .to_string();

        // Admin form HTML ({{ form_fields.html }} → {{ form_fields.html | safe }})
        // form_fields.html is always Runique-generated HTML, never raw user input.
        content = ADMIN_FORM_HTML_REGEX
            .replace_all(&content, |caps: &Captures| {
                same_line_count(&caps[0], "{{ form_fields.html | safe }}".to_string())
            })
            .to_string();

        // Static/Media processing — literal strings: {% static "path" %} / {% media "path" %}
        content = BALISE_LINK
            .replace_all(&content, |caps: &Captures| {
                let path = &caps["link"];
                let tag = &caps["tag"];
                let q = &caps["q"];
                let url = format!(r#"{{{{ "{}" | {} }}}}"#, path, tag);
                // Each tag's files are hashed from its own folder.
                let map = match tag {
                    "runique_static" => &integrity_map.runique,
                    _ => &integrity_map.site,
                };
                let written = match map.get(path) {
                    Some(hash) => {
                        format!(
                            r#"{}{}{} integrity="{}" crossorigin="anonymous""#,
                            q, url, q, hash
                        )
                    }
                    None => format!("{}{}{}", q, url, q),
                };
                same_line_count(&caps[0], written)
            })
            .to_string();

        // Static/Media processing — Tera variables: {% media var %} / {% static var %}
        content = BALISE_LINK_VAR
            .replace_all(&content, |caps: &Captures| {
                same_line_count(
                    &caps[0],
                    format!("{{{{ {} | {} }}}}", &caps["var"], &caps["tag"]),
                )
            })
            .to_string();

        content
    }
}

/// Written from cargo-mutants survivors (2026-10-02): the preprocessor's
/// rewrites, checked on their exact output.
#[cfg(test)]
#[path = "tests/preprocess.rs"]
mod process_content_tests;
