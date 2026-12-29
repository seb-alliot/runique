use tera::{Context, Tera};

use super::with_csrf_script;

const SCRIPT: &str = r#"<script nonce="n1" src="/js/csrf.js" defer></script>"#;

fn tera() -> Tera {
    let mut tera = Tera::default();
    tera.add_raw_template(
        "csrf_js.html",
        r#"<script nonce="{{ csp_nonce }}" src="/js/csrf.js" defer></script>"#,
    )
    .unwrap();
    tera
}

fn context() -> Context {
    let mut context = Context::new();
    context.insert("csp_nonce", "n1");
    context
}

fn page(body: &str) -> String {
    format!("<html><body>{body}</body></html>")
}

const FIELD: &str = r#"<input type="hidden" name="csrf_token" value="t">"#;

#[test]
fn a_page_with_a_csrf_field_gets_the_script_once_before_body_end() {
    let out = with_csrf_script(page(FIELD), &tera(), &context());
    assert_eq!(out, page(&format!("{FIELD}{SCRIPT}")));
}

#[test]
fn two_forms_still_get_a_single_script() {
    let out = with_csrf_script(page(&format!("{FIELD}{FIELD}")), &tera(), &context());
    assert_eq!(out.matches("js/csrf.js").count(), 1);
}

#[test]
fn a_page_without_a_csrf_field_is_left_as_it_is() {
    let html = page("<p>hello</p>");
    assert_eq!(with_csrf_script(html.clone(), &tera(), &context()), html);
}

#[test]
fn a_page_already_loading_the_script_is_left_as_it_is() {
    let html = page(&format!("{FIELD}{SCRIPT}"));
    assert_eq!(with_csrf_script(html.clone(), &tera(), &context()), html);
}

#[test]
fn a_fragment_without_body_end_is_left_as_it_is() {
    let html = FIELD.to_string();
    assert_eq!(with_csrf_script(html.clone(), &tera(), &context()), html);
}

#[test]
fn the_script_goes_before_the_last_body_end() {
    let html = format!("<html><body>{FIELD}<pre>&lt;/body&gt;</pre></body></html>");
    let out = with_csrf_script(html, &tera(), &context());
    assert!(out.ends_with(&format!("{SCRIPT}</body></html>")));
}
