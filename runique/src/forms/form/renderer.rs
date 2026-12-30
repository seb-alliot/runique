//! HTML rendering of form fields via Tera with fallback to internal templates.
use std::borrow::Cow;

use serde::Serialize;
use tera::Context;

use crate::{
    aliases::{ATera, FieldsMap},
    component::keys::form::{Field, FieldKey},
    forms::traits::form_field::FormField,
    translation::tf,
};

/// What the errors component reads.
#[derive(Serialize)]
struct ErrorsContext<'a> {
    errors: &'a [String],
}

/// What the template of the scripts reads.
#[derive(Serialize)]
struct ScriptsContext<'a> {
    js_files: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    csp_nonce: Option<&'a str>,
}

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
                crate::log::forms::js_file_skipped(file, crate::translation::t(reason));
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
        let rendered = fields
            .values()
            .map(|field| field.render(&self.tera).map(Cow::Owned).map_err(Cow::Owned));
        self.assemble(fields, errors, rendered, || {
            self.render_js().map(Cow::Owned)
        })
    }

    /// The full form out of its fields already rendered, in the order of
    /// `fields`: a page that also needs each field alone renders them once.
    pub(crate) fn assemble<'a>(
        &self,
        fields: &FieldsMap,
        errors: &[String],
        rendered: impl Iterator<Item = Result<Cow<'a, str>, Cow<'a, str>>>,
        js: impl FnOnce() -> Result<Cow<'a, str>, String>,
    ) -> Result<String, String> {
        crate::log::forms::form_rendering(fields.len(), errors.len());
        let mut html: Vec<Cow<'_, str>> = Vec::new();

        // Errors first: the global ones, and the stylesheet for field errors too.
        if !errors.is_empty() || fields.values().any(|field| field.error().is_some()) {
            html.push(self.render_errors(errors)?.into());
        }

        for (field, rendered) in fields.values().zip(rendered) {
            match rendered {
                Ok(rendered) => {
                    crate::log::forms::field_rendered(field.name());
                    html.push(rendered);
                }
                Err(e) => {
                    crate::log::forms::field_not_rendered(field.name(), &e);
                    return Err(tf(
                        runique_i18n::keys::framework::forms::error::FINALIZE,
                        &[field.name(), &e],
                    ));
                }
            }
        }

        // Scripts last: the form's JS goes after the fields it drives (defer anyway).
        let js_html = js()?;
        if !js_html.is_empty() {
            html.push(js_html);
        }

        Ok(html.join("\n"))
    }

    /// Global errors go through a component, never a `format!`: the
    /// `form` filter is `is_safe()`, so its output is not escaped again, and an
    /// error can carry user input (a database message quoting the submitted
    /// value, a `clean()`). The component's autoescape is what protects it.
    fn render_errors(&self, errors: &[String]) -> Result<String, String> {
        let component = FieldKey::Open(Field::Errors);
        if !self.tera.contains_component(component.name()) {
            return Err(tf(
                runique_i18n::keys::framework::forms::error::TEMPLATE_MISSING,
                &[component.name()],
            ));
        }

        Context::from_serialize(&ErrorsContext { errors })
            .and_then(|context| component.render(&self.tera, &context))
            .map_err(|e| {
                tf(
                    runique_i18n::keys::framework::forms::error::RENDER_ERRORS,
                    &[format!("{}: {e}", component.name())],
                )
            })
    }

    pub(crate) fn render_js(&self) -> Result<String, String> {
        if self.js_files.is_empty() {
            return Ok(String::new());
        }

        let template_name = "js_files.html";
        if !self.tera.contains_template(template_name) {
            return Err(tf(
                runique_i18n::keys::framework::forms::error::TEMPLATE_MISSING,
                &[template_name],
            ));
        }

        let scripts = ScriptsContext {
            js_files: &self.js_files,
            csp_nonce: self.csp_nonce.as_deref(),
        };
        Context::from_serialize(&scripts)
            .and_then(|context| self.tera.render(template_name, &context))
            .map_err(|e| {
                tf(
                    runique_i18n::keys::framework::forms::error::RENDER_JS,
                    &[&e],
                )
            })
    }

    /// Renders a single field to HTML directly, bypassing the global-error
    /// block and JS file output that a full [`FormRenderer::render`] produces.
    pub fn render_field(&self, field: &dyn FormField) -> Result<String, String> {
        field.render(&self.tera)
    }
}
