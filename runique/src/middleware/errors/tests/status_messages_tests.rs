use super::status_messages;
use crate::translation::t;

// Each status Runique has a page for has its title and its text, both
// of that status, and both exist.
#[test]
fn each_status_has_its_title_and_its_text() {
    for code in [400u16, 404, 413, 429, 500, 503] {
        let (title, text) = status_messages(code).unwrap_or_else(|| panic!("{code}: none"));
        assert_eq!(title, format!("framework.http.label.{code}"));
        assert_eq!(text, format!("framework.http.error.{code}"));
        assert_ne!(t(title), title, "{code}: no title");
        assert_ne!(t(text), text, "{code}: no text");
    }
}

// Any other status has none: its page shows the code, never a key.
#[test]
fn a_status_without_a_page_has_no_message() {
    for code in [
        0u16, 200, 301, 401, 403, 405, 418, 422, 499, 501, 502, 504, 999,
    ] {
        assert_eq!(status_messages(code), None, "{code}");
    }
}
