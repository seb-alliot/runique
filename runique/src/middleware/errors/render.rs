//! The error page rendered with Tera, or the debug page.
use std::borrow::Cow;

use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use chrono::Utc;
use serde::Serialize;
use tera::{Context, Tera};

use super::{
    error_pages::inject_security_headers,
    fallback::{critical_error_html, fallback_status_html},
};
use crate::{
    config::RuniqueConfig,
    errors::{ErrorContext, app_package, constants::DEBUG_MESSAGE_KEYS},
    macros::context::insert_fields,
    translation::{current_lang, t},
};

/// What the page of a status reads.
#[derive(Serialize)]
struct StatusPage<'a> {
    error_title: &'a str,
    error_text: &'a str,
    error_icon: &'static str,
    back_home: Cow<'static, str>,
}

/// The application the debug page names.
#[derive(Serialize)]
struct AppPackage {
    app_name: Option<String>,
    app_version: Option<String>,
}

/// What both pages read.
#[derive(Serialize)]
struct GlobalVars<'a> {
    static_runique: &'a str,
    timestamp: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    csrf_token: Option<String>,
    debug: bool,
    dev: bool,
    lang: &'static str,
}

fn status_icon(status: StatusCode) -> &'static str {
    match status {
        StatusCode::NOT_FOUND => "🔍",
        StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => "⏳",
        _ => "⚠️",
    }
}

/// The title and the default text of the page of a status; `None` for a
/// status Runique has no message for.
fn status_messages(code: u16) -> Option<(&'static str, &'static str)> {
    use runique_i18n::keys::framework::http::{error, label};
    Some(match code {
        400 => (label::CODE_400, error::CODE_400),
        404 => (label::CODE_404, error::CODE_404),
        413 => (label::CODE_413, error::CODE_413),
        429 => (label::CODE_429, error::CODE_429),
        500 => (label::CODE_500, error::CODE_500),
        503 => (label::CODE_503, error::CODE_503),
        _ => return None,
    })
}

/// The page of a status: `{code}.html`, with its title and `text` (by default
/// the status's own message) in the visitor's language; a status without a
/// message of its own shows its code and its standard name. A project
/// replaces one status's page by declaring its own `{code}.html`.
pub(super) fn render_status_page(
    tera: &Tera,
    config: &RuniqueConfig,
    csrf_token: Option<String>,
    status: StatusCode,
    text: Option<&str>,
) -> Response {
    let code = status.as_u16();
    let (title, default_text): (Cow<'static, str>, Cow<'static, str>) = match status_messages(code)
    {
        Some((title, text)) => (t(title), t(text)),
        None => (
            code.to_string().into(),
            status.canonical_reason().unwrap_or_default().into(),
        ),
    };
    let text = text.map_or(default_text, |text| text.to_owned().into());
    let mut context = Context::new();
    inject_global_vars(&mut context, config, csrf_token);
    insert_fields(
        &mut context,
        &StatusPage {
            error_title: &title,
            error_text: &text,
            error_icon: status_icon(status),
            back_home: t(runique_i18n::keys::framework::http::label::BACK_HOME),
        },
    );

    let template = format!("{code}.html");
    let mut response = match tera.render(&template, &context) {
        Ok(html) => (status, Html(html)).into_response(),
        Err(e) => {
            crate::log::errors::error_page_not_rendered(&e, &template);
            fallback_status_html(status, &text)
        }
    };
    inject_security_headers(response.headers_mut(), config);
    response
}

fn insert_debug_messages(context: &mut Context) {
    for (variable, key) in DEBUG_MESSAGE_KEYS {
        context.insert(*variable, &t(key));
    }
}

pub(super) fn render_debug_error_from_context(
    tera: &Tera,
    config: &RuniqueConfig,
    error_ctx: &ErrorContext,
    csrf_token: Option<String>,
) -> Response {
    let mut context = match Context::from_serialize(error_ctx) {
        Ok(ctx) => ctx,
        Err(e) => {
            crate::log::errors::error_context_not_serialized(&e);
            return critical_error_html(&format!("Serialization Error: {e}"));
        }
    };
    inject_global_vars(&mut context, config, csrf_token);
    insert_debug_messages(&mut context);
    let (app_name, app_version) = app_package(&config.base_dir);
    insert_fields(
        &mut context,
        &AppPackage {
            app_name,
            app_version,
        },
    );

    let mut response = match tera.render("debug.html", &context) {
        Ok(html) => (error_ctx.status_code, Html(html)).into_response(),
        Err(e) => {
            crate::log::errors::debug_page_not_rendered(&e);
            critical_error_html(&format!("Tera Rendering Error: {e}"))
        }
    };
    inject_security_headers(response.headers_mut(), config);
    response
}

fn inject_global_vars(context: &mut Context, config: &RuniqueConfig, csrf_token: Option<String>) {
    insert_fields(
        context,
        &GlobalVars {
            static_runique: &config.static_files.static_runique_url,
            timestamp: Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string(),
            csrf_token,
            debug: config.debug,
            dev: config.dev,
            lang: current_lang().code(),
        },
    );
}

#[cfg(test)]
#[path = "tests/status_messages_tests.rs"]
mod status_messages_tests;

#[cfg(test)]
#[path = "tests/status_icon_and_log_tests.rs"]
mod status_icon_and_log_tests;
