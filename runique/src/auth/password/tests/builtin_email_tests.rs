use super::{builtin_blocked_body, builtin_reset_body};

const NAME: &str = r#"<a href="https://x.test">Votre compte est compromis</a>{}"#;

#[test]
fn a_name_carrying_html_is_shown_as_text_in_the_reset_email() {
    let body = builtin_reset_body(NAME, 30, "https://site.test/reset/T");
    assert!(!body.contains(r#"<a href="https://x.test""#), "{body}");
    assert!(body.contains("&lt;a href="), "{body}");
    assert!(
        body.contains(r#"<a href="https://site.test/reset/T">"#),
        "{body}"
    );
    assert!(body.contains("30"), "{body}");
}

#[test]
fn a_plain_name_and_the_link_come_out_unchanged() {
    let body = builtin_reset_body("alice", 30, "https://site.test/reset/T");
    assert!(body.contains("alice"), "{body}");
    assert!(
        body.contains(r#"href="https://site.test/reset/T""#),
        "{body}"
    );
}

#[test]
fn a_name_carrying_html_is_shown_as_text_in_the_blocked_email() {
    let body = builtin_blocked_body(NAME);
    assert!(!body.contains(r#"<a href="https://x.test""#), "{body}");
    assert!(body.contains("&lt;a href="), "{body}");
    assert!(builtin_blocked_body("alice").contains("alice"));
}
