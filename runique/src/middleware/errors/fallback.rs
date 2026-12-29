//! The HTML sent when the template itself fails.
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

use crate::{
    security::html::escape::html_escape,
    translation::{current_lang, t},
};

// --- FALLBACKS ---

/// The page of a status when its template can't be rendered: no style, no
/// script, the text escaped.
pub(super) fn fallback_status_html(status: StatusCode, text: &str) -> Response {
    let code = status.as_u16();
    let html = format!(
        "<!DOCTYPE html><html lang=\"{lang}\"><head><meta charset=\"UTF-8\"><title>{code}</title></head><body><h1>{code}</h1><p>{text}</p><a href=\"/\">{back}</a></body></html>",
        lang = current_lang().code(),
        text = html_escape(text),
        back = html_escape(&t(runique_i18n::keys::framework::http::label::BACK_HOME)),
    );
    (status, Html(html)).into_response()
}

pub(super) fn critical_error_html(error: &str) -> Response {
    let lang = current_lang().code();
    let html = format!(
        r#"<!DOCTYPE html>
<html lang="{lang}">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{title_tag}</title>
    <style>
        body {{
            font-family: 'Courier New', monospace;
            padding: 2rem;
            background: #1a1a1a;
            color: #00ff00;
            margin: 0;
        }}
        .container {{
            max-width: 1200px;
            margin: 0 auto;
            background: #000;
            border: 2px solid #00ff00;
            padding: 2rem;
            border-radius: 0.5rem;
        }}
        h1 {{
            color: #ff0000;
            margin: 0 0 1rem 0;
            font-size: 2rem;
            text-shadow: 0 0 10px #ff0000;
        }}
        p {{
            margin: 1rem 0;
            line-height: 1.6;
        }}
        pre {{
            background: #0a0a0a;
            padding: 1rem;
            border: 1px solid #00ff00;
            border-radius: 0.25rem;
            overflow-x: auto;
            color: #ff6b6b;
            white-space: pre-wrap;
            word-wrap: break-word;
        }}
    </style>
</head>
<body>
    <div class="container">
        <h1>⚠️ {title} ⚠️</h1>
        <p>{text}</p>
        <p>{contact}</p>
        <pre>{error}</pre>
    </div>
</body>
</html>"#,
        lang = lang,
        title_tag = t(runique_i18n::keys::framework::http::label::CRITICAL),
        title = t(runique_i18n::keys::framework::http::label::CRITICAL),
        text = t(runique_i18n::keys::framework::http::error::CRITICAL_TEXT),
        contact = t(runique_i18n::keys::framework::http::error::CRITICAL_CONTACT),
        error = html_escape(error),
    );
    (StatusCode::INTERNAL_SERVER_ERROR, Html(html)).into_response()
}
