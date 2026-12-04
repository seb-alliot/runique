//! HTML rendering of form fields via Tera with fallback to internal templates.
use tera::Context;
use tracing::warn;

use crate::{
    forms::traits::form_field::FormField,
    translation::tf,
    utils::aliases::{ATera, FieldsMap},
};

/// Renders a form's fields to HTML via Tera: global errors first, then each
/// field in order, then any registered JS files (see [`FormRenderer::add_js`]).
#[derive(Clone)]
pub struct FormRenderer {
    tera: ATera,
    pub js_files: Vec<String>,
    csp_nonce: Option<String>,
}

impl FormRenderer {
    /// Creates a renderer bound to the given Tera instance, with no registered
    /// JS files and no CSP nonce set.
    pub fn new(tera: ATera) -> Self {
        Self {
            tera,
            js_files: Vec::new(),
            csp_nonce: None,
        }
    }

    /// Sets the CSP nonce applied to the `<script>` tag when the registered
    /// JS files are rendered.
    pub fn set_nonce(&mut self, nonce: impl Into<String>) {
        self.csp_nonce = Some(nonce.into());
    }

    /// Registers JS files to render after the form's fields. Each path must be
    /// relative, end in `.js`, and contain no `../` traversal; a path that
    /// fails these checks is skipped with a warning instead of erroring.
    pub fn add_js(&mut self, files: &[&str]) {
        for file in files {
            if let Some(reason) = Self::validate_js_path(file) {
                warn!(file = %file, reason = %crate::translation::t(reason), "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::SKIPPING_JS_FILE));
                continue;
            }
            self.js_files.push(file.to_string());
        }
    }

    fn validate_js_path(file: &str) -> Option<&'static str> {
        if !file.ends_with(".js") {
            return Some(runique_i18n::keys::framework::forms::log::JS_NOT_JS);
        }
        if file.starts_with('/') || file.starts_with('\\') {
            return Some(runique_i18n::keys::framework::forms::log::JS_ABSOLUTE);
        }
        if file.contains("../") {
            return Some(runique_i18n::keys::framework::forms::log::JS_TRAVERSAL);
        }
        None
    }

    /// Renders the full form: global `errors` first, then each field in
    /// `fields`, then the registered JS files, all joined with newlines.
    /// Fails on the first field that errors during rendering.
    pub fn render(&self, fields: &FieldsMap, errors: &[String]) -> Result<String, String> {
        let log_render = crate::log::log_level!(forms.render);
        if let Some(level) = log_render {
            crate::runique_log!(
                level,
                fields = fields.len(),
                global_errors = errors.len(),
                "{}",
                crate::translation::t(runique_i18n::keys::framework::forms::log::RENDER_START)
            );
        }
        let mut html = Vec::new();

        // Errors first: the global ones, and the stylesheet for field errors too.
        if !errors.is_empty() || fields.values().any(|field| field.error().is_some()) {
            html.push(self.render_errors(errors)?);
        }

        for field in fields.values() {
            match field.render(&self.tera) {
                Ok(rendered) => {
                    if let Some(level) = log_render {
                        crate::runique_log!(level, field = %field.name(), "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::RENDERED_OK));
                    }
                    html.push(rendered);
                }
                Err(e) => {
                    if let Some(level) = log_render {
                        crate::runique_log!(level, field = %field.name(), error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::RENDER_ERROR));
                    }
                    return Err(tf(
                        runique_i18n::keys::framework::forms::error::FINALIZE,
                        &[field.name(), &e],
                    )
                    .to_owned());
                }
            }
        }

        // Scripts last: the form's JS goes after the fields it drives (defer anyway).
        let js_html = self.render_js()?;
        if !js_html.is_empty() {
            html.push(js_html);
        }

        Ok(html.join("\n"))
    }

    /// Global errors go through a `.html` template, never a `format!`: the
    /// `form` filter is `is_safe()`, so its output is not escaped again, and an
    /// error can carry user input (a database message quoting the submitted
    /// value, a `clean()`). The template's autoescape is what protects it.
    fn render_errors(&self, errors: &[String]) -> Result<String, String> {
        let template_name = "form_errors.html";
        if !self
            .tera
            .get_template_names()
            .any(|name| name == template_name)
        {
            return Err(tf(
                runique_i18n::keys::framework::forms::error::TEMPLATE_MISSING,
                &[template_name],
            )
            .to_owned());
        }

        let mut context = Context::new();
        context.insert("errors", errors);
        self.tera.render(template_name, &context).map_err(|e| {
            tf(
                runique_i18n::keys::framework::forms::error::RENDER_ERRORS,
                &[&e],
            )
            .to_owned()
        })
    }

    pub(crate) fn render_js(&self) -> Result<String, String> {
        if self.js_files.is_empty() {
            return Ok(String::new());
        }

        let template_name = "js_files.html";
        if !self
            .tera
            .get_template_names()
            .any(|name| name == template_name)
        {
            return Err(tf(
                runique_i18n::keys::framework::forms::error::TEMPLATE_MISSING,
                &[template_name],
            )
            .to_owned());
        }

        let mut context = Context::new();
        context.insert("js_files", &self.js_files);
        if let Some(ref nonce) = self.csp_nonce {
            context.insert("csp_nonce", nonce);
        }

        self.tera.render(template_name, &context).map_err(|e| {
            tf(
                runique_i18n::keys::framework::forms::error::RENDER_JS,
                &[&e],
            )
            .to_owned()
        })
    }

    /// Renders a single field to HTML directly, bypassing the global-error
    /// block and JS file output that a full [`FormRenderer::render`] produces.
    pub fn render_field(&self, field: &dyn FormField) -> Result<String, String> {
        field.render(&self.tera)
    }
}
