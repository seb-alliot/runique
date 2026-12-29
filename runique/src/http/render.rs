//! `Request::render`: the template, with the CSRF script when the page needs it.
use std::time::Instant;

use axum::response::IntoResponse;
use axum::response::{Html, Response};
use tera::Context;
use tracing::error;

use super::request::Request;
use crate::{
    aliases::AppResult,
    errors::{AppError, debug_templates_dirs},
    security::csrf::{CSRF_TOKEN_KEY, note_token_handed_out},
    templates::loader::TemplateLoader,
    translation::t,
};

/// A page that carries a CSRF field (whatever wrote it: a form, `{% csrf %}`,
/// the `csrf_field` filter or the `csrf_token` function) gets `csrf.js` once,
/// before `</body>`, with the request's nonce: it refreshes the token right
/// before a form is sent (a tab left open, a restart). Left as it is: a page
/// without a CSRF field, one already loading the script, or a fragment with
/// no `</body>`.
fn with_csrf_script(html: String, tera: &tera::Tera, context: &Context) -> String {
    if !html.contains(r#"name="csrf_token""#) || html.contains("js/csrf.js") {
        return html;
    }
    let Some(end) = html.rfind("</body>") else {
        return html;
    };
    match tera.render("csrf_js.html", context) {
        Ok(script) => {
            let mut html = html;
            html.insert_str(end, &script);
            html
        }
        Err(e) => {
            error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::http::log::CSRF_JS_TAG_NOT_RENDERED));
            html
        }
    }
}

/// Tells the CSRF middleware when the page carries the context's CSRF token,
/// wherever the template wrote it (`{% csrf %}`, a `<meta>`, a script): a
/// visitor without a session then gets one, which keeps that token. A page
/// without it opens no session.
fn note_csrf_token_in_page(html: &str, context: &Context) {
    if let Some(token) = context.get(CSRF_TOKEN_KEY).and_then(|v| v.as_str())
        && !token.is_empty()
        && html.contains(token)
    {
        note_token_handed_out();
    }
}

impl Request {
    /// Unique generic rendering to avoid duplication
    pub fn render(&mut self, template: &str) -> AppResult<Response> {
        let timed = crate::log::log_level!(templates.render).map(|level| (level, Instant::now()));
        let html_result = if self.engine.config.dev {
            // In development, Tera is fully reinitialized with the Loader
            // This applies Regex on {% messages %}, {% form.xxx %}, etc.
            match TemplateLoader::init(&self.engine.config, self.engine.url_registry.clone()) {
                Ok(dev_tera) => {
                    let res = dev_tera
                        .render(template, &self.context)
                        .map(|html| with_csrf_script(html, &dev_tera, &self.context));
                    if let Err(ref e) = res {
                        // Detailed log of the Tera error with all sources
                        error!(
                            template = template,
                            error_kind = ?e.kind(),
                            error_message = %e,
                            "{}", crate::translation::t(runique_i18n::keys::framework::http::log::TERA_RENDERING_FAILED_DEVELOPMENT));

                        // Log the full error chain (source)
                        // Uses the source() method from the std::error::Error trait
                        use std::error::Error as StdError;
                        if let Some(source) = e.source() {
                            error!(
                                source_error = %source,
                                "{}", crate::translation::t(runique_i18n::keys::framework::http::log::TERA_ERROR_SOURCE));
                        }
                    }
                    res
                }
                Err(e) => {
                    error!(
                        template = template,
                        error = %e,
                        "{}", crate::translation::t(runique_i18n::keys::framework::http::log::FAILED_INITIALIZE_TEMPLATELOADER_DEVELOPMENT));
                    // The loader boxes Tera's error with its io/path ones: a
                    // syntax error is taken back whole, its report names the
                    // broken template and its line.
                    let tera_error = e.downcast::<tera::Error>().map_or_else(
                        |other| tera::Error::message(other.to_string()),
                        |tera_error| *tera_error,
                    );
                    return Err(AppError::map_tera(
                        tera_error,
                        template,
                        &self.engine.tera,
                        debug_templates_dirs(&self.engine.config),
                    ));
                }
            }
        } else {
            // Production mode: uses the already transformed instance
            self.engine
                .tera
                .render(template, &self.context)
                .map(|html| with_csrf_script(html, &self.engine.tera, &self.context))
        };

        html_result
            .inspect(|html| note_csrf_token_in_page(html, &self.context))
            .inspect(|_| {
                if let Some((level, started)) = timed {
                    crate::runique_log!(
                        level,
                        template = template,
                        duration_ms = crate::log::millis(started.elapsed()),
                        "{}",
                        t(runique_i18n::keys::framework::http::log::PAGE_RENDERED)
                    );
                }
            })
            .map(|html| Html(html).into_response())
            .map_err(|e| {
                AppError::map_tera(
                    e,
                    template,
                    &self.engine.tera,
                    debug_templates_dirs(&self.engine.config),
                )
            })
    }
}

#[cfg(test)]
#[path = "tests/csrf_script_tests.rs"]
mod csrf_script_tests;
