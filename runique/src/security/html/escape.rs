//! Text made safe to write into HTML by hand, where no template engine
//! escapes it: the fallback error pages, a render error shown in a form.

pub(crate) fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

#[cfg(test)]
#[path = "tests/escape.rs"]
mod tests;
